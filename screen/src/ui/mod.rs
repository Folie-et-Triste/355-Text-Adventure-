mod grid;
mod health;
mod input;
mod theme;

use crate::ScreenState;
use macroquad::prelude::*;

/// Process keyboard input once per frame. Returns a submitted, nonempty command.
/// Call inside a Macroquad window, before drawing the screen.
pub fn poll_command(state: &mut ScreenState) -> Option<String> {
    input::poll(state.command_input_mut())
}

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
    let input_height = (content_height * 0.16).clamp(0.0, 70.0);
    let grid_height = (content_height - input_height - gap).max(0.0);
    grid::draw(
        &state.grid,
        Rect::new(margin, content_y, main_width, grid_height),
        "DUNGEON",
    );
    input::draw(
        state.command_input(),
        Rect::new(
            margin,
            content_y + content_height - input_height,
            main_width,
            input_height,
        ),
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
