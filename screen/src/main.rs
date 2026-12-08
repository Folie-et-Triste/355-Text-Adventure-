use macroquad::prelude::*;
use screen::{assets::player::Player, levels::forgotten_mine};
use screen::{ScreenSprites, ScreenState, draw_screen_with_sprites, poll_command};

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
    let sprites = ScreenSprites::new();
    let level = forgotten_mine(Player::new("Adventurer"));
    loop {
        if let Some(command) = poll_command(&mut state) {
            // The game can pass this command to its parser in the future.
            println!("Command submitted: {command}");
        }
        state.set_level(&level);
        draw_screen_with_sprites(&state, &sprites);
        next_frame().await;
    }
}
