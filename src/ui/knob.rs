use crate::ui::theme;
use egui::{Align2, Color32, CornerRadius, Pos2, Response, Sense, Stroke, Ui, Vec2};
use std::f32::consts::PI;

fn deg_to_rad(deg: f32) -> f32 {
    (deg - 90.0) * PI / 180.0
}

fn draw_arc_rounded(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start_deg: f32,
    end_deg: f32,
    width: f32,
    color: Color32,
) {
    let span = end_deg - start_deg;
    if span.abs() < 0.5 {
        return;
    }
    let steps = ((span.abs() / 4.0).ceil() as usize).max(6);
    let points: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let rad = deg_to_rad(start_deg + span * t);
            Pos2::new(center.x + radius * rad.cos(), center.y + radius * rad.sin())
        })
        .collect();
    painter.circle_filled(points[0], width * 0.5, color);
    painter.circle_filled(*points.last().unwrap(), width * 0.5, color);
    painter.add(egui::Shape::line(points, Stroke::new(width, color)));
}

/// Dibuja un knob rotatorio vectorial con extremos redondeados.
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

    if response.double_clicked() {
        new_vol = Some(100);
    }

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
        let arc_r = 31.5 * scale;
        let inner_r = 22.8 * scale;
        let dot_r = 18.2 * scale;
        let arc_w = 5.4 * scale;

        let start = -135.0;
        let end = 135.0;
        let cur = start + (shown_vol as f32 / 100.0) * (end - start);
        let active_col = if muted {
            Color32::from_rgb(0x4B, 0x55, 0x63)
        } else {
            accent
        };

        // Arco de fondo redondeado
        draw_arc_rounded(painter, center, arc_r, start, end, arc_w, theme::TRACK_BG);
        // Arco de valor redondeado
        if shown_vol > 0 {
            draw_arc_rounded(painter, center, arc_r, start, cur, arc_w, active_col);
        }

        // Centro oscuro + borde fino
        let border_col = if response.hovered() || response.dragged() {
            theme::BORDER_HOVER
        } else {
            Color32::from_rgb(0x2C, 0x33, 0x42)
        };
        painter.circle(
            center,
            inner_r,
            theme::BG_KNOB_INNER,
            Stroke::new(1.5_f32, border_col),
        );

        // Punto indicador de posición
        let rad = deg_to_rad(cur);
        let dot_pos = Pos2::new(center.x + dot_r * rad.cos(), center.y + dot_r * rad.sin());
        painter.circle_filled(dot_pos, 2.5 * scale, active_col);

        // Porcentaje en el centro con Segoe UI Bold
        let text_col = if muted { theme::TEXT_DIM } else { theme::TEXT_PRIMARY };
        painter.text(
            center,
            Align2::CENTER_CENTER,
            format!("{shown_vol}%"),
            theme::bold(13.0 * scale),
            text_col,
        );
    }

    (response.on_hover_cursor(egui::CursorIcon::ResizeVertical), new_vol)
}

/// Dibuja la fila compacta `− 5% +` debajo de cada knob, con estilo oscuro idéntico al HTML.
pub fn step_buttons(ui: &mut Ui, volume: u8, step: u8) -> Option<u8> {
    let mut result = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let total_w = 24.0 + 6.0 + 22.0 + 6.0 + 24.0;
        let pad = ((ui.available_width() - total_w) * 0.5).max(0.0);
        ui.add_space(pad);

        let btn_size = Vec2::new(24.0, 20.0);
        let minus = egui::Button::new(
            egui::RichText::new("−")
                .font(theme::bold(12.5))
                .color(theme::TEXT_MUTED),
        )
        .fill(theme::BG_KNOB_INNER)
        .stroke(Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(CornerRadius::same(5));

        if ui
            .add_sized(btn_size, minus)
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

        let plus = egui::Button::new(
            egui::RichText::new("+")
                .font(theme::bold(12.5))
                .color(theme::TEXT_MUTED),
        )
        .fill(theme::BG_KNOB_INNER)
        .stroke(Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(CornerRadius::same(5));

        if ui
            .add_sized(btn_size, plus)
            .on_hover_text(format!("+{step}%"))
            .clicked()
        {
            result = Some(volume.saturating_add(step).min(100));
        }
    });
    result
}
