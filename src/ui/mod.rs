pub mod knob;
pub mod profiles;
pub mod settings;
pub mod theme;

use crate::audio::{AppSession, AudioSnapshot};
use crate::config::{AppConfig, RouteTarget};
use egui::{
    Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Pos2, RichText, Sense, Stroke,
    Ui, Vec2,
};
use knob::{rotary_knob, step_buttons};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveView {
    Console,
    Profiles,
    Settings,
}

#[derive(Debug, Default)]
pub struct ConsoleActions {
    pub master_vol: Option<(String, u8)>,
    pub master_mute: Option<(String, bool)>,
    pub set_default: Option<String>,
    pub app_vol: Option<(String, u8)>,
    pub app_mute: Option<(String, bool)>,
    pub app_route: Option<(String, RouteTarget)>,
    pub apply_profile: Option<usize>,
    pub reorder_apps: Option<(String, String)>,
    pub toggle_pin: Option<String>,
    pub refresh: bool,
    pub minimize_window: bool,
    pub toggle_mini: bool,
    pub toggle_mini_top: bool,
    pub config_changed: bool,
}

/// Botón estilizado oscuro (idéntico a `.tool-btn` del HTML).
fn tool_btn(ui: &mut Ui, label: &str, active: bool) -> egui::Response {
    let (bg, border, fg) = if active {
        (theme::HP_SOFT, theme::HP_BORDER, Color32::from_rgb(0xA5, 0xF3, 0xFC))
    } else {
        (Color32::TRANSPARENT, theme::BORDER, theme::TEXT_MUTED)
    };
    let btn = egui::Button::new(RichText::new(label).size(11.5).color(fg))
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(6));
    ui.add(btn)
}

/// Grip vectorial de 6 puntitos (2×3) — no depende de ningún glifo de fuente.
fn draw_drag_grip(ui: &mut Ui) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), Sense::drag());
    if ui.is_rect_visible(rect) {
        let col = if resp.hovered() || resp.dragged() {
            theme::TEXT_PRIMARY
        } else {
            Color32::from_rgb(0x55, 0x60, 0x75)
        };
        let cx = rect.center().x;
        let cy = rect.center().y;
        for dx in [-2.2_f32, 2.2_f32] {
            for dy in [-3.8_f32, 0.0_f32, 3.8_f32] {
                ui.painter().circle_filled(Pos2::new(cx + dx, cy + dy), 1.15, col);
            }
        }
    }
    resp.on_hover_text("Arrastrá para reordenar")
        .on_hover_cursor(egui::CursorIcon::Grab)
}

/// Estrella vectorial para fijar apps al inicio (no depende de glifos Unicode).
fn draw_pin_star(ui: &mut Ui, pinned: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let center = rect.center();
        let outer_r = 5.4_f32;
        let inner_r = 2.3_f32;
        let mut pts = Vec::with_capacity(10);
        for i in 0..10 {
            let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let r = if i % 2 == 0 { outer_r } else { inner_r };
            pts.push(Pos2::new(center.x + r * angle.cos(), center.y + r * angle.sin()));
        }
        if pinned {
            ui.painter()
                .add(egui::Shape::convex_polygon(pts, theme::GOLD, Stroke::NONE));
        } else {
            let stroke_col = if resp.hovered() {
                theme::TEXT_PRIMARY
            } else {
                Color32::from_rgb(0x55, 0x60, 0x75)
            };
            ui.painter().add(egui::Shape::closed_line(
                pts,
                Stroke::new(1.1_f32, stroke_col),
            ));
        }
    }
    resp.on_hover_text("Fijar al inicio")
}

pub fn show_topbar(
    ui: &mut Ui,
    cfg: &AppConfig,
    view: &mut ActiveView,
    actions: &mut ConsoleActions,
) {
    Frame::new()
        .fill(theme::BG_TOPBAR)
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            let narrow = ui.available_width() < 740.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;

                // Logo + punto verde
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 3.6, theme::OK);
                ui.label(
                    RichText::new("Sound Dashboard")
                        .font(theme::semibold(13.0))
                        .color(theme::TEXT_PRIMARY),
                );

                // Si la ventana es ancha, los perfiles van en la misma fila
                if !narrow {
                    ui.add_space(10.0);
                    show_profile_chips(ui, cfg, view, actions);
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    if tool_btn(ui, "—", false)
                        .on_hover_text("Minimizar (seguí en la bandeja del sistema)")
                        .clicked()
                    {
                        actions.minimize_window = true;
                    }
                    let settings_active = *view == ActiveView::Settings;
                    if tool_btn(ui, "Ajustes", settings_active).clicked() {
                        *view = if settings_active {
                            ActiveView::Console
                        } else {
                            ActiveView::Settings
                        };
                    }
                    let prof_active = *view == ActiveView::Profiles;
                    if tool_btn(ui, "Perfiles", prof_active).clicked() {
                        *view = if prof_active {
                            ActiveView::Console
                        } else {
                            ActiveView::Profiles
                        };
                    }
                    if tool_btn(ui, "Mini", false)
                        .on_hover_text("Cambiar a modo Mini")
                        .clicked()
                    {
                        actions.toggle_mini = true;
                    }
                    if tool_btn(ui, "↻", false)
                        .on_hover_text("Refrescar sesiones")
                        .clicked()
                    {
                        actions.refresh = true;
                    }
                });
            });

            // Si la ventana es angosta, los perfiles bajan a una 2da fila limpia sin superponerse
            if narrow {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    show_profile_chips(ui, cfg, view, actions);
                });
            }
        });

    // Borde inferior fino
    let rect = ui.max_rect();
    ui.painter().line_segment(
        [Pos2::new(rect.left(), rect.bottom()), Pos2::new(rect.right(), rect.bottom())],
        Stroke::new(1.0_f32, theme::BORDER),
    );
}

