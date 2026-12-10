mod preview;

use macroquad::prelude::*;
use screen::{
    game::{Game, PreviewPlayer},
    ui,
};

fn window_config() -> Conf {
    Conf {
        window_title: "The Three Doors".into(),
        window_width: ui::DESIGN_WIDTH,
        window_height: ui::DESIGN_HEIGHT,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_config)]
async fn main() {
    let font = ui::load_font();
    let mut game = Game::new(PreviewPlayer::default());
    let mut message = String::from("Explore three rooms in any order. Type help for commands.");
    let mut input = String::new();

    loop {
        if let Some(command) = ui::poll_command(&mut input) {
            let Some(response) = preview::submit(&mut game, &command) else {
                break;
            };
            message = response;
        }
        let view = game.view();
        ui::draw(&font, &view, &message, &input, &preview::hint(&view));
        next_frame().await;
    }
}
