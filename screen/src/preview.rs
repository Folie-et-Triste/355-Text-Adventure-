//! Fixed commands for the standalone preview. Replace this adapter with the
//! team's parser when it can return structured actions.
use room::{Direction::*, Item, Puzzle::*};
use screen::game::{Action, Game, PlayerState, View};
use character::{Item as CombatItem, PlayerAction};

pub const HELP: &str = "Commands: look, go north/south/east/west, take <item>, water plant, shelve book, light lantern, quit. In the study: challenge goblin. In combat: attack, defend, use silver coin, flee.";

enum Input {
    Action(Action),
    Help,
    Quit,
    Unknown,
}

fn input(text: &str) -> Input {
    let command = text.split_whitespace().collect::<Vec<_>>().join(" ").to_ascii_lowercase();
    let action = match command.as_str() {
        "quit" => return Input::Quit,
        "help" => return Input::Help,
        "look" => Action::Look,
        "north" | "go north" => Action::Go(North),
        "south" | "go south" => Action::Go(South),
        "east" | "go east" => Action::Go(East),
        "west" | "go west" => Action::Go(West),
        "water plant" => Action::Solve(WaterPlant),
        "shelve book" => Action::Solve(ShelveBook),
        "light lantern" => Action::Solve(LightLantern),
        "challenge goblin" => Action::ChallengeGoblin,
        "attack" => Action::Combat(PlayerAction::Attack),
        "defend" => Action::Combat(PlayerAction::Defend),
        "use silver coin" | "use coin" => Action::Combat(PlayerAction::UseItem(CombatItem::Coin)),
        "flee" => Action::Combat(PlayerAction::Flee),
        _ => {
            let Some(name) = command.strip_prefix("take ") else { return Input::Unknown; };
            let items = [Item::Flask, Item::Book, Item::Matches, Item::Coin, Item::Bookmark, Item::Map];
            let Some(item) = items.into_iter().find(|item| item.name() == name) else {
                return Input::Unknown;
            };
            Action::Take(item)
        }
    };
    Input::Action(action)
}

/// Handle the command submitted by the UI; quitting returns no next message.
pub fn submit(game: &mut Game<impl PlayerState>, command: &str) -> Option<String> {
    Some(match input(command) {
        Input::Quit => return None,
        Input::Action(action) => game.act(action),
        Input::Help => HELP.into(),
        Input::Unknown => "Command not recognized. Type help for examples.".into(),
    })
}

/// Preview command wording lives here so the renderer stays parser-independent.
pub fn hint(view: &View<'_>) -> String {
    if view.health == 0 {
        return "Type quit to leave.".into();
    }
    if view.encounter.is_some() {
        return if view.inventory.contains(&Item::Coin) {
            "Try: attack  |  defend  |  use silver coin  |  flee".into()
        } else {
            "Try: attack  |  defend  |  flee".into()
        };
    }
    if let Some(item) = view.objects.first() {
        return format!("Try: take {}", item.name());
    }
    match view.pending_puzzle {
        Some(WaterPlant) => "Try: water plant".into(),
        Some(ShelveBook) => "Try: shelve book".into(),
        Some(LightLantern) => "Try: light lantern".into(),
        None if view.goblin_present => "Try: challenge goblin  |  go east".into(),
        None => {
            let direction = view.location.exits().split(',').next().unwrap_or("north");
            format!("Try: go {direction}  |  help")
        }
    }
}
