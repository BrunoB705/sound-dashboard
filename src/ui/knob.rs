use crate::ui::theme;
use egui::{Align2, Color32, FontId, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};
use std::f32::consts::PI;

fn deg_to_rad(deg: f32) -> f32 {
    (deg - 90.0) * PI / 180.0
}

fn draw_arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start_deg: f32,
    end_deg: f32,
    stroke: Stroke,
) {
    let span = end_deg - start_deg;
    if span.abs() < 0.5 {
        return;
    }
    let steps = ((span.abs() / 6.0).ceil() as usize).max(4);
    let points: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let rad = deg_to_rad(start_deg + span * t);
            Pos2::new(center.x + radius * rad.cos(), center.y + radius * rad.sin())
        })
        .collect();
    painter.add(egui::Shape::line(points, stroke));
}

/// Dibuja un knob rotatorio (arrastre vertical, rueda del mouse 5%/1% con Shift, doble clic = 100%).
/// Devuelve `Some(nuevo_volumen)` si el usuario lo modificó.
pub fn rotary_knob(
    ui: &mut Ui,
    id: egui::Id,
    volume: u8,
    accent: Color32,
    muted: bool,
    size: f32,
    step: u8,
) -> (Response, Option<u8>) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click_and_drag());
    let mut new_vol = None;

    // Doble clic: resetear a 100%
    if response.double_clicked() {
        new_vol = Some(100);
    }

    // Arrastre vertical con sensibilidad suave
    if response.dragged() {
        let drag_id = id.with("drag_accum");
        let prev: f32 = ui.data(|d| d.get_temp(drag_id)).unwrap_or(volume as f32);
        let delta = -response.drag_delta().y * 0.65;
        let next = (prev + delta).clamp(0.0, 100.0);
        ui.data_mut(|d| d.insert_temp(drag_id, next));
        let rounded = next.round() as u8;
        if rounded != volume {
            new_vol = Some(rounded);
        }
    } else if response.drag_stopped() {
        ui.data_mut(|d| d.remove::<f32>(id.with("drag_accum")));
    }

    // Rueda del mouse sobre el knob
    if response.hovered() {
        let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll_y.abs() > 0.5 {
            let shift = ui.input(|i| i.modifiers.shift);
            let s = if shift { 1i32 } else { step.max(1) as i32 };
            let dir = if scroll_y > 0.0 { 1 } else { -1 };
            let v = (volume as i32 + dir * s).clamp(0, 100) as u8;
            if v != volume {
                new_vol = Some(v);
            }
        }
    }

    let shown_vol = new_vol.unwrap_or(volume);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let center = rect.center();
        let scale = size / 78.0;
        let arc_r = 31.0 * scale;
        let inner_r = 22.5 * scale;
        let dot_r = 18.0 * scale;
        let arc_w = 5.2 * scale;

        let start = -135.0;
        let end = 135.0;
        let cur = start + (shown_vol as f32 / 100.0) * (end - start);
        let active_col = if muted {
            Color32::from_rgb(0x4B, 0x55, 0x63)
        } else {
            accent
        };

        // Arco de fondo
        draw_arc(painter, center, arc_r, start, end, Stroke::new(arc_w, theme::TRACK_BG));
        // Arco de valor
        if shown_vol > 0 {
            draw_arc(painter, center, arc_r, start, cur, Stroke::new(arc_w, active_col));
        }

        // Centro oscuro + borde
        let border_col = if response.hovered() || response.dragged() {
            theme::BORDER_HOVER
        } else {
            Color32::from_rgb(0x2C, 0x33, 0x42)
        };
        painter.circle(
            center,
            inner_r,
            theme::BG_KNOB_INNER,
            Stroke::new(1.5, border_col),
        );

        // Punto indicador de ángulo
        let rad = deg_to_rad(cur);
        let dot_pos = Pos2::new(center.x + dot_r * rad.cos(), center.y + dot_r * rad.sin());
        painter.circle_filled(dot_pos, 2.5 * scale, active_col);

        // Porcentaje en el centro
        let text_col = if muted { theme::TEXT_DIM } else { theme::TEXT_PRIMARY };
        painter.text(
            center,
            Align2::CENTER_CENTER,
            format!("{shown_vol}%"),
            FontId::proportional(13.0 * scale),
            text_col,
        );
    }

    let _ = Rect::NOTHING;
    (response, new_vol)
}

/// Dibuja la fila compacta `− 5% +` debajo de cada knob.
pub fn step_buttons(ui: &mut Ui, volume: u8, step: u8) -> Option<u8> {
    let mut result = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let btn_size = Vec2::new(22.0, 19.0);
        if ui
            .add_sized(btn_size, egui::Button::new("−").small())
            .on_hover_text(format!("-{step}%"))
            .clicked()
        {
            result = Some(volume.saturating_sub(step));
        }
        ui.label(
            egui::RichText::new(format!("{step}%"))
                .size(9.5)
                .color(theme::TEXT_DIM),
        );
        if ui
            .add_sized(btn_size, egui::Button::new("+").small())
            .on_hover_text(format!("+{step}%"))
            .clicked()
        {
            result = Some(volume.saturating_add(step).min(100));
        }
    });
    result
}
