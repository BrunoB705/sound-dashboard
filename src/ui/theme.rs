use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};
use std::sync::Arc;

pub const BG_WINDOW: Color32 = Color32::from_rgb(0x10, 0x12, 0x16);
pub const BG_TOPBAR: Color32 = Color32::from_rgb(0x14, 0x17, 0x1E);
pub const BG_FILTERBAR: Color32 = Color32::from_rgb(0x12, 0x14, 0x1A);
pub const BG_STRIP: Color32 = Color32::from_rgb(0x17, 0x19, 0x20);
pub const BG_MASTER: Color32 = Color32::from_rgb(0x1A, 0x1D, 0x26);
pub const BG_KNOB_INNER: Color32 = Color32::from_rgb(0x10, 0x12, 0x17);
pub const BG_CONTROL: Color32 = Color32::from_rgb(0x0E, 0x10, 0x15);
pub const BG_INPUT: Color32 = Color32::from_rgb(0x0C, 0x0E, 0x13);
pub const BG_HOVER: Color32 = Color32::from_rgb(0x1C, 0x20, 0x2A);

pub const BORDER: Color32 = Color32::from_rgb(0x27, 0x2C, 0x38);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x1F, 0x24, 0x30);
pub const BORDER_HOVER: Color32 = Color32::from_rgb(0x3D, 0x46, 0x5C);
pub const TRACK_BG: Color32 = Color32::from_rgb(0x26, 0x2B, 0x36);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xEE, 0xF1, 0xF6);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x88, 0x92, 0xA4);
pub const TEXT_DIM: Color32 = Color32::from_rgb(0x67, 0x71, 0x85);

pub const SPK: Color32 = Color32::from_rgb(0xFB, 0x92, 0x3C);
pub const SPK_SOFT: Color32 = Color32::from_rgba_premultiplied(40, 23, 10, 41);
pub const SPK_BORDER: Color32 = Color32::from_rgb(0xA6, 0x62, 0x2A);

pub const HP: Color32 = Color32::from_rgb(0x38, 0xBD, 0xF8);
pub const HP_SOFT: Color32 = Color32::from_rgba_premultiplied(9, 30, 40, 41);
pub const HP_BORDER: Color32 = Color32::from_rgb(0x27, 0x7A, 0x9F);

pub const BT: Color32 = Color32::from_rgb(0xA7, 0x8B, 0xFA);
pub const BT_SOFT: Color32 = Color32::from_rgba_premultiplied(27, 22, 41, 41);
pub const BT_BORDER: Color32 = Color32::from_rgb(0x6D, 0x55, 0xB8);

pub const OK: Color32 = Color32::from_rgb(0x34, 0xD3, 0x99);
pub const OK_TEXT: Color32 = Color32::from_rgb(0x6E, 0xE7, 0xB7);
pub const OK_SOFT: Color32 = Color32::from_rgba_premultiplied(8, 30, 22, 36);
pub const OK_BORDER: Color32 = Color32::from_rgb(0x21, 0x7C, 0x5A);

pub const DANGER: Color32 = Color32::from_rgb(0xF8, 0x71, 0x71);
pub const DANGER_SOFT: Color32 = Color32::from_rgba_premultiplied(40, 18, 18, 41);
pub const DANGER_BORDER: Color32 = Color32::from_rgb(0x9E, 0x43, 0x43);

pub const DEFAULT_ROUTE: Color32 = Color32::from_rgb(0xCB, 0xD5, 0xE1);
pub const DEFAULT_SEG_BG: Color32 = Color32::from_rgb(0x29, 0x30, 0x40);
pub const GOLD: Color32 = Color32::from_rgb(0xFB, 0xBF, 0x24);

pub fn install_windows_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let try_load = |fonts: &mut FontDefinitions, key: &str, path: &str| -> bool {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(key.to_owned(), Arc::new(FontData::from_owned(bytes)));
            true
        } else {
            false
        }
    };

    let has_segoe = try_load(&mut fonts, "segoe_ui", r"C:\Windows\Fonts\segoeui.ttf");
    let has_segoe_sb = try_load(&mut fonts, "segoe_sb", r"C:\Windows\Fonts\seguisb.ttf");
    let has_consola = try_load(&mut fonts, "consola", r"C:\Windows\Fonts\consola.ttf");

    if has_segoe {
        let fam = fonts.families.entry(FontFamily::Proportional).or_default();
        fam.insert(0, "segoe_ui".to_owned());
    }

    if has_consola {
        let fam = fonts.families.entry(FontFamily::Monospace).or_default();
        fam.insert(0, "consola".to_owned());
    }

    // Familia "semibold" / "bold" para títulos, nombres y porcentajes
    let sb_fam = fonts
        .families
        .entry(FontFamily::Name("semibold".into()))
        .or_default();
    if has_segoe_sb {
        sb_fam.push("segoe_sb".to_owned());
    } else if has_segoe {
        sb_fam.push("segoe_ui".to_owned());
    }

    let bold_fam = fonts
        .families
        .entry(FontFamily::Name("bold".into()))
        .or_default();
    if has_segoe_sb {
        bold_fam.push("segoe_sb".to_owned());
    } else if has_segoe {
        bold_fam.push("segoe_ui".to_owned());
    }

    ctx.set_fonts(fonts);
}

pub fn semibold(size: f32) -> egui::FontId {
    egui::FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn bold(size: f32) -> egui::FontId {
    egui::FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn apply_dark_theme(ctx: &egui::Context) {
    install_windows_fonts(ctx);

    let mut visuals = Visuals::dark();
    visuals.dark_mode = true;
    visuals.window_fill = BG_WINDOW;
    visuals.panel_fill = BG_WINDOW;
    visuals.faint_bg_color = BG_TOPBAR;
    visuals.extreme_bg_color = BG_INPUT;
    visuals.code_bg_color = BG_INPUT;
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.override_text_color = None;

    // Noninteractive
    visuals.widgets.noninteractive.bg_fill = BG_STRIP;
    visuals.widgets.noninteractive.weak_bg_fill = BG_STRIP;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    // Inactive (botones, TextEdit, ComboBox en reposo)
    visuals.widgets.inactive.bg_fill = BG_CONTROL;
    visuals.widgets.inactive.weak_bg_fill = BG_CONTROL;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_MUTED);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    // Hovered
    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.hovered.weak_bg_fill = BG_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BORDER_HOVER);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    // Active / pressed
    visuals.widgets.active.bg_fill = Color32::from_rgb(0x23, 0x28, 0x36);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(0x23, 0x28, 0x36);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, HP_BORDER);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    // Open (ComboBox desplegado)
    visuals.widgets.open.bg_fill = BG_STRIP;
    visuals.widgets.open.weak_bg_fill = BG_STRIP;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, BORDER_HOVER);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.open.corner_radius = CornerRadius::same(6);

    visuals.selection.bg_fill = HP_SOFT;
    visuals.selection.stroke = Stroke::new(1.0_f32, HP);

    // Forzar SIEMPRE modo oscuro en egui 0.31 aunque Windows esté en modo claro
    ctx.options_mut(|o| o.theme_preference = egui::ThemePreference::Dark);
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_visuals_of(egui::Theme::Dark, visuals.clone());
    ctx.set_visuals_of(egui::Theme::Light, visuals);
}
