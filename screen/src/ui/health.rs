use super::theme;
use macroquad::prelude::*;

pub fn draw(health: u8, area: Rect) {
    draw_rectangle(area.x, area.y, area.w, area.h, theme::PANEL);
    draw_rectangle_lines(area.x, area.y, area.w, area.h, 2.0, theme::BORDER);
    let pad = (area.h * 0.15).min(12.0);
    let font = (area.h * 0.3).clamp(10.0, 22.0);
    draw_text(
        &format!("HEALTH  {health}/100"),
        area.x + pad,
        area.y + pad + font,
        font,
        theme::TEXT,
    );
    let bar_y = area.y + area.h * 0.64;
    let bar_w = (area.w - 2.0 * pad).max(0.0);
    let bar_h = area.h * 0.2;
    draw_rectangle(area.x + pad, bar_y, bar_w, bar_h, theme::UNKNOWN);
    draw_rectangle(
        area.x + pad,
        bar_y,
        bar_w * f32::from(health) / 100.0,
        bar_h,
        theme::HEALTH,
    );
}
