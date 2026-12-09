pub struct Room {
    desc: String,
    map_pos: (usize, usize),
    name: String,
    pub objects: Vec<&'static str>,
}

impl Room {
    pub fn description(&self) -> &str {
        &self.desc
    }

    pub fn map_position(&self) -> (usize, usize) {
        self.map_pos
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

mod adventure;

pub use adventure::{Direction, Item, Location, Puzzle, Rooms};
