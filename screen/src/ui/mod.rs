//! Macroquad presentation: text, simple panels, and a map made of labels.
mod canvas;
mod input;

pub use input::poll_command;

use macroquad::prelude::*;
use room::{Item, Location};

use crate::game::View;
use canvas::Canvas;

pub const DESIGN_WIDTH: i32 = 880;
pub const DESIGN_HEIGHT: i32 = 680;

const BACKGROUND: Color = Color::new(0.05, 0.07, 0.10, 1.0);
const PANEL: Color = Color::new(0.09, 0.12, 0.17, 1.0);
const LINE: Color = Color::new(0.25, 0.31, 0.40, 1.0);
const TEXT: Color = Color::new(0.92, 0.94, 0.97, 1.0);
const MUTED: Color = Color::new(0.66, 0.72, 0.80, 1.0);
const TEAL: Color = Color::new(0.48, 0.87, 0.82, 1.0);
const GOLD: Color = Color::new(0.99, 0.79, 0.45, 1.0);
const GREEN: Color = Color::new(0.58, 0.89, 0.65, 1.0);
const VIOLET: Color = Color::new(0.80, 0.70, 1.0, 1.0);

pub fn load_font() -> Font {
    load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/DejaVuSans.ttf"))
        .expect("the bundled UI font should load")
}

pub fn draw(font: &Font, view: &View<'_>, message: &str, input: &str, hint: &str) {
    set_default_camera();
    clear_background(BACKGROUND);
    let Some(canvas) = Canvas::fit(font) else {
        return;
    };

    canvas.text("The Three Doors", 24.0, 46.0, 36.0, TEXT);
    canvas.text(&format!("Health: {}", view.health), 508.0, 43.0, 21.0, GREEN);
    canvas.text(&format!("Score: {}", view.score), 636.0, 43.0, 21.0, GOLD);
    canvas.text(&format!("Solved: {}/3", view.completed), 746.0, 43.0, 21.0, TEAL);

    panel(&canvas, 24.0, 68.0, 832.0, 200.0);
    canvas.text("Map", 44.0, 97.0, 24.0, TEAL);
    canvas.text(&format!("{}/3 visited", view.visited.len()), 732.0, 97.0, 19.0, MUTED);
    canvas.rule(440.0, 136.0, 1.0, 45.0, LINE);
    canvas.rule(190.0, 181.0, 500.0, 1.0, LINE);
    map_node(&canvas, view, Location::Garden, 440.0, 136.0);
    map_node(&canvas, view, Location::Study, 190.0, 181.0);
    map_node(&canvas, view, Location::Corridor, 440.0, 181.0);
    map_node(&canvas, view, Location::LanternRoom, 690.0, 181.0);
    canvas.text("* You are here     ? Unvisited", 44.0, 245.0, 19.0, MUTED);

    panel(&canvas, 24.0, 282.0, 568.0, 180.0);
    canvas.text(view.location.name(), 44.0, 314.0, 26.0, TEXT);
    if let Some(encounter) = view.encounter {
        canvas.text(
            &format!("{} health: {}", encounter.enemy_kind().name(), encounter.enemy_health()),
            44.0, 351.0, 22.0, GOLD,
        );
        paragraph(&canvas, encounter.next_intent().description(), 44.0, 390.0, 528.0, TEXT);
    } else {
        if view.goblin_present {
            canvas.text("Goblin present", 410.0, 314.0, 18.0, GOLD);
        }
        paragraph(&canvas, view.description, 44.0, 345.0, 528.0, TEXT);
        canvas.text(&format!("Exits: {}", view.location.exits()), 44.0, 413.0, 20.0, TEAL);
        canvas.text(&format!("In reach: {}", items(view.objects, "nothing")), 44.0, 441.0, 20.0, GOLD);
    }

    panel(&canvas, 606.0, 282.0, 250.0, 180.0);
    canvas.text("Inventory", 626.0, 314.0, 24.0, TEAL);
    if view.inventory.is_empty() {
        canvas.text("Empty", 626.0, 343.0, 20.0, MUTED);
    }
    for (index, item) in view.inventory.iter().enumerate() {
        canvas.text(item.name(), 626.0, 343.0 + index as f32 * 24.0, 20.0, GOLD);
    }

    panel(&canvas, 24.0, 476.0, 832.0, 180.0);
    paragraph(&canvas, message, 44.0, 504.0, 792.0, TEXT);
    canvas.panel(Rect::new(44.0, 564.0, 792.0, 44.0), BACKGROUND, LINE);
    canvas.text(">", 58.0, 594.0, 23.0, VIOLET);
    let visible = input::visible_tail(input, |text| canvas.text_width(text, 23.0) <= 740.0);
    let prompt = if input.is_empty() { "Type a command and press Enter" } else { visible };
    canvas.text(prompt, 82.0, 594.0, 23.0, if input.is_empty() { MUTED } else { TEXT });
    canvas.text(hint, 44.0, 637.0, 17.0, TEAL);
}

fn panel(canvas: &Canvas<'_>, x: f32, y: f32, width: f32, height: f32) {
    canvas.panel(Rect::new(x, y, width, height), PANEL, LINE);
}

fn map_node(canvas: &Canvas<'_>, view: &View<'_>, location: Location, x: f32, y: f32) {
    let current = view.location == location;
    let known = location == Location::Corridor || view.visited.contains(&location);
    let color = if current { VIOLET } else if known { TEAL } else { MUTED };
    let name = if known { location.name() } else { "?" };
    let label = if current { format!("* {name}") } else { name.to_owned() };
    canvas.panel(Rect::new(x - 94.0, y - 17.0, 188.0, 34.0), PANEL, color);
    let width = canvas.text_width(&label, 20.0);
    canvas.text(&label, x - width / 2.0, y + 6.0, 20.0, color);
}

fn items(items: &[Item], empty: &str) -> String {
    if items.is_empty() {
        return empty.to_owned();
    }
    items.iter().map(|item| item.name()).collect::<Vec<_>>().join(", ")
}

fn paragraph(canvas: &Canvas<'_>, text: &str, x: f32, mut y: f32, width: f32, color: Color) {
    let mut line = String::new();
    for word in text.split_whitespace() {
        let candidate = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
        if !line.is_empty() && canvas.text_width(&candidate, 20.0) > width {
            canvas.text(&line, x, y, 20.0, color);
            y += 23.0;
            line = word.to_owned();
        } else {
            line = candidate;
        }
    }
    canvas.text(&line, x, y, 20.0, color);
}
