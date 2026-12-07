//! Screen presentation state and rendering, independent of game rules.
pub mod assets;
pub mod levels;
mod state;
mod ui;

pub use state::{Cell, Grid, ScreenState};
pub use ui::{ScreenSprites, draw_screen, draw_screen_with_sprites, poll_command};
