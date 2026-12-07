use super::theme;
use macroquad::prelude::*;

/// Draw the current level and score in the sidebar.
pub fn draw(level_name: &str, score: i32, area: Rect) {
    if area.w <= 0.0 || area.h <= 0.0 {
        return;
    }
    draw_rectangle(area.x, area.y, area.w, area.h, theme::PANEL);
    draw_rectangle_lines(area.x, area.y, area.w, area.h, 2.0, theme::BORDER);
    let pad = (area.w.min(area.h) * 0.06).clamp(2.0, 16.0);
    let font = (area.w.min(area.h) * 0.085).clamp(8.0, 22.0);
    let available = (area.w - 2.0 * pad).max(0.0);
    let line_height = font * 1.4;
    let lines = [
        "LEVEL".to_owned(),
        level_name.to_owned(),
        "SCORE".to_owned(),
        score.to_string(),
    ];
    for (index, line) in lines.iter().enumerate() {
        let y = area.y + pad + font + index as f32 * line_height;
        if y > area.y + area.h - pad {
            break;
        }
        let mut visible = line.as_str();
        while !visible.is_empty() && measure_text(visible, None, font as u16, 1.0).width > available
        {
            visible = &visible[..visible.char_indices().last().unwrap().0];
        }
        let color = if index % 2 == 0 {
            theme::MUTED
        } else {
            theme::TEXT
        };
        draw_text(visible, area.x + pad, y, font, color);
    }
}
