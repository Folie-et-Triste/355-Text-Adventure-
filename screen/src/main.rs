use macroquad::prelude::*;
use screen::{ScreenState, draw_screen, poll_command};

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
    let mut state = ScreenState::default();
    loop {
        if let Some(command) = poll_command(&mut state) {
            // The game can pass this command to its parser in the future.
            println!("Command submitted: {command}");
        }
        draw_screen(&state);
        next_frame().await;
    }
}
