use crate::audio::{AudioEngine, AudioSnapshot};
use crate::config::{load_config, save_config, AppConfig, HotkeyAction};
use crate::os::{spawn_os_loop, OsEvent, OsLoopHandle};
use crate::ui::profiles::show_profiles_view;
use crate::ui::settings::show_settings_view;
use crate::ui::{
    show_console, show_filterbar, show_mini_b, show_topbar, theme, ActiveView, ConsoleActions,
};
use egui::{CornerRadius, Frame, Margin, RichText, Vec2, ViewportCommand, WindowLevel};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

pub struct SoundDashboardApp {
    cfg: AppConfig,
    audio: Option<AudioEngine>,
    snap: AudioSnapshot,
    audio_tx: std::sync::mpsc::Sender<()>,
    audio_rx: Receiver<()>,
    os_rx: Receiver<OsEvent>,
    os_handle: Option<OsLoopHandle>,
    view: ActiveView,
    search: String,
    scroll_offset_x: f32,
    status_msg: Option<String>,
    new_profile_name: String,
    new_route_exe: String,
    selected_profile_edit: Option<usize>,
    quitting: bool,
    initial_hide_done: bool,
    dark_titlebar_applied: bool,
    ctx_ref: egui::Context,
}

impl SoundDashboardApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply_dark_theme(&cc.egui_ctx);

        let (cfg, cfg_warn) = load_config();
        let (audio_tx, audio_rx) = channel();
        let (os_tx, os_rx) = channel();

        let wake_ctx = cc.egui_ctx.clone();
        let wake = Arc::new(move || {
            wake_ctx.request_repaint();
        });

        let mut status_msg = cfg_warn;
        let mut audio = match AudioEngine::new() {
            Ok(engine) => Some(engine),
            Err(e) => {
                status_msg = Some(e.to_string());
                None
            }
        };

        let snap = if let Some(engine) = audio.as_mut() {
            let s = engine.snapshot(&cfg);
            let mut watched = Vec::new();
            if let Some(id) = &s.speakers_id {
                watched.push(id.clone());
            }
            if let Some(id) = &s.headphones_id {
                watched.push(id.clone());
            }
            if let Some(id) = &s.bluetooth_id {
                watched.push(id.clone());
            }
            engine.install_events(audio_tx.clone(), wake.clone(), &watched);
            if status_msg.is_none() {
                status_msg = s.last_warning.clone();
            }
            s
        } else {
            AudioSnapshot::default()
        };

        let profile_names: Vec<String> = cfg.profiles.iter().map(|p| p.name.clone()).collect();
        let os_handle = spawn_os_loop(os_tx, wake, cfg.hotkeys.clone(), profile_names);

        Self {
            cfg,
            audio,
            snap,
            audio_tx,
            audio_rx,
            os_rx,
            os_handle,
            view: ActiveView::Console,
            search: String::new(),
            scroll_offset_x: 0.0,
            status_msg,
            new_profile_name: String::new(),
            new_route_exe: String::new(),
            selected_profile_edit: None,
            quitting: false,
            initial_hide_done: false,
            dark_titlebar_applied: false,
            ctx_ref: cc.egui_ctx.clone(),
        }
    }

    fn refresh_snapshot(&mut self, rewatch_devices: bool) {
        if let Some(engine) = self.audio.as_mut() {
            self.snap = engine.snapshot(&self.cfg);
            if rewatch_devices {
                let wake_ctx = self.ctx_ref.clone();
                let wake = Arc::new(move || {
                    wake_ctx.request_repaint();
                });
                let mut watched = Vec::new();
                if let Some(id) = &self.snap.speakers_id {
                    watched.push(id.clone());
                }
                if let Some(id) = &self.snap.headphones_id {
                    watched.push(id.clone());
                }
                if let Some(id) = &self.snap.bluetooth_id {
                    watched.push(id.clone());
                }
                engine.install_events(self.audio_tx.clone(), wake, &watched);
            }
            if self.snap.last_warning.is_some() {
                self.status_msg = self.snap.last_warning.clone();
            }
        }
    }

    fn persist_config(&mut self) {
        if let Err(e) = save_config(&self.cfg) {
            self.status_msg = Some(e.to_string());
        }
    }

    fn reload_os_hotkeys(&self) {
        if let Some(handle) = &self.os_handle {
            let names = self.cfg.profiles.iter().map(|p| p.name.clone()).collect();
            handle.update_bindings(self.cfg.hotkeys.clone(), names);
        }
    }

    fn apply_profile(&mut self, idx: usize) {
        let Some(profile) = self.cfg.profiles.get(idx).cloned() else {
            return;
        };
        if let Some(engine) = &self.audio {
            match engine.apply_profile(&self.snap, &profile) {
                Ok(warnings) => {
                    self.cfg.active_profile = Some(idx);
                    self.persist_config();
                    self.status_msg = if warnings.is_empty() {
                        Some(format!("Perfil aplicado: {}", profile.name))
                    } else {
                        Some(warnings.join(" · "))
                    };
                }
                Err(e) => {
                    self.status_msg = Some(e.to_string());
                }
            }
            self.refresh_snapshot(false);
        }
    }

    fn handle_hotkey(&mut self, action: HotkeyAction) {
        let step = self.cfg.volume_step.max(1);
        match action {
            HotkeyAction::SpeakersVolUp => self.nudge_master(true, step as i16),
            HotkeyAction::SpeakersVolDown => self.nudge_master(true, -(step as i16)),
            HotkeyAction::SpeakersMute => self.toggle_master_mute(true),
            HotkeyAction::HeadphonesVolUp => self.nudge_master(false, step as i16),
            HotkeyAction::HeadphonesVolDown => self.nudge_master(false, -(step as i16)),
            HotkeyAction::HeadphonesMute => self.toggle_master_mute(false),
            HotkeyAction::ApplyProfile { index } => self.apply_profile(index),
        }
    }

    fn nudge_master(&mut self, is_speakers: bool, delta: i16) {
        let dev = if is_speakers {
            self.snap.speakers()
        } else {
            self.snap.headphones()
        };
        let Some(dev) = dev.cloned() else {
            self.status_msg = Some("Dispositivo no conectado.".to_string());
            return;
        };
        let new_vol = (dev.volume as i16 + delta).clamp(0, 100) as u8;
        if let Some(engine) = &self.audio {
            if let Err(e) = engine.set_device_volume(&dev.id, new_vol) {
                self.status_msg = Some(e.to_string());
            } else {
                self.refresh_snapshot(false);
            }
        }
    }

    fn toggle_master_mute(&mut self, is_speakers: bool) {
        let dev = if is_speakers {
            self.snap.speakers()
        } else {
            self.snap.headphones()
        };
        let Some(dev) = dev.cloned() else {
            self.status_msg = Some("Dispositivo no conectado.".to_string());
            return;
        };
        if let Some(engine) = &self.audio {
            if let Err(e) = engine.set_device_mute(&dev.id, !dev.muted) {
                self.status_msg = Some(e.to_string());
            } else {
                self.refresh_snapshot(false);
            }
        }
    }

    fn drain_events(&mut self, ctx: &egui::Context) {
        let mut need_refresh = false;
        while self.audio_rx.try_recv().is_ok() {
            need_refresh = true;
        }
        if need_refresh {
            self.refresh_snapshot(false);
        }

        let mut os_events = Vec::new();
        while let Ok(ev) = self.os_rx.try_recv() {
            os_events.push(ev);
        }
        for ev in os_events {
            match ev {
                OsEvent::ShowWindow => {
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                    self.refresh_snapshot(false);
                }
                OsEvent::ExitApp => {
                    self.quitting = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                OsEvent::Hotkey(act) => self.handle_hotkey(act),
                OsEvent::ApplyProfile(idx) => self.apply_profile(idx),
                OsEvent::HotkeyWarnings(warns) => {
                    self.status_msg = Some(warns.join(" · "));
                }
            }
        }
    }

    fn reorder_app(&mut self, src: &str, target: &str) {
        // Aseguramos que todas las sesiones visibles estén en app_order antes de mover
        for s in &self.snap.sessions {
            let k = s.exe_name.to_lowercase();
            if !self.cfg.app_order.contains(&k) {
                self.cfg.app_order.push(k);
            }
        }
        if let (Some(from), Some(to)) = (
            self.cfg.app_order.iter().position(|x| x == src),
            self.cfg.app_order.iter().position(|x| x == target),
        ) {
            if from != to {
                let item = self.cfg.app_order.remove(from);
                self.cfg.app_order.insert(to, item);
                self.persist_config();
                self.refresh_snapshot(false);
            }
        }
    }
}

