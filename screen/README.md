# Screen

Run the layout from the workspace root with `cargo run -p screen`. It uses
Macroquad, the dependency currently configured for this package.

`src/state.rs` defines the public presentation data. `src/ui/health.rs` and
`src/ui/grid.rs` draw the components, `src/ui/theme.rs` holds the colors, and
`src/ui/mod.rs` arranges them. A status panel shows the current level and score beside the dungeon,
or below it in a narrow window. The inventory panel sits below the status panel.
The default is a 9 by 5 grid with
100 health and an empty inventory.

The command box is always ready for typing. Press Backspace to delete the last
character and Enter to submit. Blank commands are ignored. The preview prints
submitted commands to the terminal until the parser is connected.

Two 9×5 levels are defined in `src/levels`: the Forgotten Mine leads
to the Flooded Archive, whose exit leads out of the dungeon. Each starts the
player at its entrance and has walkable rooms, walls, descriptions, and items.
These levels contain no enemies.

The dungeon grid uses wall and floor sprites from `src/sprites/walls.png` and
`src/sprites/tiles.png`. A violet circle
marks the player, a gold dot marks a room with items, and a teal doorway marks
the exit. The player marker temporarily covers the item or exit beneath it.
The preview loads `ScreenSprites` once and passes it to
`draw_screen_with_sprites`; `draw_screen` remains available for a color-only view.

The level API is ready for the future parser: `move_player` checks walls,
`current_room` provides its description and items, `take_item` moves an item to
the player's inventory, and `exit_here` reports when an exit is reached. To
move between levels while keeping the player, pass `level.into_player()` to
the next level's constructor. Transitions and commands are not wired to the
preview yet.

Other Rust packages can depend on `screen` with a path dependency and update a
`ScreenState` before calling `draw_screen` in their Macroquad frame loop:

```rust
use screen::{Cell, Grid, ScreenState};

let mut display = ScreenState::default();
display.set_health(75); // Clamped to 0 through 100.
display.grid = Grid::new(5, 5); // Dimensions can be changed later.
display.grid.set(2, 2, Cell::Player); // Coordinates start at (0, 0).
display.inventory = vec!["Torch".into(), "Key".into()];
// Inside the Macroquad frame loop:
if let Some(command) = screen::poll_command(&mut display) {
    // Pass `command` to the game parser here.
}
screen::draw_screen(&display);
```

`Grid::set` returns `false` for out-of-bounds coordinates. The game is responsible
for mapping its own state to these presentation values, including clearing the
old player cell when moving. `poll_command` should be called once per frame; it
returns each submitted command once, with surrounding whitespace removed. The
game owns parsing, game rules, saving, and loading. The inventory panel displays
as many item names as fit; scrolling is not implemented yet.
