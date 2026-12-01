use macroquad::prelude::*;
use screen::{ScreenState, draw_screen};

fn window_config() -> Conf {
    Conf {
        window_title: "Dungeon Adventure".into(),
        window_width: 960,
        window_height: 720,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_config)]
async fn main() {
    let state = ScreenState::default();
    loop {
        draw_screen(&state);
        next_frame().await;
    }
}
