mod grid;
mod health;
mod theme;

use crate::ScreenState;
use macroquad::prelude::*;

/// Draws the current state once; call this on each frame.
pub fn draw_screen(state: &ScreenState) {
    clear_background(theme::BACKGROUND);
    let width = screen_width();
    let height = screen_height();
    let margin = (width.min(height) * 0.035).clamp(8.0, 24.0);
    let header_height = (height * 0.13)
        .clamp(45.0, 82.0)
        .min((height - 2.0 * margin).max(0.0));
    health::draw(
        state.health(),
        Rect::new(
            margin,
            margin,
            (width - 2.0 * margin).max(0.0),
            header_height,
        ),
    );
    let content_y = margin + header_height + margin;
    let content_height = (height - content_y - margin).max(0.0);
    let content_width = (width - 2.0 * margin).max(0.0);
    let overview_size = (content_width * 0.25).min(content_height * 0.38);
    let gap = margin.min(content_width * 0.04);
    let main_width = (content_width - overview_size - gap).max(0.0);
    grid::draw(
        &state.grid,
        Rect::new(margin, content_y, main_width, content_height),
        "DUNGEON",
    );
    grid::draw(
        &state.grid,
        Rect::new(
            margin + main_width + gap,
            content_y + content_height - overview_size,
            overview_size,
            overview_size,
        ),
        "MAP",
    );
}
