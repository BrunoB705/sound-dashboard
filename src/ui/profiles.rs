use crate::audio::AudioSnapshot;
use crate::config::{AppConfig, Profile, RouteTarget};
use crate::ui::theme;
use egui::{CornerRadius, Frame, Margin, RichText, Stroke, Ui};
use std::collections::BTreeMap;

pub struct ProfileUiAction {
    pub apply_index: Option<usize>,
    pub config_changed: bool,
}

pub fn show_profiles_view(
    ui: &mut Ui,
    cfg: &mut AppConfig,
    snap: &AudioSnapshot,
    new_profile_name: &mut String,
    new_route_exe: &mut String,
    selected_edit: &mut Option<usize>,
) -> ProfileUiAction {
    let mut action = ProfileUiAction {
        apply_index: None,
        config_changed: false,
    };

    ui.horizontal(|ui| {
        ui.heading(RichText::new("Perfiles y Presets").size(15.0).color(theme::TEXT_PRIMARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("+ Nuevo perfil").clicked() {
                let name = if new_profile_name.trim().is_empty() {
                    format!("Perfil {}", cfg.profiles.len() + 1)
                } else {
                    new_profile_name.trim().to_string()
                };
                cfg.profiles.push(Profile {
                    name,
                    default_device: Some(RouteTarget::Headphones),
                    app_routes: BTreeMap::new(),
                    route_all_to: None,
                });
                *selected_edit = Some(cfg.profiles.len() - 1);
                new_profile_name.clear();
                action.config_changed = true;
            }
            ui.add(
                egui::TextEdit::singleline(new_profile_name)
                    .hint_text("Nombre del nuevo perfil...")
                    .desired_width(170.0),
            );
        });
    });

    ui.add_space(8.0);

    let mut to_delete = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        for idx in 0..cfg.profiles.len() {
            let is_active = cfg.active_profile == Some(idx);
            let is_editing = *selected_edit == Some(idx);

            let stroke = if is_active {
                Stroke::new(1.0_f32, theme::OK)
            } else {
                Stroke::new(1.0_f32, theme::BORDER)
            };

            Frame::new()
                .fill(theme::BG_STRIP)
                .stroke(stroke)
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(&cfg.profiles[idx].name)
                                    .size(13.5)
                                    .strong()
                                    .color(theme::TEXT_PRIMARY),
                            );
                            let mut parts = Vec::new();
                            if let Some(d) = cfg.profiles[idx].default_device {
                                parts.push(format!("Default: {}", d.display_name()));
                            }
                            if let Some(all) = cfg.profiles[idx].route_all_to {
                                parts.push(format!("Todas → {}", all.display_name()));
                            }
                            if !cfg.profiles[idx].app_routes.is_empty() {
                                let rules: Vec<String> = cfg.profiles[idx]
                                    .app_routes
                                    .iter()
                                    .map(|(k, v)| format!("{k} → {}", v.display_name()))
                                    .collect();
                                parts.push(rules.join(" · "));
                            }
                            ui.label(
                                RichText::new(if parts.is_empty() {
                                    "Sin reglas configuradas".to_string()
                                } else {
                                    parts.join("  |  ")
                                })
                                .size(11.0)
                                .color(theme::TEXT_MUTED),
                            );
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if cfg.profiles.len() > 1 && ui.button("Eliminar").clicked() {
                                to_delete = Some(idx);
                            }
                            if ui.button(if is_editing { "Cerrar" } else { "Editar" }).clicked() {
                                *selected_edit = if is_editing { None } else { Some(idx) };
                            }
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(if is_active { "Activo" } else { "Aplicar" })
                                            .color(if is_active {
                                                theme::OK
                                            } else {
                                                theme::TEXT_PRIMARY
                                            }),
                                    )
                                    .fill(if is_active { theme::OK_SOFT } else { theme::BG_MASTER }),
                                )
                                .clicked()
                            {
                                action.apply_index = Some(idx);
                            }
                        });
                    });

                    if is_editing {
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(6.0);
                        let profile = &mut cfg.profiles[idx];

                        ui.horizontal(|ui| {
                            ui.label("Nombre:");
                            if ui.text_edit_singleline(&mut profile.name).changed() {
                                action.config_changed = true;
                            }
                        });

                        ui.horizontal(|ui| {
                            ui.label("Predeterminado:");
                            for opt in [
                                None,
                                Some(RouteTarget::Headphones),
                                Some(RouteTarget::Speakers),
                                Some(RouteTarget::Bluetooth),
                            ] {
                                let label = match opt {
                                    None => "No cambiar",
                                    Some(r) => r.display_name(),
                                };
                                if ui.selectable_label(profile.default_device == opt, label).clicked() {
                                    profile.default_device = opt;
                                    action.config_changed = true;
                                }
                            }
                        });

                        ui.horizontal(|ui| {
                            ui.label("Enviar todas a:");
                            for opt in [
                                None,
                                Some(RouteTarget::Default),
                                Some(RouteTarget::Speakers),
                                Some(RouteTarget::Headphones),
                                Some(RouteTarget::Bluetooth),
                            ] {
                                let label = match opt {
                                    None => "Reglas individuales",
                                    Some(r) => r.display_name(),
                                };
                                if ui.selectable_label(profile.route_all_to == opt, label).clicked() {
                                    profile.route_all_to = opt;
                                    action.config_changed = true;
                                }
                            }
                        });

                        ui.add_space(4.0);
                        ui.label(RichText::new("Reglas por aplicación (.exe):").size(11.5).color(theme::TEXT_MUTED));
                        let mut remove_key = None;
                        for (exe, target) in profile.app_routes.iter_mut() {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(exe).monospace().size(11.5));
                                for r in [
                                    RouteTarget::Default,
                                    RouteTarget::Speakers,
                                    RouteTarget::Headphones,
                                    RouteTarget::Bluetooth,
                                ] {
                                    if ui.selectable_label(*target == r, r.short_label()).clicked() {
                                        *target = r;
                                        action.config_changed = true;
                                    }
                                }
                                if ui.small_button("Quitar").clicked() {
                                    remove_key = Some(exe.clone());
                                }
                            });
                        }
                        if let Some(k) = remove_key {
                            profile.app_routes.remove(&k);
                            action.config_changed = true;
                        }

                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(new_route_exe)
                                    .hint_text("ej. chrome.exe")
                                    .desired_width(140.0),
                            );
                            if ui.small_button("+ Agregar regla").clicked() && !new_route_exe.trim().is_empty() {
                                profile
                                    .app_routes
                                    .insert(new_route_exe.trim().to_lowercase(), RouteTarget::Speakers);
                                new_route_exe.clear();
                                action.config_changed = true;
                            }
                            if !snap.sessions.is_empty() {
                                egui::ComboBox::from_id_salt(("add_active_app", idx))
                                    .selected_text("Desde activas...")
                                    .show_ui(ui, |ui| {
                                        for s in &snap.sessions {
                                            if ui.selectable_label(false, &s.exe_name).clicked() {
                                                profile.app_routes.insert(
                                                    s.exe_name.to_lowercase(),
                                                    s.route,
                                                );
                                                action.config_changed = true;
                                            }
                                        }
                                    });
                            }
                        });
                    }
                });
            ui.add_space(6.0);
        }
    });

    if let Some(del_idx) = to_delete {
        cfg.profiles.remove(del_idx);
        if cfg.active_profile == Some(del_idx) {
            cfg.active_profile = None;
        }
        *selected_edit = None;
        action.config_changed = true;
    }

    action
}