impl eframe::App for SoundDashboardApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.dark_titlebar_applied {
            self.dark_titlebar_applied = true;
            enable_windows_dark_titlebar();
        }
        if !self.initial_hide_done {
            self.initial_hide_done = true;
            if self.cfg.mini_mode {
                let h = if self.snap.bluetooth().is_some() { 294.0 } else { 232.0 };
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(288.0, h)));
                ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.cfg.mini_always_on_top {
                    WindowLevel::AlwaysOnTop
                } else {
                    WindowLevel::Normal
                }));
            }
            if self.cfg.start_minimized {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            }
        }

        // Al cerrar con la X, ocultar en bandeja en lugar de terminar el proceso
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            return;
        }

        self.drain_events(ctx);

        let mut actions = ConsoleActions::default();
        let mut scroll_delta = 0.0;

        if self.cfg.mini_mode {
            egui::CentralPanel::default()
                .frame(
                    Frame::new()
                        .fill(theme::BG_WINDOW)
                        .inner_margin(Margin::same(11))
                        .corner_radius(CornerRadius::ZERO),
                )
                .show(ctx, |ui| {
                    show_mini_b(ui, &self.cfg, &self.snap, &mut actions);
                });
        } else {
        // Topbar
        egui::TopBottomPanel::top("topbar")
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                show_topbar(ui, &self.cfg, &mut self.view, &mut actions);
                if self.view == ActiveView::Console {
                    let q = self.search.trim().to_lowercase();
                    let visible_count = self
                        .snap
                        .sessions
                        .iter()
                        .filter(|s| !self.cfg.active_only || s.is_playing)
                        .filter(|s| {
                            q.is_empty()
                                || s.display_name.to_lowercase().contains(&q)
                                || s.exe_name.to_lowercase().contains(&q)
                        })
                        .count();
                    show_filterbar(
                        ui,
                        &mut self.cfg,
                        &mut self.search,
                        visible_count,
                        self.snap.sessions.len(),
                        &mut scroll_delta,
                        &mut actions,
                    );
                }
            });

        // Footer de estado
        egui::TopBottomPanel::bottom("footer")
            .frame(
                Frame::new()
                    .fill(theme::BG_TOPBAR)
                    .inner_margin(Margin::symmetric(14, 8)),
            )
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        egui::Pos2::new(rect.left(), rect.top()),
                        egui::Pos2::new(rect.right(), rect.top()),
                    ],
                    egui::Stroke::new(1.0_f32, theme::BORDER),
                );
                ui.horizontal(|ui| {
                    let status_txt = self.status_msg.as_deref().unwrap_or(
                        "Arrastrá el grip para reordenar · −/+ y rueda: 5% · Eventos COM activos (0% CPU)",
                    );
                    ui.label(
                        RichText::new(status_txt)
                            .size(10.5)
                            .color(if self.status_msg.is_some() {
                                theme::SPK
                            } else {
                                theme::TEXT_MUTED
                            }),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let route_badge = if self.snap.routing_supported {
                            ("Enrutamiento Win11 OK", theme::OK)
                        } else {
                            ("Enrutamiento por app no disponible", theme::DANGER)
                        };
                        ui.label(RichText::new(route_badge.0).size(10.5).color(route_badge.1));
                    });
                });
            });

        // Contenido principal
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(theme::BG_WINDOW)
                    .inner_margin(Margin::same(14))
                    .corner_radius(CornerRadius::ZERO),
            )
            .show(ctx, |ui| match self.view {
                ActiveView::Console => {
                    show_console(
                        ui,
                        &mut self.cfg,
                        &self.snap,
                        &self.search,
                        &mut self.scroll_offset_x,
                        scroll_delta,
                        &mut actions,
                    );
                }
                ActiveView::Profiles => {
                    let res = show_profiles_view(
                        ui,
                        &mut self.cfg,
                        &self.snap,
                        &mut self.new_profile_name,
                        &mut self.new_route_exe,
                        &mut self.selected_profile_edit,
                    );
                    if res.config_changed {
                        self.persist_config();
                        self.reload_os_hotkeys();
                    }
                    if let Some(idx) = res.apply_index {
                        actions.apply_profile = Some(idx);
                    }
                }
                ActiveView::Settings => {
                    let res = show_settings_view(ui, &mut self.cfg, &self.snap);
                    if res.config_changed {
                        self.persist_config();
                        self.refresh_snapshot(true);
                    }
                    if res.reload_hotkeys {
                        self.reload_os_hotkeys();
                    }
                }
            });
        }

        // Aplicar acciones de la consola
        if actions.toggle_mini {
            self.cfg.mini_mode = !self.cfg.mini_mode;
            if self.cfg.mini_mode {
                let h = if self.snap.bluetooth().is_some() { 294.0 } else { 232.0 };
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(288.0, h)));
                ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.cfg.mini_always_on_top {
                    WindowLevel::AlwaysOnTop
                } else {
                    WindowLevel::Normal
                }));
            } else {
                ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::Normal));
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(1160.0, 560.0)));
            }
            actions.config_changed = true;
        }
        if actions.toggle_mini_top {
            self.cfg.mini_always_on_top = !self.cfg.mini_always_on_top;
            if self.cfg.mini_mode {
                ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.cfg.mini_always_on_top {
                    WindowLevel::AlwaysOnTop
                } else {
                    WindowLevel::Normal
                }));
            }
            actions.config_changed = true;
        }
        if actions.minimize_window {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
        if actions.refresh {
            self.status_msg = None;
            self.refresh_snapshot(true);
        }
        if let Some((dev_id, vol)) = actions.master_vol {
            if let Some(engine) = &self.audio {
                if let Err(e) = engine.set_device_volume(&dev_id, vol) {
                    self.status_msg = Some(e.to_string());
                } else {
                    self.refresh_snapshot(false);
                }
            }
        }
        if let Some((dev_id, mute)) = actions.master_mute {
            if let Some(engine) = &self.audio {
                if let Err(e) = engine.set_device_mute(&dev_id, mute) {
                    self.status_msg = Some(e.to_string());
                } else {
                    self.refresh_snapshot(false);
                }
            }
        }
        if let Some(dev_id) = actions.set_default {
            if let Some(engine) = &self.audio {
                match engine.set_default_device(&dev_id) {
                    Ok(()) => {
                        self.status_msg = Some("Dispositivo predeterminado actualizado.".to_string());
                        self.refresh_snapshot(false);
                    }
                    Err(e) => self.status_msg = Some(e.to_string()),
                }
            }
        }
        if let Some((exe, vol)) = actions.app_vol {
            if let Some(engine) = &self.audio {
                if let Err(e) = engine.set_app_volume(&exe, vol) {
                    self.status_msg = Some(e.to_string());
                } else {
                    self.refresh_snapshot(false);
                }
            }
        }
        if let Some((exe, mute)) = actions.app_mute {
            if let Some(engine) = &self.audio {
                if let Err(e) = engine.set_app_mute(&exe, mute) {
                    self.status_msg = Some(e.to_string());
                } else {
                    self.refresh_snapshot(false);
                }
            }
        }
        if let Some((exe, route)) = actions.app_route {
            if let Some(engine) = &self.audio {
                match engine.set_app_route(&self.snap, &exe, route) {
                    Ok(()) => {
                        self.status_msg = Some(format!(
                            "{exe} → {}",
                            route.display_name()
                        ));
                        self.refresh_snapshot(false);
                    }
                    Err(e) => self.status_msg = Some(e.to_string()),
                }
            }
        }
        if let Some(idx) = actions.apply_profile {
            self.apply_profile(idx);
        }
        if let Some((src, dst)) = actions.reorder_apps {
            self.reorder_app(&src, &dst);
        }
        if let Some(exe_key) = actions.toggle_pin {
            if let Some(pos) = self.cfg.pinned_apps.iter().position(|x| x == &exe_key) {
                self.cfg.pinned_apps.remove(pos);
            } else {
                self.cfg.pinned_apps.push(exe_key);
            }
            actions.config_changed = true;
            self.refresh_snapshot(false);
        }
        if actions.config_changed {
            self.persist_config();
        }
    }
}

fn enable_windows_dark_titlebar() {
    use std::ffi::c_void;
    use windows::core::{PCSTR, PCWSTR};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;

    type DwmSetWindowAttributeFn =
        unsafe extern "system" fn(HWND, u32, *const c_void, u32) -> i32;

    unsafe {
        let title: Vec<u16> = "Sound Dashboard\0".encode_utf16().collect();
        let Ok(hwnd) = FindWindowW(PCWSTR::null(), PCWSTR(title.as_ptr())) else {
            return;
        };
        let dll: Vec<u16> = "dwmapi.dll\0".encode_utf16().collect();
        let Ok(module) = LoadLibraryW(PCWSTR(dll.as_ptr())) else {
            return;
        };
        let Some(proc) = GetProcAddress(module, PCSTR(c"DwmSetWindowAttribute".as_ptr().cast()))
        else {
            return;
        };
        let set_attr: DwmSetWindowAttributeFn = std::mem::transmute(proc);
        let dark: i32 = 1;
        // DWMWA_USE_IMMERSIVE_DARK_MODE = 20 (Windows 10 2004+ y Windows 11)
        let _ = set_attr(hwnd, 20, (&dark as *const i32).cast(), std::mem::size_of::<i32>() as u32);
    }
}
