use egui::{Color32, CornerRadius, Stroke, Visuals};

pub const BG_WINDOW: Color32 = Color32::from_rgb(0x10, 0x12, 0x16);
pub const BG_TOPBAR: Color32 = Color32::from_rgb(0x14, 0x17, 0x1E);
pub const BG_FILTERBAR: Color32 = Color32::from_rgb(0x12, 0x14, 0x1A);
pub const BG_STRIP: Color32 = Color32::from_rgb(0x17, 0x19, 0x20);
pub const BG_MASTER: Color32 = Color32::from_rgb(0x1A, 0x1D, 0x26);
pub const BG_KNOB_INNER: Color32 = Color32::from_rgb(0x10, 0x12, 0x17);
pub const BG_CONTROL: Color32 = Color32::from_rgb(0x0E, 0x10, 0x15);

pub const BORDER: Color32 = Color32::from_rgb(0x27, 0x2C, 0x38);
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

pub const OK: Color32 = Color32::from_rgb(0x34, 0xD3, 0x99);
pub const OK_SOFT: Color32 = Color32::from_rgba_premultiplied(8, 30, 22, 36);

pub const DANGER: Color32 = Color32::from_rgb(0xF8, 0x71, 0x71);
pub const DANGER_SOFT: Color32 = Color32::from_rgba_premultiplied(40, 18, 18, 41);
pub const DANGER_BORDER: Color32 = Color32::from_rgb(0x9E, 0x43, 0x43);

pub const DEFAULT_ROUTE: Color32 = Color32::from_rgb(0xCB, 0xD5, 0xE1);
pub const GOLD: Color32 = Color32::from_rgb(0xFB, 0xBF, 0x24);

pub fn apply_dark_theme(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.window_fill = BG_WINDOW;
    visuals.panel_fill = BG_WINDOW;
    visuals.faint_bg_color = BG_TOPBAR;
    visuals.extreme_bg_color = BG_CONTROL;
    visuals.widgets.noninteractive.bg_fill = BG_STRIP;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.bg_fill = BG_CONTROL;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_MUTED);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x1C, 0x20, 0x2A);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_HOVER);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
    visuals.widgets.active.bg_fill = Color32::from_rgb(0x23, 0x28, 0x36);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, HP_BORDER);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);
    visuals.selection.bg_fill = HP_SOFT;
    visuals.selection.stroke = Stroke::new(1.0, HP);
    ctx.set_visuals(visuals);
}
