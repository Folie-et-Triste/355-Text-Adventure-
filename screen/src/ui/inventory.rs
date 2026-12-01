use super::theme;
use macroquad::prelude::*;

pub fn draw(items: &[String], area: Rect) {
    if area.w <= 0.0 || area.h <= 0.0 {
        return;
    }
    draw_rectangle(area.x, area.y, area.w, area.h, theme::PANEL);
    draw_rectangle_lines(area.x, area.y, area.w, area.h, 2.0, theme::BORDER);
    let pad = (area.w.min(area.h) * 0.06).clamp(2.0, 16.0);
    let font = (area.w.min(area.h) * 0.085).clamp(8.0, 22.0);
    let title_y = area.y + pad + font;
    draw_text("INVENTORY", area.x + pad, title_y, font, theme::TEXT);
    let rule_y = area.y + pad * 1.5 + font;
    draw_line(
        area.x + pad,
        rule_y,
        area.x + area.w - pad,
        rule_y,
        1.0,
        theme::BORDER,
    );
    let line_height = font * 1.4;
    let first_y = rule_y + pad + font;
    let available_width = (area.w - 2.0 * pad).max(0.0);
    if items.is_empty() {
        if first_y <= area.y + area.h - pad
            && measure_text("Empty", None, font as u16, 1.0).width <= available_width
        {
            draw_text("Empty", area.x + pad, first_y, font, theme::MUTED);
        }
        return;
    }
    for (index, item) in items.iter().enumerate() {
        let y = first_y + index as f32 * line_height;
        if y > area.y + area.h - pad {
            break;
        }
        let mut text = item.as_str();
        while !text.is_empty() && measure_text(text, None, font as u16, 1.0).width > available_width
        {
            text = &text[..text.char_indices().last().unwrap().0];
        }
        draw_text(text, area.x + pad, y, font, theme::TEXT);
    }
}
