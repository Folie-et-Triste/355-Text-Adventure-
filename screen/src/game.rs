use std::collections::BTreeSet;

use room::{Direction, Item, Location, Puzzle, Rooms};

/// The adapter for the team's parser can translate its results into these actions.
pub enum Action {
    Look,
    Go(Direction),
    Take(Item),
    Solve(Puzzle),
}

/// The player data the coordinator needs. The preview uses these values;
/// a character adapter can supply its own store through this interface.
pub trait PlayerState {
    fn health(&self) -> i32;
    fn score(&self) -> i32;
    fn inventory(&self) -> &[Item];
    fn give(&mut self, item: Item);
    fn remove(&mut self, item: Item);
    fn add_score(&mut self, points: i32);
}

#[derive(Default)]
pub struct PreviewPlayer {
    inventory: Vec<Item>,
    score: i32,
}

impl PlayerState for PreviewPlayer {
    fn health(&self) -> i32 { 100 }
    fn score(&self) -> i32 { self.score }
    fn inventory(&self) -> &[Item] { &self.inventory }
    fn give(&mut self, item: Item) { self.inventory.push(item); }
    fn remove(&mut self, item: Item) { self.inventory.retain(|held| *held != item); }
    fn add_score(&mut self, points: i32) { self.score += points; }
}

pub struct Game<P> {
    location: Location,
    visited: BTreeSet<Location>,
    rooms: Rooms,
    player: P,
}

pub struct View<'a> {
    pub location: Location,
    pub visited: &'a BTreeSet<Location>,
    pub description: &'static str,
    pub objects: &'a [Item],
    pub pending_puzzle: Option<Puzzle>,
    pub inventory: &'a [Item],
    pub health: i32,
    pub score: i32,
    pub completed: usize,
}

impl<P: PlayerState> Game<P> {
    pub fn new(player: P) -> Self {
        Self { location: Location::Corridor, visited: BTreeSet::new(), rooms: Rooms::default(), player }
    }

    pub fn view(&self) -> View<'_> {
        View {
            location: self.location,
            visited: &self.visited,
            description: self.rooms.description(self.location),
            objects: self.rooms.objects(self.location),
            pending_puzzle: self.rooms.pending_puzzle(self.location),
            inventory: self.player.inventory(),
            health: self.player.health(),
            score: self.player.score(),
            completed: self.rooms.completed(),
        }
    }

    pub fn act(&mut self, action: Action) -> String {
        match action {
            Action::Look => "You take a closer look.".into(),
            Action::Go(direction) => {
                let Some(next) = self.location.destination(direction) else {
                    return "There is no passage in that direction.".into();
                };
                self.location = next;
                if next != Location::Corridor {
                    self.visited.insert(next);
                }
                format!("You enter the {}.", next.name())
            }
            Action::Take(item) => {
                if !self.rooms.take(self.location, item) {
                    return "That item is not here.".into();
                }
                self.player.give(item);
                format!("You take the {}.", item.name())
            }
            Action::Solve(puzzle) => {
                let item = puzzle.required_item();
                let has_item = self.player.inventory().contains(&item);
                match self.rooms.solve(self.location, puzzle, has_item) {
                    Ok(message) => {
                        self.player.remove(item);
                        self.player.add_score(10);
                        if self.rooms.completed() == Location::ROOMS.len() {
                            format!("{message} All three rooms are solved. You can still explore or type quit.")
                        } else {
                            message.into()
                        }
                    }
                    Err(message) => message.into(),
                }
            }
        }
    }
}
