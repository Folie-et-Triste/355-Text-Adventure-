use std::collections::BTreeSet;

use character::{CombatEncounter, EncounterStatus, EnemyKind, Item as CombatItem, PlayerAction};
use room::{Direction, Item, Location, Puzzle, Rooms};

/// The adapter for the team's parser can translate its results into these actions.
pub enum Action {
    Look,
    Go(Direction),
    Take(Item),
    Solve(Puzzle),
    ChallengeGoblin,
    Combat(PlayerAction),

}

/// The player data the coordinator needs. The preview uses these values;
/// a character adapter can supply its own store through this interface.
pub trait PlayerState {
    fn health(&self) -> i32;
    fn set_health(&mut self, health: i32);
    fn score(&self) -> i32;
    fn inventory(&self) -> &[Item];
    fn give(&mut self, item: Item);
    fn remove(&mut self, item: Item);
    fn add_score(&mut self, points: i32);
}

pub struct PreviewPlayer {
    health: i32,
    inventory: Vec<Item>,
    score: i32,
}

impl Default for PreviewPlayer {
    fn default() -> Self {
        Self { health: 100, inventory: Vec::new(), score: 0 }
    }
}

impl PlayerState for PreviewPlayer {
    fn health(&self) -> i32 { self.health }
    fn set_health(&mut self, health: i32) { self.health = health; }
    fn score(&self) -> i32 { self.score }
    fn inventory(&self) -> &[Item] { &self.inventory }
    fn give(&mut self, item: Item) { self.inventory.push(item); }
    fn remove(&mut self, item: Item) {
        if let Some(index) = self.inventory.iter().position(|held| *held == item) {
            self.inventory.remove(index);
        }
    }
    fn add_score(&mut self, points: i32) { self.score += points; }
}

pub struct Game<P> {
   pub location: Location,
    visited: BTreeSet<Location>,
    rooms: Rooms,
    player: P,
    encounter: Option<CombatEncounter>,
    goblin_defeated: bool,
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
    pub encounter: Option<&'a CombatEncounter>,
    pub goblin_present: bool,
}

impl<P: PlayerState> Game<P> {
    pub fn new(player: P) -> Self {
        Self {
            location: Location::Corridor,
            visited: BTreeSet::new(),
            rooms: Rooms::default(),
            player,
            encounter: None,
            goblin_defeated: false,
        }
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
            encounter: self.encounter.as_ref(),
            goblin_present: self.location == Location::Study && !self.goblin_defeated,
        }
    }

    pub fn act(&mut self, action: Action) -> String {
        if self.player.health() == 0 {
            return "You have been defeated. Type quit to leave.".into();
        }
        if self.encounter.is_some() {
            return match action {
                Action::Combat(action) => self.combat_turn(action),
                Action::Look => "Watch the goblin's next move.".into(),
                _ => "Finish the encounter or flee before exploring.".into(),
            };
        }
        match action {
            Action::ChallengeGoblin if self.location == Location::Study && !self.goblin_defeated => {
                let items = self.player.inventory().iter()
                    .filter(|&&item| item == Item::Coin)
                    .map(|_| CombatItem::Coin)
                    .collect();
                self.encounter = Some(CombatEncounter::with_player(
                    EnemyKind::Goblin,
                    self.player.health(),
                    items,
                ));
                "The goblin accepts your challenge.".into()
            }
            Action::ChallengeGoblin => "There is no goblin here to challenge.".into(),
            Action::Combat(_) => "You are not in combat.".into(),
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

    fn combat_turn(&mut self, action: PlayerAction) -> String {
        let encounter = self.encounter.as_mut().expect("combat turn requires an encounter");
        let items_before = encounter.inventory().len();
        let result = encounter.act(action);
        self.player.set_health(encounter.player_health());
        // The silver coin is the only adventure item passed to this encounter.
        if encounter.inventory().len() < items_before {
            self.player.remove(Item::Coin);
        }
        match result.status {
            EncounterStatus::Ongoing => {}
            EncounterStatus::Victory => {
                self.goblin_defeated = true;
                self.encounter = None;
            }
            EncounterStatus::Fled => {
                // The study has one entrance, from the corridor.
                self.location = Location::Corridor;
                self.encounter = None;
            }
            EncounterStatus::Defeat => self.encounter = None,
        }
        result.messages.join(" ")
    }
}
