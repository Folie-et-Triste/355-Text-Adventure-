use super::{Exit, Level};
use crate::assets::player::Player;
use crate::assets::world::Direction;

/// The first level: narrow mine tunnels lead down to the flooded archive.
pub fn forgotten_mine(player: Player) -> Level {
    let mut level = Level::new(
        "Forgotten Mine",
        ["...######", "##.######", ".........", ".###.###.", "........."],
        "Dusty stone and abandoned tracks mark the mine tunnel.",
        (0, 0),
        (8, 4),
        Exit::NextLevel,
        player,
    );
    level.set_room(
        (0, 0),
        "A collapsed lift blocks the way back. Mine tracks lead east.",
        &[],
    );
    level.set_room(
        (2, 0),
        "A miner's lamp rests beside a rusted pickaxe.",
        &["Lantern", "Pickaxe"],
    );
    level.set_room(
        (0, 4),
        "An abandoned supply alcove holds a coil of rope.",
        &["Rope"],
    );
    level.set_room(
        (8, 4),
        "A stone stairway descends into a flooded archive.",
        &[],
    );
    level.place_guard((7, 2), Direction::Right);
    level
}
