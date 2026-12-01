use super::theme;
use crate::{Cell, Grid};
use macroquad::prelude::*;

pub fn draw(grid: &Grid, area: Rect, title: &str) {
    if area.w <= 0.0 || area.h <= 0.0 {
        return;
    }
    draw_rectangle(area.x, area.y, area.w, area.h, theme::PANEL);
    draw_rectangle_lines(area.x, area.y, area.w, area.h, 2.0, theme::BORDER);
    let pad = (area.w.min(area.h) * 0.06).clamp(2.0, 16.0);
    let font = (area.w.min(area.h) * 0.085).clamp(8.0, 22.0);
    draw_text(title, area.x + pad, area.y + pad + font, font, theme::TEXT);
    let rule_y = area.y + pad * 1.5 + font;
    draw_line(
        area.x + pad,
        rule_y,
        area.x + area.w - pad,
        rule_y,
        1.0,
        theme::BORDER,
    );
    let top = pad * 2.0 + font;
    let cell = ((area.w - 2.0 * pad) / grid.width() as f32)
        .min((area.h - top - pad) / grid.height() as f32)
        .max(0.0);
    let left = area.x + (area.w - cell * grid.width() as f32) / 2.0;
    let top = area.y + top + ((area.h - top - pad - cell * grid.height() as f32) / 2.0).max(0.0);
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let color = match grid.get(x, y).unwrap_or_default() {
                Cell::Unknown => theme::UNKNOWN,
                Cell::Explored => theme::EXPLORED,
                Cell::Player => theme::PLAYER,
            };
            let x = left + x as f32 * cell;
            let y = top + y as f32 * cell;
            draw_rectangle(x, y, cell, cell, color);
            draw_rectangle_lines(x, y, cell, cell, 1.0, theme::BORDER);
        }
    }
}
