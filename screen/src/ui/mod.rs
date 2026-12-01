mod grid;
mod health;
mod input;
mod inventory;
mod layout;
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
    let layout = layout::Layout::new(screen_width(), screen_height());
    health::draw(state.health(), layout.health);
    grid::draw(&state.grid, layout.dungeon, "DUNGEON");
    grid::draw(&state.grid, layout.map, "MAP");
    inventory::draw(&state.inventory, layout.inventory);
    input::draw(state.command_input(), layout.input);
}