fn show_profile_chips(
    ui: &mut Ui,
    cfg: &AppConfig,
    view: &mut ActiveView,
    actions: &mut ConsoleActions,
) {
    for (idx, p) in cfg.profiles.iter().take(5).enumerate() {
        let is_active = cfg.active_profile == Some(idx) && *view == ActiveView::Console;
        let btn = egui::Button::new(
            RichText::new(&p.name).size(11.5).color(if is_active {
                theme::OK_TEXT
            } else {
                theme::TEXT_MUTED
            }),
        )
        .fill(if is_active {
            theme::OK_SOFT
        } else {
            theme::BG_STRIP
        })
        .stroke(Stroke::new(
            1.0_f32,
            if is_active {
                theme::OK_BORDER
            } else {
                theme::BORDER
            },
        ))
        .corner_radius(CornerRadius::same(6));

        if ui.add(btn).clicked() {
            *view = ActiveView::Console;
            actions.apply_profile = Some(idx);
        }
    }
}

pub fn show_filterbar(
    ui: &mut Ui,
    cfg: &mut AppConfig,
    search: &mut String,
    visible_count: usize,
    total_count: usize,
    scroll_delta: &mut f32,
    actions: &mut ConsoleActions,
) {
    Frame::new()
        .fill(theme::BG_FILTERBAR)
        .inner_margin(Margin::symmetric(14, 7))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                // Input de búsqueda oscuro explícito
                Frame::new()
                    .fill(theme::BG_INPUT)
                    .stroke(Stroke::new(1.0_f32, theme::BORDER))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(search)
                                .frame(false)
                                .hint_text(
                                    RichText::new("Filtrar app...")
                                        .size(11.0)
                                        .color(theme::TEXT_DIM),
                                )
                                .text_color(theme::TEXT_PRIMARY)
                                .font(egui::FontId::proportional(11.5))
                                .desired_width(135.0),
                        );
                    });

                if tool_btn(ui, "Solo con audio", cfg.active_only)
                    .on_hover_text("Mostrar solo apps reproduciendo audio ahora")
                    .clicked()
                {
                    cfg.active_only = !cfg.active_only;
                    actions.config_changed = true;
                }
                if tool_btn(ui, "Compacto", cfg.compact_mode)
                    .on_hover_text("Tarjetas más angostas para ver más apps a la vez")
                    .clicked()
                {
                    cfg.compact_mode = !cfg.compact_mode;
                    actions.config_changed = true;
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if !cfg.compact_mode {
                        if tool_btn(ui, "›", false)
                            .on_hover_text("Desplazar derecha")
                            .clicked()
                        {
                            *scroll_delta += 240.0;
                        }
                        if tool_btn(ui, "‹", false)
                            .on_hover_text("Desplazar izquierda")
                            .clicked()
                        {
                            *scroll_delta -= 240.0;
                        }
                        ui.add_space(4.0);
                    }
                    ui.label(
                        RichText::new(format!("{visible_count} de {total_count} apps"))
                            .size(11.0)
                            .color(theme::TEXT_MUTED),
                    );
                });
            });
        });

    let rect = ui.max_rect();
    ui.painter().line_segment(
        [Pos2::new(rect.left(), rect.bottom()), Pos2::new(rect.right(), rect.bottom())],
        Stroke::new(1.0_f32, theme::BORDER_SUBTLE),
    );
}

