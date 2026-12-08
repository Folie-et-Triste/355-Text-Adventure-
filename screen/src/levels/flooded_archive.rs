use super::{Exit, Level};
use crate::assets::player::Player;

/// The second level: flooded halls wind toward the dungeon's surface exit.
pub fn flooded_archive(player: Player) -> Level {
    let mut level = Level::new(
        "Flooded Archive",
        [".........", ".###.###.", "...#...#.", "##.#.#.#.", "......#.."],
        "Water laps at shelves of ruined books in the archive.",
        (0, 4),
        (8, 0),
        Exit::DungeonExit,
        player,
    );
    level.set_room(
        (0, 4),
        "Steps from the mine end at a waterlogged reading room.",
        &[],
    );
    level.set_room(
        (6, 2),
        "A sealed glass bottle floats beside a fallen shelf.",
        &["Glass Bottle"],
    );
    level.set_room(
        (2, 4),
        "A brass compass gleams in the shallow water.",
        &["Compass"],
    );
    level.set_room(
        (6, 0),
        "A dry satchel hangs above the waterline.",
        &["Satchel"],
    );
    level.set_room(
        (8, 0),
        "Daylight shines through an open doorway out of the dungeon.",
        &[],
    );
    level
}
