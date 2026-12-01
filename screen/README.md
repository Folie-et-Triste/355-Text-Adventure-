# Screen

Run the layout from the workspace root with `cargo run -p screen`. It uses
Macroquad, the dependency currently configured for this package.

`src/state.rs` defines the public presentation data. `src/ui/health.rs` and
`src/ui/grid.rs` draw the components, `src/ui/theme.rs` holds the colors, and
`src/ui/mod.rs` arranges them. The small map and the large grid show the same
data. The default is a 5 by 5 grid with 100 health.

Other Rust packages can depend on `screen` with a path dependency and update a
`ScreenState` before calling `draw_screen` in their Macroquad frame loop:

```rust
use screen::{Cell, Grid, ScreenState};

let mut display = ScreenState::default();
display.set_health(75); // Clamped to 0 through 100.
display.grid = Grid::new(5, 5); // Dimensions can be changed later.
display.grid.set(2, 2, Cell::Player); // Coordinates start at (0, 0).
// Call screen::draw_screen(&display) each frame inside a Macroquad window.
```

`Grid::set` returns `false` for out-of-bounds coordinates. The game is responsible
for mapping its own state to these presentation values, including clearing the
old player cell when moving. This is a layout preview; it does not yet handle
commands, game rules, saving, or loading.