pub fn show_console(
    ui: &mut Ui,
    cfg: &mut AppConfig,
    snap: &AudioSnapshot,
    search: &str,
    scroll_offset_x: &mut f32,
    scroll_delta: f32,
    actions: &mut ConsoleActions,
) {
    let q = search.trim().to_lowercase();
    let visible: Vec<&AppSession> = snap
        .sessions
        .iter()
        .filter(|s| !cfg.active_only || s.is_playing)
        .filter(|s| {
            q.is_empty()
                || s.display_name.to_lowercase().contains(&q)
                || s.exe_name.to_lowercase().contains(&q)
        })
        .collect();

    let avail_h = ui.available_height();
    // Altura unificada para MASTER, separador y mosaicos de app
    let master_height = 365.0_f32;
    let sep_height = if cfg.compact_mode {
        avail_h.max(master_height)
    } else {
        master_height
    };

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;

        // Sección MASTER fija a la izquierda (expandible / contraíble)
        if cfg.masters_collapsed {
            let spk_col = snap
                .speakers()
                .map(|d| if d.muted { theme::DANGER } else { theme::SPK })
                .unwrap_or(theme::TEXT_DIM);
            let hp_col = snap
                .headphones()
                .map(|d| if d.muted { theme::DANGER } else { theme::HP })
                .unwrap_or(theme::TEXT_DIM);

            let (rail_rect, rail_resp) =
                ui.allocate_exact_size(Vec2::new(34.0, master_height), Sense::click());
            if ui.is_rect_visible(rail_rect) {
                let p = ui.painter();
                let border = if rail_resp.hovered() {
                    theme::BORDER_HOVER
                } else {
                    theme::BORDER
                };
                p.rect(
                    rail_rect,
                    CornerRadius::same(10),
                    theme::BG_MASTER,
                    Stroke::new(1.0_f32, border),
                    egui::StrokeKind::Inside,
                );
                p.text(
                    Pos2::new(rail_rect.center().x, rail_rect.top() + 18.0),
                    Align2::CENTER_CENTER,
                    "›",
                    theme::bold(16.0),
                    theme::TEXT_MUTED,
                );
                let letters = ["M", "A", "S", "T", "E", "R"];
                let start_y = rail_rect.center().y - 34.0;
                for (i, ch) in letters.iter().enumerate() {
                    p.text(
                        Pos2::new(rail_rect.center().x, start_y + i as f32 * 13.0),
                        Align2::CENTER_CENTER,
                        *ch,
                        theme::bold(9.5),
                        theme::TEXT_MUTED,
                    );
                }
                if let Some(bt) = snap.bluetooth() {
                    let bt_col = if bt.muted { theme::DANGER } else { theme::BT };
                    p.circle_filled(
                        Pos2::new(rail_rect.center().x, rail_rect.bottom() - 42.0),
                        4.0,
                        bt_col,
                    );
                }
                p.circle_filled(
                    Pos2::new(rail_rect.center().x, rail_rect.bottom() - 28.0),
                    4.0,
                    spk_col,
                );
                p.circle_filled(
                    Pos2::new(rail_rect.center().x, rail_rect.bottom() - 14.0),
                    4.0,
                    hp_col,
                );
            }
            if rail_resp
                .on_hover_text("Expandir canales Master")
                .clicked()
            {
                cfg.masters_collapsed = false;
                actions.config_changed = true;
            }
        } else {
            show_master_strip(
                ui,
                &cfg.aliases.speakers.label,
                snap.speakers(),
                theme::SPK,
                theme::SPK_SOFT,
                theme::SPK_BORDER,
                cfg.volume_step,
                "master_spk",
                master_height,
                actions,
            );
            show_master_strip(
                ui,
                &cfg.aliases.headphones.label,
                snap.headphones(),
                theme::HP,
                theme::HP_SOFT,
                theme::HP_BORDER,
                cfg.volume_step,
                "master_hp",
                master_height,
                actions,
            );
            if snap.bluetooth().is_some() {
                show_master_strip(
                    ui,
                    &cfg.aliases.bluetooth.label,
                    snap.bluetooth(),
                    theme::BT,
                    theme::BT_SOFT,
                    theme::BT_BORDER,
                    cfg.volume_step,
                    "master_bt",
                    master_height,
                    actions,
                );
            }

            // Botón angosto para contraer Master
            let btn = egui::Button::new(RichText::new("‹").size(14.0).color(theme::TEXT_MUTED))
                .fill(theme::BG_TOPBAR)
                .stroke(Stroke::new(1.0_f32, theme::BORDER))
                .corner_radius(CornerRadius::same(6));
            if ui
                .add_sized(Vec2::new(19.0, master_height), btn)
                .on_hover_text("Contraer sección Master")
                .clicked()
            {
                cfg.masters_collapsed = true;
                actions.config_changed = true;
            }
        }

        // Separador vertical
        let (sep_rect, _) = ui.allocate_exact_size(Vec2::new(1.0, sep_height), Sense::hover());
        ui.painter().line_segment(
            [sep_rect.center_top(), sep_rect.center_bottom()],
            Stroke::new(1.0_f32, theme::BORDER),
        );

        let drag_id = egui::Id::new("dragging_app_exe");
        let currently_dragging: Option<String> = ui.data(|d| d.get_temp(drag_id));
        let mut dropped_pair: Option<(String, String)> = None;

        if cfg.compact_mode {
            // === MODO COMPACTO: Lista horizontal que usa el 100% del ancho y alto disponibles ===
            egui::ScrollArea::vertical()
                .id_salt("apps_compact_list")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 6.0;
                        if visible.is_empty() {
                            ui.add_space(16.0);
                            ui.label(
                                RichText::new("No hay aplicaciones con sesiones de audio visibles.")
                                    .color(theme::TEXT_MUTED)
                                    .size(12.5),
                            );
                        }

                        for s in &visible {
                            let exe_key = s.exe_name.to_lowercase();
                            let is_pinned = cfg.pinned_apps.contains(&exe_key);
                            let is_drag_source =
                                currently_dragging.as_deref() == Some(exe_key.as_str());

                            let (row_rect, handle_resp) = show_app_row_compact(
                                ui,
                                s,
                                cfg.volume_step,
                                is_pinned,
                                is_drag_source,
                                snap.routing_supported,
                                actions,
                            );

                            if handle_resp.drag_started() {
                                ui.data_mut(|d| d.insert_temp(drag_id, exe_key.clone()));
                            }
                            if let Some(src) = &currently_dragging {
                                if src != &exe_key {
                                    if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                                        if row_rect.contains(ptr) {
                                            ui.painter().rect_stroke(
                                                row_rect,
                                                CornerRadius::same(8),
                                                Stroke::new(1.5_f32, theme::OK),
                                                egui::StrokeKind::Inside,
                                            );
                                            if ui.input(|i| i.pointer.any_released()) {
                                                dropped_pair = Some((src.clone(), exe_key.clone()));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    });
                });
        } else {
            // === MODO NORMAL: Tarjetas con knobs ===
            // Si la ventana es suficientemente alta (ej. maximizada), las tarjetas hacen wrap en grilla
            let use_wrap = avail_h > 420.0;
            if use_wrap {
                egui::ScrollArea::vertical()
                    .id_salt("apps_wrap_grid")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::splat(10.0);
                            if visible.is_empty() {
                                ui.add_space(16.0);
                                ui.label(
                                    RichText::new("No hay aplicaciones con sesiones de audio visibles.")
                                        .color(theme::TEXT_MUTED)
                                        .size(12.5),
                                );
                            }
                            for s in &visible {
                                let exe_key = s.exe_name.to_lowercase();
                                let is_pinned = cfg.pinned_apps.contains(&exe_key);
                                let is_drag_source =
                                    currently_dragging.as_deref() == Some(exe_key.as_str());
                                let (strip_rect, handle_resp) = show_app_strip(
                                    ui,
                                    s,
                                    cfg.volume_step,
                                    is_pinned,
                                    is_drag_source,
                                    snap.routing_supported,
                                    258.0,
                                    actions,
                                );
                                if handle_resp.drag_started() {
                                    ui.data_mut(|d| d.insert_temp(drag_id, exe_key.clone()));
                                }
                                if let Some(src) = &currently_dragging {
                                    if src != &exe_key {
                                        if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                                            if strip_rect.contains(ptr) {
                                                ui.painter().rect_stroke(
                                                    strip_rect,
                                                    CornerRadius::same(10),
                                                    Stroke::new(1.5_f32, theme::OK),
                                                    egui::StrokeKind::Inside,
                                                );
                                                if ui.input(|i| i.pointer.any_released()) {
                                                    dropped_pair =
                                                        Some((src.clone(), exe_key.clone()));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        });
                    });
            } else {
                if scroll_delta.abs() > 0.1 {
                    *scroll_offset_x = (*scroll_offset_x + scroll_delta).max(0.0);
                }

                let scroll_out = egui::ScrollArea::horizontal()
                    .id_salt("apps_horizontal_scroll")
                    .horizontal_scroll_offset(*scroll_offset_x)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;

                            if visible.is_empty() {
                                ui.add_space(16.0);
                                ui.vertical(|ui| {
                                    ui.add_space(master_height * 0.42);
                                    ui.label(
                                        RichText::new(
                                            "No hay aplicaciones con sesiones de audio visibles.",
                                        )
                                        .color(theme::TEXT_MUTED)
                                        .size(12.5),
                                    );
                                });
                            }

                            for s in &visible {
                                let exe_key = s.exe_name.to_lowercase();
                                let is_pinned = cfg.pinned_apps.contains(&exe_key);
                                let is_drag_source =
                                    currently_dragging.as_deref() == Some(exe_key.as_str());

                                let (strip_rect, handle_resp) = show_app_strip(
                                    ui,
                                    s,
                                    cfg.volume_step,
                                    is_pinned,
                                    is_drag_source,
                                    snap.routing_supported,
                                    master_height,
                                    actions,
                                );

                                if handle_resp.drag_started() {
                                    ui.data_mut(|d| d.insert_temp(drag_id, exe_key.clone()));
                                }
                                if let Some(src) = &currently_dragging {
                                    if src != &exe_key {
                                        if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                                            if strip_rect.contains(ptr) {
                                                ui.painter().rect_stroke(
                                                    strip_rect,
                                                    CornerRadius::same(10),
                                                    Stroke::new(1.5_f32, theme::OK),
                                                    egui::StrokeKind::Inside,
                                                );
                                                if ui.input(|i| i.pointer.any_released()) {
                                                    dropped_pair =
                                                        Some((src.clone(), exe_key.clone()));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        });
                    });

                *scroll_offset_x = scroll_out.state.offset.x;
            }
        }

        if let Some(pair) = dropped_pair {
            actions.reorder_apps = Some(pair);
            ui.data_mut(|d| d.remove::<String>(drag_id));
        } else if ui.input(|i| i.pointer.any_released()) && currently_dragging.is_some() {
            ui.data_mut(|d| d.remove::<String>(drag_id));
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn show_master_strip(
    ui: &mut Ui,
    alias: &str,
    device: Option<&crate::audio::AudioDevice>,
    accent: Color32,
    soft_bg: Color32,
    border_col: Color32,
    step: u8,
    id_tag: &str,
    strip_height: f32,
    actions: &mut ConsoleActions,
) {
    let is_default = device.map(|d| d.is_default).unwrap_or(false);
    let vol = device.map(|d| d.volume).unwrap_or(0);
    let muted = device.map(|d| d.muted).unwrap_or(false);
    let sub = device
        .map(|d| shorten_device_name(&d.name))
        .unwrap_or_else(|| "Desconectado".to_string());

    let frame_stroke = if is_default {
        Stroke::new(1.0_f32, border_col)
    } else {
        Stroke::new(1.0_f32, theme::BORDER)
    };

    Frame::new()
        .fill(theme::BG_MASTER)
        .stroke(frame_stroke)
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::symmetric(12, 16))
        .show(ui, |ui| {
            ui.set_width(142.0);
            ui.set_min_height(strip_height - 32.0);
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 10.5;
                ui.label(
                    RichText::new("MASTER")
                        .font(theme::bold(10.5))
                        .color(accent),
                );
                ui.label(
                    RichText::new(alias)
                        .font(theme::semibold(16.0))
                        .color(theme::TEXT_PRIMARY),
                );
                ui.label(RichText::new(sub).size(11.5).color(theme::TEXT_MUTED));

                let pill_btn = egui::Button::new(
                    RichText::new(if is_default { "DEFAULT" } else { "Usar" })
                        .font(theme::semibold(11.5))
                        .color(if is_default { accent } else { theme::TEXT_MUTED }),
                )
                .fill(if is_default {
                    soft_bg
                } else {
                    Color32::TRANSPARENT
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if is_default { border_col } else { theme::BORDER },
                ))
                .corner_radius(CornerRadius::same(99));

                if ui.add_enabled(device.is_some(), pill_btn).clicked() {
                    if let Some(d) = device {
                        actions.set_default = Some(d.id.clone());
                    }
                }

                let (_, new_vol) =
                    rotary_knob(ui, egui::Id::new(id_tag), vol, accent, muted, 118.0, step);
                if let (Some(nv), Some(d)) = (new_vol, device) {
                    actions.master_vol = Some((d.id.clone(), nv));
                }

                if let Some(sv) = step_buttons(ui, vol, step) {
                    if let Some(d) = device {
                        actions.master_vol = Some((d.id.clone(), sv));
                    }
                }

                let mute_btn = egui::Button::new(
                    RichText::new(if muted { "MUTED" } else { "MUTE" })
                        .font(theme::bold(11.5))
                        .color(if muted {
                            theme::DANGER
                        } else {
                            theme::TEXT_MUTED
                        }),
                )
                .fill(if muted {
                    theme::DANGER_SOFT
                } else {
                    theme::BG_KNOB_INNER
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if muted {
                        theme::DANGER_BORDER
                    } else {
                        theme::BORDER
                    },
                ))
                .corner_radius(CornerRadius::same(8));

                if ui
                    .add_enabled_ui(device.is_some(), |ui| {
                        ui.add_sized(Vec2::new(138.0, 30.0), mute_btn)
                    })
                    .inner
                    .clicked()
                {
                    if let Some(d) = device {
                        actions.master_mute = Some((d.id.clone(), !muted));
                    }
                }
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn show_app_row_compact(
    ui: &mut Ui,
    s: &AppSession,
    step: u8,
    is_pinned: bool,
    is_drag_source: bool,
    routing_supported: bool,
    actions: &mut ConsoleActions,
) -> (egui::Rect, egui::Response) {
    let accent = match s.route {
        RouteTarget::Speakers => theme::SPK,
        RouteTarget::Headphones => theme::HP,
        RouteTarget::Bluetooth => theme::BT,
        RouteTarget::Default => theme::DEFAULT_ROUTE,
    };

    let inner_w = (ui.available_width() - 22.0).max(200.0);

    let mut handle_resp = None;
    let frame_resp = Frame::new()
        .fill(theme::BG_STRIP)
        .stroke(Stroke::new(
            1.0_f32,
            if is_drag_source {
                theme::OK
            } else {
                theme::BORDER
            },
        ))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            ui.allocate_ui_with_layout(
                Vec2::new(inner_w, 34.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;

                    handle_resp = Some(draw_drag_grip(ui));
                    if draw_pin_star(ui, is_pinned).clicked() {
                        actions.toggle_pin = Some(s.exe_name.to_lowercase());
                    }

                    // Nombre + puntito verde si suena
                    ui.allocate_ui_with_layout(
                        Vec2::new(135.0, 28.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            if s.is_playing {
                                let (d, _) =
                                    ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
                                ui.painter().circle_filled(d.center(), 2.8, theme::OK);
                            }
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&s.display_name)
                                        .font(theme::semibold(12.5))
                                        .color(theme::TEXT_PRIMARY),
                                )
                                .truncate(),
                            );
                        },
                    );

                    draw_route_segmented(ui, s, routing_supported, 24.0, actions);

                    draw_compact_vol_controls(ui, s, accent, step, actions);
                },
            );
        });

    (
        frame_resp.response.rect,
        handle_resp.expect("drag handle creado"),
    )
}

fn draw_route_segmented(
    ui: &mut Ui,
    s: &AppSession,
    routing_supported: bool,
    btn_w: f32,
    actions: &mut ConsoleActions,
) {
    Frame::new()
        .fill(theme::BG_CONTROL)
        .stroke(Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for target in [
                    RouteTarget::Default,
                    RouteTarget::Speakers,
                    RouteTarget::Headphones,
                    RouteTarget::Bluetooth,
                ] {
                    let active = s.route == target;
                    let (bg, fg) = if active {
                        match target {
                            RouteTarget::Default => (theme::DEFAULT_SEG_BG, theme::TEXT_PRIMARY),
                            RouteTarget::Speakers => (theme::SPK_SOFT, theme::SPK),
                            RouteTarget::Headphones => (theme::HP_SOFT, theme::HP),
                            RouteTarget::Bluetooth => (theme::BT_SOFT, theme::BT),
                        }
                    } else {
                        (Color32::TRANSPARENT, theme::TEXT_MUTED)
                    };
                    let btn = egui::Button::new(
                        RichText::new(target.short_label())
                            .font(theme::bold(10.0))
                            .color(fg),
                    )
                    .fill(bg)
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(3));
                    if ui
                        .add_enabled_ui(routing_supported, |ui| {
                            ui.add_sized(Vec2::new(btn_w, 18.0), btn)
                        })
                        .inner
                        .on_hover_text(target.display_name())
                        .clicked()
                    {
                        actions.app_route = Some((s.exe_name.clone(), target));
                    }
                }
            });
        });
}

