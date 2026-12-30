use crate::audio::AudioSnapshot;
use crate::config::AppConfig;
use crate::os::hotkeys::SUPPORTED_KEYS;
use crate::ui::theme;
use egui::{CornerRadius, Frame, Margin, RichText, Stroke, Ui};

pub struct SettingsUiResult {
    pub config_changed: bool,
    pub reload_hotkeys: bool,
}

pub fn show_settings_view(
    ui: &mut Ui,
    cfg: &mut AppConfig,
    snap: &AudioSnapshot,
) -> SettingsUiResult {
    let mut res = SettingsUiResult {
        config_changed: false,
        reload_hotkeys: false,
    };

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.heading(RichText::new("Ajustes").size(15.0).color(theme::TEXT_PRIMARY));
        ui.add_space(8.0);

        // Alias de dispositivos
        Frame::new()
            .fill(theme::BG_STRIP)
            .stroke(Stroke::new(1.0_f32, theme::BORDER))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Alias de dispositivos de salida")
                        .size(12.5)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.add_space(6.0);

                // Parlantes
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Alias P:").color(theme::SPK).strong());
                    if ui
                        .add(egui::TextEdit::singleline(&mut cfg.aliases.speakers.label).desired_width(120.0))
                        .changed()
                    {
                        res.config_changed = true;
                    }
                    let current_name = snap
                        .speakers()
                        .map(|d| d.name.as_str())
                        .unwrap_or("Sin detectar");
                    egui::ComboBox::from_id_salt("spk_device_pick")
                        .selected_text(current_name)
                        .width(260.0)
                        .show_ui(ui, |ui| {
                            for dev in &snap.devices {
                                let selected = cfg.aliases.speakers.device_id.as_deref() == Some(dev.id.as_str())
                                    || snap.speakers_id.as_deref() == Some(dev.id.as_str());
                                if ui.selectable_label(selected, &dev.name).clicked() {
                                    cfg.aliases.speakers.device_id = Some(dev.id.clone());
                                    cfg.aliases.speakers.name_hint = dev.name.clone();
                                    res.config_changed = true;
                                }
                            }
                        });
                });

                ui.add_space(4.0);

                // Auriculares
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Alias A:").color(theme::HP).strong());
                    if ui
                        .add(egui::TextEdit::singleline(&mut cfg.aliases.headphones.label).desired_width(120.0))
                        .changed()
                    {
                        res.config_changed = true;
                    }
                    let current_name = snap
                        .headphones()
                        .map(|d| d.name.as_str())
                        .unwrap_or("Sin detectar");
                    egui::ComboBox::from_id_salt("hp_device_pick")
                        .selected_text(current_name)
                        .width(260.0)
                        .show_ui(ui, |ui| {
                            for dev in &snap.devices {
                                let selected = cfg.aliases.headphones.device_id.as_deref() == Some(dev.id.as_str())
                                    || snap.headphones_id.as_deref() == Some(dev.id.as_str());
                                if ui.selectable_label(selected, &dev.name).clicked() {
                                    cfg.aliases.headphones.device_id = Some(dev.id.clone());
                                    cfg.aliases.headphones.name_hint = dev.name.clone();
                                    res.config_changed = true;
                                }
                            }
                        });
                });

                ui.add_space(4.0);

                // Bluetooth
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Alias B:").color(theme::BT).strong());
                    if ui
                        .add(egui::TextEdit::singleline(&mut cfg.aliases.bluetooth.label).desired_width(120.0))
                        .changed()
                    {
                        res.config_changed = true;
                    }
                    let current_name = snap
                        .bluetooth()
                        .map(|d| d.name.as_str())
                        .unwrap_or("Sin detectar");
                    egui::ComboBox::from_id_salt("bt_device_pick")
                        .selected_text(current_name)
                        .width(260.0)
                        .show_ui(ui, |ui| {
                            for dev in &snap.devices {
                                let selected = cfg.aliases.bluetooth.device_id.as_deref() == Some(dev.id.as_str())
                                    || snap.bluetooth_id.as_deref() == Some(dev.id.as_str());
                                if ui.selectable_label(selected, &dev.name).clicked() {
                                    cfg.aliases.bluetooth.device_id = Some(dev.id.clone());
                                    cfg.aliases.bluetooth.name_hint = dev.name.clone();
                                    res.config_changed = true;
                                }
                            }
                        });
                });
            });

        ui.add_space(10.0);

        // Preferencias generales
        Frame::new()
            .fill(theme::BG_STRIP)
            .stroke(Stroke::new(1.0_f32, theme::BORDER))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Comportamiento")
                        .size(12.5)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("Paso de volumen (botones −/+ y rueda):");
                    for s in [2u8, 5, 10] {
                        if ui.selectable_label(cfg.volume_step == s, format!("{s}%")).clicked() {
                            cfg.volume_step = s;
                            res.config_changed = true;
                        }
                    }
                });
                if ui
                    .checkbox(&mut cfg.start_minimized, "Iniciar minimizado en la bandeja del sistema")
                    .changed()
                {
                    res.config_changed = true;
                }
            });

        ui.add_space(10.0);

        // Atajos globales
        Frame::new()
            .fill(theme::BG_STRIP)
            .stroke(Stroke::new(1.0_f32, theme::BORDER))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Atajos de teclado globales")
                            .size(12.5)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Aplicar atajos").clicked() {
                            res.config_changed = true;
                            res.reload_hotkeys = true;
                        }
                    });
                });
                ui.add_space(6.0);

                let profiles_clone = cfg.profiles.clone();
                for (i, hk) in cfg.hotkeys.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut hk.enabled, "").changed() {
                            res.config_changed = true;
                            res.reload_hotkeys = true;
                        }
                        ui.add_sized(
                            [190.0, 20.0],
                            egui::Label::new(
                                RichText::new(hk.action.label(&profiles_clone))
                                    .size(12.0)
                                    .color(if hk.enabled {
                                        theme::TEXT_PRIMARY
                                    } else {
                                        theme::TEXT_DIM
                                    }),
                            ),
                        );
                        if ui.checkbox(&mut hk.ctrl, "Ctrl").changed() {
                            res.config_changed = true;
                            res.reload_hotkeys = true;
                        }
                        if ui.checkbox(&mut hk.alt, "Alt").changed() {
                            res.config_changed = true;
                            res.reload_hotkeys = true;
                        }
                        if ui.checkbox(&mut hk.shift, "Shift").changed() {
                            res.config_changed = true;
                            res.reload_hotkeys = true;
                        }
                        egui::ComboBox::from_id_salt(("hk_key", i))
                            .selected_text(&hk.key)
                            .width(68.0)
                            .show_ui(ui, |ui| {
                                for k in SUPPORTED_KEYS {
                                    if ui.selectable_label(hk.key == *k, *k).clicked() {
                                        hk.key = (*k).to_string();
                                        res.config_changed = true;
                                        res.reload_hotkeys = true;
                                    }
                                }
                            });
                    });
                }
            });

        ui.add_space(8.0);
        ui.label(
            RichText::new(format!(
                "Archivo de configuración: {}",
                crate::config::config_path().display()
            ))
            .size(10.5)
            .color(theme::TEXT_DIM),
        );
    });

    res
}
