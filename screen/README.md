# Screen

Run the layout from the workspace root with `cargo run -p screen`. It uses
Macroquad, the dependency currently configured for this package.

`src/state.rs` defines the public presentation data. `src/ui/health.rs` and
`src/ui/grid.rs` draw the components, `src/ui/theme.rs` holds the colors, and
`src/ui/mod.rs` arranges them. The small map and the large grid show the same
data. The map has its own panel beside the dungeon, or below it in a narrow window.
The inventory panel sits below the map. The default is a 5 by 5 grid with
100 health and an empty inventory.

The command box is always ready for typing. Press Backspace to delete the last
character and Enter to submit. Blank commands are ignored. The preview prints
submitted commands to the terminal until the parser is connected.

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