fn draw_compact_vol_controls(
    ui: &mut Ui,
    s: &AppSession,
    accent: Color32,
    step: u8,
    actions: &mut ConsoleActions,
) {
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), 22.0),
        Layout::right_to_left(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 5.0;

        let mute_btn = egui::Button::new(
            RichText::new(if s.muted { "MUTED" } else { "MUTE" })
                .font(theme::bold(9.5))
                .color(if s.muted {
                    theme::DANGER
                } else {
                    theme::TEXT_MUTED
                }),
        )
        .fill(if s.muted {
            theme::DANGER_SOFT
        } else {
            theme::BG_KNOB_INNER
        })
        .stroke(Stroke::new(
            1.0_f32,
            if s.muted {
                theme::DANGER_BORDER
            } else {
                theme::BORDER
            },
        ))
        .corner_radius(CornerRadius::same(5));
        if ui.add_sized(Vec2::new(48.0, 21.0), mute_btn).clicked() {
            actions.app_mute = Some((s.exe_name.clone(), !s.muted));
        }

        let plus = egui::Button::new(
            RichText::new("+")
                .font(theme::bold(12.0))
                .color(theme::TEXT_MUTED),
        )
        .fill(theme::BG_KNOB_INNER)
        .stroke(Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(CornerRadius::same(5));
        if ui
            .add_sized(Vec2::new(22.0, 20.0), plus)
            .on_hover_text(format!("+{step}%"))
            .clicked()
        {
            actions.app_vol = Some((
                s.exe_name.clone(),
                s.volume.saturating_add(step).min(100),
            ));
        }

        let minus = egui::Button::new(
            RichText::new("−")
                .font(theme::bold(12.0))
                .color(theme::TEXT_MUTED),
        )
        .fill(theme::BG_KNOB_INNER)
        .stroke(Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(CornerRadius::same(5));
        if ui
            .add_sized(Vec2::new(22.0, 20.0), minus)
            .on_hover_text(format!("-{step}%"))
            .clicked()
        {
            actions.app_vol = Some((s.exe_name.clone(), s.volume.saturating_sub(step)));
        }

        ui.add_sized(
            [34.0, 20.0],
            egui::Label::new(
                RichText::new(format!("{}%", s.volume))
                    .font(theme::bold(11.0))
                    .color(if s.muted {
                        theme::TEXT_DIM
                    } else {
                        theme::TEXT_PRIMARY
                    }),
            ),
        );

        let bar_w = (ui.available_width() - 4.0).max(36.0);
        let (bar_rect, bar_resp) =
            ui.allocate_exact_size(Vec2::new(bar_w, 20.0), Sense::click_and_drag());
        let active_col = if s.muted {
            Color32::from_rgb(0x4B, 0x55, 0x63)
        } else {
            accent
        };

        if bar_resp.dragged() || bar_resp.clicked() {
            if let Some(ptr) = bar_resp.interact_pointer_pos() {
                let t = ((ptr.x - bar_rect.left()) / bar_rect.width()).clamp(0.0, 1.0);
                let nv = (t * 100.0).round() as u8;
                if nv != s.volume {
                    actions.app_vol = Some((s.exe_name.clone(), nv));
                }
            }
        }
        if bar_resp.hovered() {
            let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll_y.abs() > 0.5 {
                let dir = if scroll_y > 0.0 { 1 } else { -1 };
                let v = (s.volume as i32 + dir * step.max(1) as i32).clamp(0, 100) as u8;
                if v != s.volume {
                    actions.app_vol = Some((s.exe_name.clone(), v));
                }
            }
        }

        if ui.is_rect_visible(bar_rect) {
            let cy = bar_rect.center().y;
            let track_rect = egui::Rect::from_min_max(
                Pos2::new(bar_rect.left(), cy - 2.5),
                Pos2::new(bar_rect.right(), cy + 2.5),
            );
            ui.painter()
                .rect_filled(track_rect, CornerRadius::same(99), theme::TRACK_BG);

            let frac = s.volume as f32 / 100.0;
            let fill_x = bar_rect.left() + bar_rect.width() * frac;
            let fill_rect = egui::Rect::from_min_max(
                Pos2::new(bar_rect.left(), cy - 2.5),
                Pos2::new(fill_x, cy + 2.5),
            );
            ui.painter()
                .rect_filled(fill_rect, CornerRadius::same(99), active_col);

            let thumb_r = if bar_resp.hovered() || bar_resp.dragged() {
                6.5
            } else {
                5.5
            };
            ui.painter()
                .circle_filled(Pos2::new(fill_x, cy), thumb_r, active_col);
        }
        },
    );
}

