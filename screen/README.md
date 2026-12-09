# The Three Doors

Run `cargo run -p screen` from the workspace root. The game opens a
Macroquad window with a text map, room description, inventory, health, and
score. Type directly into the command box, use Backspace to edit, and press
Enter to submit. The map uses labels and symbols as well as color.
Resize the window to scale the entire interface while keeping its proportions.

You start in the corridor with no rooms visited. Enter the three rooms in any
order. Each has its own clue, supplies, and reward. Solving a room earns 10
points once. Type `help` for commands or `quit` to leave. For example, try
`go north`, `take water flask`, and `water plant`.

- `room/src/adventure.rs` owns locations, exits, room descriptions, objects,
  and puzzle state. It does not take command text or own the player.
- `screen/src/game.rs` coordinates typed actions, tracks location and visits,
  and provides the read-only view rendered by `screen/src/ui/mod.rs`.
- `screen/src/preview.rs` is a fixed command adapter for the standalone demo.
  Replace that adapter with a call to the parser team's public API and
  translate its output into `Action`. The UI and rooms do not need to change.
- The demo supplies a `PreviewPlayer` with health, score, and inventory.
  Integrate the character team's data through `PlayerState`, so their player
  remains the source of truth. Combat actions should be dispatched through the
  coordinator to `character` once the team exposes that interface.

The demo has no combat and does not require the parser or character crates.
