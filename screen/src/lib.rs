//! Screen presentation state and rendering, independent of game rules.
mod state;
mod ui;

pub use state::{Cell, Grid, ScreenState};
pub use ui::{draw_screen, poll_command};