#[allow(clippy::too_many_arguments)]
fn show_app_strip(
    ui: &mut Ui,
    s: &AppSession,
    step: u8,
    is_pinned: bool,
    is_drag_source: bool,
    routing_supported: bool,
    strip_height: f32,
    actions: &mut ConsoleActions,
) -> (egui::Rect, egui::Response) {
    let width = 152.0;
    let knob_size = 112.0;
    let accent = match s.route {
        RouteTarget::Speakers => theme::SPK,
        RouteTarget::Headphones => theme::HP,
        RouteTarget::Bluetooth => theme::BT,
        RouteTarget::Default => theme::DEFAULT_ROUTE,
    };

    let mut handle_resp = None;
    let frame_resp = Frame::new()
        .fill(theme::BG_STRIP)
        .stroke(Stroke::new(
            1.0_f32,
            if is_drag_source {
                theme::OK
            } else {
                theme::BORDER
            },
        ))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::symmetric(13, 14))
        .show(ui, |ui| {
            ui.set_width(width);
            ui.set_min_height(strip_height - 28.0);
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 9.5;

                // Barra superior: grip vectorial y estrella vectorial
                ui.horizontal(|ui| {
                    handle_resp = Some(draw_drag_grip(ui));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if draw_pin_star(ui, is_pinned).clicked() {
                            actions.toggle_pin = Some(s.exe_name.to_lowercase());
                        }
                    });
                });

                // Nombre + puntito verde si reproduce audio
                ui.horizontal(|ui| {
                    let text_w = ui.fonts(|f| {
                        f.layout_no_wrap(
                            s.display_name.clone(),
                            theme::semibold(15.0),
                            theme::TEXT_PRIMARY,
                        )
                        .rect
                        .width()
                    });
                    let dot_w = if s.is_playing { 10.0 } else { 0.0 };
                    let pad = ((width - text_w - dot_w) * 0.5).max(0.0);
                    ui.add_space(pad);
                    if s.is_playing {
                        let (d, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                        ui.painter().circle_filled(d.center(), 3.2, theme::OK);
                    }
                    ui.add(
                        egui::Label::new(
                            RichText::new(&s.display_name)
                                .font(theme::semibold(15.0))
                                .color(theme::TEXT_PRIMARY),
                        )
                        .truncate(),
                    );
                });

                ui.add(
                    egui::Label::new(
                        RichText::new(&s.exe_name)
                            .size(11.0)
                            .color(theme::TEXT_MUTED),
                    )
                    .truncate(),
                );

                // Selector segmentado D | P | A | B
                Frame::new()
                    .fill(theme::BG_CONTROL)
                    .stroke(Stroke::new(1.0_f32, theme::BORDER))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(3))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            let seg_w = (width - 15.0) / 4.0;
                            for target in [
                                RouteTarget::Default,
                                RouteTarget::Speakers,
                                RouteTarget::Headphones,
                                RouteTarget::Bluetooth,
                            ] {
                                let active = s.route == target;
                                let (bg, fg) = if active {
                                    match target {
                                        RouteTarget::Default => {
                                            (theme::DEFAULT_SEG_BG, theme::TEXT_PRIMARY)
                                        }
                                        RouteTarget::Speakers => (theme::SPK_SOFT, theme::SPK),
                                        RouteTarget::Headphones => (theme::HP_SOFT, theme::HP),
                                        RouteTarget::Bluetooth => (theme::BT_SOFT, theme::BT),
                                    }
                                } else {
                                    (Color32::TRANSPARENT, theme::TEXT_MUTED)
                                };
                                let btn = egui::Button::new(
                                    RichText::new(target.short_label())
                                        .font(theme::bold(11.5))
                                        .color(fg),
                                )
                                .fill(bg)
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(5));
                                if ui
                                    .add_enabled_ui(routing_supported, |ui| {
                                        ui.add_sized(Vec2::new(seg_w, 26.0), btn)
                                    })
                                    .inner
                                    .on_hover_text(target.display_name())
                                    .clicked()
                                {
                                    actions.app_route = Some((s.exe_name.clone(), target));
                                }
                            }
                        });
                    });

                // Knob rotatorio
                let (_, new_vol) = rotary_knob(
                    ui,
                    egui::Id::new(("app_knob", &s.exe_name)),
                    s.volume,
                    accent,
                    s.muted,
                    knob_size,
                    step,
                );
                if let Some(nv) = new_vol {
                    actions.app_vol = Some((s.exe_name.clone(), nv));
                }

                // Botones - 5% +
                if let Some(sv) = step_buttons(ui, s.volume, step) {
                    actions.app_vol = Some((s.exe_name.clone(), sv));
                }

                // Botón MUTE
                let mute_btn = egui::Button::new(
                    RichText::new(if s.muted { "MUTED" } else { "MUTE" })
                        .font(theme::bold(11.5))
                        .color(if s.muted {
                            theme::DANGER
                        } else {
                            theme::TEXT_MUTED
                        }),
                )
                .fill(if s.muted {
                    theme::DANGER_SOFT
                } else {
                    theme::BG_KNOB_INNER
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if s.muted {
                        theme::DANGER_BORDER
                    } else {
                        theme::BORDER
                    },
                ))
                .corner_radius(CornerRadius::same(8));

                if ui.add_sized(Vec2::new(width, 29.0), mute_btn).clicked() {
                    actions.app_mute = Some((s.exe_name.clone(), !s.muted));
                }
            });
        });

    (
        frame_resp.response.rect,
        handle_resp.expect("drag handle creado"),
    )
}

