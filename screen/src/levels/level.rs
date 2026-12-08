use crate::assets::player::Player;
use crate::assets::world::{Direction, World};

pub const WIDTH: usize = 9;
pub const HEIGHT: usize = 5;

#[derive(Debug)]
pub struct Room {
    pub description: &'static str,
    pub items: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    NextLevel,
    DungeonExit,
}

pub struct Level {
    pub name: &'static str,
    world: World,
    rooms: [[Option<Room>; WIDTH]; HEIGHT],
    exit_position: (usize, usize),
    exit: Exit,
}

impl Level {
    pub(super) fn new(
        name: &'static str,
        layout: [&str; HEIGHT],
        description: &'static str,
        start: (usize, usize),
        exit_position: (usize, usize),
        exit: Exit,
        mut player: Player,
    ) -> Self {
        let rooms: [[Option<Room>; WIDTH]; HEIGHT] = layout.map(|row| {
            let cells: Vec<_> = row
                .chars()
                .map(|cell| match cell {
                    '.' => Some(Room {
                        description,
                        items: Vec::new(),
                    }),
                    '#' => None,
                    _ => panic!("invalid level cell"),
                })
                .collect();
            cells
                .try_into()
                .expect("each level row must have nine cells")
        });
        assert!(start.0 < WIDTH && start.1 < HEIGHT && rooms[start.1][start.0].is_some());
        assert!(
            exit_position.0 < WIDTH
                && exit_position.1 < HEIGHT
                && rooms[exit_position.1][exit_position.0].is_some()
        );
        player.x_position = start.0;
        player.y_position = start.1;
        Self {
            name,
            world: World::new(WIDTH, HEIGHT, player),
            rooms,
            exit_position,
            exit,
        }
    }

    pub(super) fn set_room(
        &mut self,
        position: (usize, usize),
        description: &'static str,
        items: &[&str],
    ) {
        let room = self.rooms[position.1][position.0]
            .as_mut()
            .expect("room must be walkable");
        room.description = description;
        room.items = items.iter().map(|item| (*item).to_owned()).collect();
    }

    pub fn room(&self, x: usize, y: usize) -> Option<&Room> {
        self.rooms.get(y)?.get(x)?.as_ref()
    }

    pub fn current_room(&self) -> &Room {
        let (x, y) = self.world.player.position();
        self.room(x, y).expect("player must be in a room")
    }

    pub fn player(&self) -> &Player {
        &self.world.player
    }

    pub fn guard_position(&self) -> Option<(usize, usize)> {
        self.world.guard_position()
    }

    pub fn guard_encounter(&mut self) -> Option<(&mut crate::assets::enemy::DungeonGuard, &mut Player)> {
        self.world.guard_encounter()
    }

    pub(super) fn place_guard(&mut self, position: (usize, usize), exit: Direction) {
        assert!(self.room(position.0, position.1).is_some(), "guard must be in a room");
        self.world.place_guard(position, exit);
    }

    pub fn exit_position(&self) -> (usize, usize) {
        self.exit_position
    }

    /// Carry the same player and inventory into another level.
    pub fn into_player(self) -> Player {
        self.world.player
    }

    /// Walls and the edge of the map prevent movement.
    pub fn move_player(&mut self, direction: Direction) -> bool {
        let (x, y) = self.world.player.position();
        let destination = match direction {
            Direction::Left => x.checked_sub(1).map(|x| (x, y)),
            Direction::Right => x.checked_add(1).map(|x| (x, y)),
            Direction::Up => y.checked_sub(1).map(|y| (x, y)),
            Direction::Down => y.checked_add(1).map(|y| (x, y)),
        };
        if destination.and_then(|(x, y)| self.room(x, y)).is_none() {
            return false;
        }
        self.world.move_player(direction)
    }

    /// Take one item from the current room, if present.
    pub fn take_item(&mut self, name: &str) -> bool {
        let (x, y) = self.world.player.position();
        let room = self.rooms[y][x].as_mut().expect("player must be in a room");
        if let Some(index) = room
            .items
            .iter()
            .position(|item| item.eq_ignore_ascii_case(name))
        {
            let item = room.items.remove(index);
            self.world.player.inventory_mut().add_item(item);
            true
        } else {
            false
        }
    }

    /// Indicates the destination when the player reaches this level's exit.
    pub fn exit_here(&self) -> Option<Exit> {
        (self.world.player.position() == self.exit_position).then_some(self.exit)
    }
}
