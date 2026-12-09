#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Location {
    Corridor,
    Garden,
    Study,
    LanternRoom,
}

impl Location {
    pub const ROOMS: [Self; 3] = [Self::Garden, Self::Study, Self::LanternRoom];

    pub fn name(self) -> &'static str {
        match self {
            Self::Corridor => "Corridor",
            Self::Garden => "Gardener's Room",
            Self::Study => "Lost Study",
            Self::LanternRoom => "Lantern Room",
        }
    }

    pub fn destination(self, direction: Direction) -> Option<Self> {
        use Direction::*;
        use Location::*;
        match (self, direction) {
            (Corridor, North) => Some(Garden),
            (Corridor, West) => Some(Study),
            (Corridor, East) => Some(LanternRoom),
            (Garden, South) | (Study, East) | (LanternRoom, West) => Some(Corridor),
            _ => None,
        }
    }

    pub fn exits(self) -> &'static str {
        match self {
            Self::Corridor => "north, west, east",
            Self::Garden => "south",
            Self::Study => "east",
            Self::LanternRoom => "west",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Flask,
    Book,
    Matches,
    Coin,
    Bookmark,
    Map,
}

impl Item {
    pub fn name(self) -> &'static str {
        match self {
            Self::Flask => "water flask",
            Self::Book => "book",
            Self::Matches => "matches",
            Self::Coin => "silver coin",
            Self::Bookmark => "bookmark",
            Self::Map => "hand-drawn map",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Puzzle {
    WaterPlant,
    ShelveBook,
    LightLantern,
}

impl Puzzle {
    pub const ALL: [Self; 3] = [Self::WaterPlant, Self::ShelveBook, Self::LightLantern];

    pub fn location(self) -> Location {
        match self {
            Self::WaterPlant => Location::Garden,
            Self::ShelveBook => Location::Study,
            Self::LightLantern => Location::LanternRoom,
        }
    }

    pub fn required_item(self) -> Item {
        match self {
            Self::WaterPlant => Item::Flask,
            Self::ShelveBook => Item::Book,
            Self::LightLantern => Item::Matches,
        }
    }

    fn outcome(self) -> (Item, &'static str) {
        match self {
            Self::WaterPlant => (Item::Coin, "The soil settles. A silver coin glints beneath the leaves."),
            Self::ShelveBook => (Item::Bookmark, "As the book slides home, a pressed-leaf bookmark falls free."),
            Self::LightLantern => (Item::Map, "The flame catches, revealing a hand-drawn map pinned to the wall."),
        }
    }
}

struct Chamber {
    objects: Vec<Item>,
    solved: bool,
}

/// Mutable room contents. Player position and possessions are owned by the caller.
pub struct Rooms {
    garden: Chamber,
    study: Chamber,
    lantern: Chamber,
}

impl Default for Rooms {
    fn default() -> Self {
        fn chamber(item: Item) -> Chamber {
            Chamber { objects: vec![item], solved: false }
        }
        Self {
            garden: chamber(Item::Flask),
            study: chamber(Item::Book),
            lantern: chamber(Item::Matches),
        }
    }
}

impl Rooms {
    pub fn pending_puzzle(&self, location: Location) -> Option<Puzzle> {
        let room = self.chamber(location)?;
        if room.solved {
            return None;
        }
        Puzzle::ALL.into_iter().find(|puzzle| puzzle.location() == location)
    }

    fn chamber(&self, location: Location) -> Option<&Chamber> {
        match location {
            Location::Corridor => None,
            Location::Garden => Some(&self.garden),
            Location::Study => Some(&self.study),
            Location::LanternRoom => Some(&self.lantern),
        }
    }

    fn chamber_mut(&mut self, location: Location) -> Option<&mut Chamber> {
        match location {
            Location::Corridor => None,
            Location::Garden => Some(&mut self.garden),
            Location::Study => Some(&mut self.study),
            Location::LanternRoom => Some(&mut self.lantern),
        }
    }

    pub fn objects(&self, location: Location) -> &[Item] {
        self.chamber(location).map_or(&[], |room| room.objects.as_slice())
    }

    pub fn description(&self, location: Location) -> &'static str {
        let solved = self.chamber(location).is_some_and(|room| room.solved);
        match (location, solved) {
            (Location::Corridor, _) => "You stand outside three doors. Cool air drifts from the north; the east and west doors are ajar.",
            (Location::Garden, false) => "A wilted plant droops in its pot. The gardener left a note: Water me when the soil feels dry.",
            (Location::Garden, true) => "The plant's leaves have lifted. Fresh water darkens the soil.",
            (Location::Study, false) => "An unfinished letter lies on a dusty desk: Please put my book back on the shelf.",
            (Location::Study, true) => "The book sits on its shelf. Someone underlined the word Thanks at the bottom of the letter.",
            (Location::LanternRoom, false) => "An unlit lantern hangs on the wall. It is too dark to see what lies behind it.",
            (Location::LanternRoom, true) => "The lantern throws a warm circle of light across the wall.",
        }
    }

    pub fn take(&mut self, location: Location, item: Item) -> bool {
        let Some(room) = self.chamber_mut(location) else {
            return false;
        };
        let Some(index) = room.objects.iter().position(|object| *object == item) else {
            return false;
        };
        room.objects.remove(index);
        true
    }

    pub fn solve(
        &mut self,
        location: Location,
        puzzle: Puzzle,
        has_item: bool,
    ) -> Result<&'static str, &'static str> {
        if location != puzzle.location() {
            return Err("There is nothing like that to do here.");
        }
        let room = self.chamber_mut(location).expect("puzzles belong to rooms");
        if room.solved {
            return Err("You already solved this room.");
        }
        if !has_item {
            return Err("You need the right item first. Look around the room.");
        }
        room.solved = true;
        let (reward, narration) = puzzle.outcome();
        room.objects.push(reward);
        Ok(narration)
    }

    pub fn completed(&self) -> usize {
        Location::ROOMS.iter().filter(|&&location| {
            self.chamber(location).is_some_and(|room| room.solved)
        }).count()
    }
}