fn short_profile_label(name: &str) -> String {
    let low = name.to_lowercase();
    if low.contains("parlante") && low.contains("bluetooth") {
        return "P+B".to_string();
    }
    if low.contains("música") && low.contains("discord") {
        return "M+D".to_string();
    }
    if low.contains("auricular") {
        return "Auri".to_string();
    }
    if low.contains("parlante") {
        return "Parl".to_string();
    }
    if low.contains("bluetooth") || low == "bt" {
        return "BT".to_string();
    }
    name.chars().take(6).collect()
}

pub fn show_mini_b(
    ui: &mut Ui,
    cfg: &AppConfig,
    snap: &AudioSnapshot,
    actions: &mut ConsoleActions,
) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 9.0;

        // Header mini: dot verde + título + Pin (Always on Top) + Expandir
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
            ui.painter().circle_filled(dot_rect.center(), 3.4, theme::OK);
            ui.label(
                RichText::new("Sound Dashboard")
                    .font(theme::semibold(12.0))
                    .color(theme::TEXT_PRIMARY),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if tool_btn(ui, "Max", false)
                    .on_hover_text("Expandir al modo completo")
                    .clicked()
                {
                    actions.toggle_mini = true;
                }
                if tool_btn(ui, "Top", cfg.mini_always_on_top)
                    .on_hover_text("Mantener siempre encima")
                    .clicked()
                {
                    actions.toggle_mini_top = true;
                }
            });
        });

        // Dos filas maestras: Parlantes y Auriculares
        show_mini_device_row(
            ui,
            &cfg.aliases.speakers.label,
            snap.speakers(),
            theme::SPK,
            cfg.volume_step,
            actions,
        );
        show_mini_device_row(
            ui,
            &cfg.aliases.headphones.label,
            snap.headphones(),
            theme::HP,
            cfg.volume_step,
            actions,
        );
        if snap.bluetooth().is_some() {
            show_mini_device_row(
                ui,
                &cfg.aliases.bluetooth.label,
                snap.bluetooth(),
                theme::BT,
                cfg.volume_step,
                actions,
            );
        }

        // Chips de perfiles en 1 clic (hasta 5: M+D, Auri, Parl, BT, P+B)
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let count = cfg.profiles.len().min(5).max(1) as f32;
            let chip_w = (ui.available_width() - 4.0 * (count - 1.0)) / count;
            for (idx, p) in cfg.profiles.iter().take(5).enumerate() {
                let is_active = cfg.active_profile == Some(idx);
                let btn = egui::Button::new(
                    RichText::new(short_profile_label(&p.name))
                        .font(theme::semibold(10.5))
                        .color(if is_active {
                            theme::OK_TEXT
                        } else {
                            theme::TEXT_MUTED
                        }),
                )
                .fill(if is_active {
                    theme::OK_SOFT
                } else {
                    theme::BG_STRIP
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if is_active {
                        theme::OK_BORDER
                    } else {
                        theme::BORDER
                    },
                ))
                .corner_radius(CornerRadius::same(6));
                if ui
                    .add_sized(Vec2::new(chip_w, 24.0), btn)
                    .on_hover_text(&p.name)
                    .clicked()
                {
                    actions.apply_profile = Some(idx);
                }
            }
        });
    });
}

fn show_mini_device_row(
    ui: &mut Ui,
    alias: &str,
    device: Option<&crate::audio::AudioDevice>,
    accent: Color32,
    step: u8,
    actions: &mut ConsoleActions,
) {
    let vol = device.map(|d| d.volume).unwrap_or(0);
    let muted = device.map(|d| d.muted).unwrap_or(false);

    Frame::new()
        .fill(theme::BG_STRIP)
        .stroke(Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(9, 7))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(alias)
                            .font(theme::semibold(11.5))
                            .color(accent),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(if muted {
                                "MUTE".to_string()
                            } else {
                                format!("{vol}%")
                            })
                            .font(theme::bold(11.0))
                            .color(if muted {
                                theme::DANGER
                            } else {
                                theme::TEXT_PRIMARY
                            }),
                        );
                    });
                });

                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), 22.0),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;

                        let mute_btn = egui::Button::new(
                            RichText::new("M")
                                .font(theme::bold(10.0))
                                .color(if muted {
                                    theme::DANGER
                                } else {
                                    theme::TEXT_MUTED
                                }),
                        )
                        .fill(if muted {
                            theme::DANGER_SOFT
                        } else {
                            theme::BG_KNOB_INNER
                        })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if muted {
                                theme::DANGER_BORDER
                            } else {
                                theme::BORDER
                            },
                        ))
                        .corner_radius(CornerRadius::same(5));
                        if ui
                            .add_enabled_ui(device.is_some(), |ui| {
                                ui.add_sized(Vec2::new(22.0, 20.0), mute_btn)
                            })
                            .inner
                            .clicked()
                        {
                            if let Some(d) = device {
                                actions.master_mute = Some((d.id.clone(), !muted));
                            }
                        }

                        let plus = egui::Button::new(
                            RichText::new("+")
                                .font(theme::bold(12.0))
                                .color(theme::TEXT_MUTED),
                        )
                        .fill(theme::BG_KNOB_INNER)
                        .stroke(Stroke::new(1.0_f32, theme::BORDER))
                        .corner_radius(CornerRadius::same(5));
                        if ui
                            .add_enabled_ui(device.is_some(), |ui| {
                                ui.add_sized(Vec2::new(20.0, 20.0), plus)
                            })
                            .inner
                            .clicked()
                        {
                            if let Some(d) = device {
                                actions.master_vol =
                                    Some((d.id.clone(), vol.saturating_add(step).min(100)));
                            }
                        }

                        let minus = egui::Button::new(
                            RichText::new("−")
                                .font(theme::bold(12.0))
                                .color(theme::TEXT_MUTED),
                        )
                        .fill(theme::BG_KNOB_INNER)
                        .stroke(Stroke::new(1.0_f32, theme::BORDER))
                        .corner_radius(CornerRadius::same(5));
                        if ui
                            .add_enabled_ui(device.is_some(), |ui| {
                                ui.add_sized(Vec2::new(20.0, 20.0), minus)
                            })
                            .inner
                            .clicked()
                        {
                            if let Some(d) = device {
                                actions.master_vol =
                                    Some((d.id.clone(), vol.saturating_sub(step)));
                            }
                        }

                        // Slider horizontal elástico
                        let bar_w = (ui.available_width() - 4.0).max(50.0);
                        let (bar_rect, bar_resp) =
                            ui.allocate_exact_size(Vec2::new(bar_w, 20.0), Sense::click_and_drag());
                        let active_col = if muted {
                            Color32::from_rgb(0x4B, 0x55, 0x63)
                        } else {
                            accent
                        };
                        if (bar_resp.dragged() || bar_resp.clicked()) && device.is_some() {
                            if let Some(ptr) = bar_resp.interact_pointer_pos() {
                                let t = ((ptr.x - bar_rect.left()) / bar_rect.width()).clamp(0.0, 1.0);
                                let nv = (t * 100.0).round() as u8;
                                if nv != vol {
                                    if let Some(d) = device {
                                        actions.master_vol = Some((d.id.clone(), nv));
                                    }
                                }
                            }
                        }
                        if bar_resp.hovered() && device.is_some() {
                            let sy = ui.input(|i| i.smooth_scroll_delta.y);
                            if sy.abs() > 0.5 {
                                let dir = if sy > 0.0 { 1 } else { -1 };
                                let v = (vol as i32 + dir * step.max(1) as i32).clamp(0, 100) as u8;
                                if v != vol {
                                    if let Some(d) = device {
                                        actions.master_vol = Some((d.id.clone(), v));
                                    }
                                }
                            }
                        }
                        if ui.is_rect_visible(bar_rect) {
                            let cy = bar_rect.center().y;
                            let track = egui::Rect::from_min_max(
                                Pos2::new(bar_rect.left(), cy - 2.0),
                                Pos2::new(bar_rect.right(), cy + 2.0),
                            );
                            ui.painter()
                                .rect_filled(track, CornerRadius::same(99), theme::TRACK_BG);
                            let fx = bar_rect.left() + bar_rect.width() * (vol as f32 / 100.0);
                            let fill = egui::Rect::from_min_max(
                                Pos2::new(bar_rect.left(), cy - 2.0),
                                Pos2::new(fx, cy + 2.0),
                            );
                            ui.painter()
                                .rect_filled(fill, CornerRadius::same(99), active_col);
                            ui.painter().circle_filled(
                                Pos2::new(fx, cy),
                                if bar_resp.hovered() || bar_resp.dragged() {
                                    6.0
                                } else {
                                    5.0
                                },
                                active_col,
                            );
                        }
                    },
                );
            });
        });
}

fn shorten_device_name(name: &str) -> String {
    let inner = if let (Some(start), Some(end)) = (name.find('('), name.rfind(')')) {
        if end > start {
            &name[start + 1..end]
        } else {
            name
        }
    } else {
        name
    };
    if let Some(first) = inner.split_whitespace().next() {
        if first.eq_ignore_ascii_case("Auriculares USB") {
            return "Auriculares USB".to_string();
        }
        if first.eq_ignore_ascii_case("Bluetooth") {
            return "Auriculares Bluetooth".to_string();
        }
        if first.to_lowercase().starts_with("sistema") {
            return first.to_string();
        }
    }
    inner.chars().take(16).collect()
}
