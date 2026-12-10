//! Turn-based combat rules for the text adventure.
//!
//! The combat engine accepts structured actions and returns narration. It does
//! not parse free-form commands or depend on the graphical screen crate.
pub struct player{
    pub inventroy : Vec<& 'static str>
}
use std::hash::{BuildHasher, Hash, Hasher, RandomState};

const PLAYER_MAX_HEALTH: i32 = 100;
const PLAYER_DAMAGE: i32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Torch,
    Coin,
}

impl Item {
    pub fn name(self) -> &'static str {
        match self {
            Self::Torch => "Torch",
            Self::Coin => "Coin",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Guard,
    Goblin,
}

impl EnemyKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Guard => "Guard",
            Self::Goblin => "Goblin",
        }
    }

    fn max_health(self) -> i32 {
        match self {
            Self::Guard => 30,
            Self::Goblin => 20,
        }
    }

    fn damage(self) -> i32 {
        match self {
            Self::Guard => 5,
            Self::Goblin => 3,
        }
    }

    fn special_item(self) -> Item {
        match self {
            Self::Guard => Item::Torch,
            Self::Goblin => Item::Coin,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyIntent {
    Attack,
    Brace,
    Defend,
}

impl EnemyIntent {
    pub fn description(self) -> &'static str {
        match self {
            Self::Attack => "The enemy is preparing to attack.",
            Self::Brace => "The guard braces behind its armor.",
            Self::Defend => "The goblin crouches and prepares to dodge.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerAction {
    Attack,
    Defend,
    UseItem(Item),
    Flee,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncounterStatus {
    Ongoing,
    Victory,
    Defeat,
    Fled,
}

#[derive(Clone, Debug)]
pub struct RoundResult {
    pub messages: Vec<String>,
    pub status: EncounterStatus,
}

/// A single encounter. The caller can map `PlayerAction` to keyboard, parser,
/// or UI input without changing these combat rules.
pub struct CombatEncounter {
    enemy_kind: EnemyKind,
    enemy_health: i32,
    player_health: i32,
    inventory: Vec<Item>,
    round: u32,
    status: EncounterStatus,
}

impl CombatEncounter {
    /// Creates a console-prototype encounter with one Torch and one Coin, so
    /// either special solution can be tried immediately.
    pub fn new(enemy_kind: EnemyKind) -> Self {
        Self::with_player(enemy_kind, PLAYER_MAX_HEALTH, vec![Item::Torch, Item::Coin])
    }

    /// Start an encounter with the adventure player's current combat resources.
    pub fn with_player(enemy_kind: EnemyKind, health: i32, inventory: Vec<Item>) -> Self {
        let player_health = health.clamp(0, PLAYER_MAX_HEALTH);
        Self {
            enemy_kind,
            enemy_health: enemy_kind.max_health(),
            player_health,
            inventory,
            round: 0,
            status: if player_health == 0 {
                EncounterStatus::Defeat
            } else {
                EncounterStatus::Ongoing
            },
        }
    }

    pub fn enemy_kind(&self) -> EnemyKind {
        self.enemy_kind
    }

    pub fn enemy_health(&self) -> i32 {
        self.enemy_health
    }

    pub fn player_health(&self) -> i32 {
        self.player_health
    }

    pub fn status(&self) -> EncounterStatus {
        self.status
    }

    pub fn inventory(&self) -> &[Item] {
        &self.inventory
    }

    /// The enemy signals its next move before the player chooses an action.
    pub fn next_intent(&self) -> EnemyIntent {
        let next_round = self.round + 1;
        match self.enemy_kind {
            // Brace every third round; attack on the others.
            EnemyKind::Guard if next_round % 3 == 0 => EnemyIntent::Brace,
            EnemyKind::Guard => EnemyIntent::Attack,
            // Defend every third round; attack on the others.
            EnemyKind::Goblin if next_round % 3 == 0 => EnemyIntent::Defend,
            EnemyKind::Goblin => EnemyIntent::Attack,
        }
    }

    /// Resolves one structured player action and returns narration for the
    /// console or a future scrolling-text interface.
    pub fn act(&mut self, action: PlayerAction) -> RoundResult {
        if self.status != EncounterStatus::Ongoing {
            return self.result(vec!["This encounter has already ended.".into()]);
        }

        if action == PlayerAction::Flee {
            self.status = EncounterStatus::Fled;
            return self.result(vec!["You retreat to the previous room.".into()]);
        }

        if let PlayerAction::UseItem(item) = action {
            if !self.inventory.contains(&item) {
                return self.result(vec![format!("You do not have a {}.", item.name())]);
            }
            if item == self.enemy_kind.special_item() {
                if item == Item::Coin {
                    if let Some(index) = self.inventory.iter().position(|carried| *carried == Item::Coin) {
                        self.inventory.remove(index);
                    }
                }
                self.enemy_health = 0;
                self.status = EncounterStatus::Victory;
                let message = match self.enemy_kind {
                    EnemyKind::Guard => "The bright Torch makes the guard recoil. It falls, defeated.".to_string(),
                    EnemyKind::Goblin => "The goblin darts after the Coin, leaving it defeated.".to_string(),
                };
                return self.result(vec![message]);
            }
        }

        self.round += 1;
        let intent = self.intent_for_round(self.round);
        let mut messages = Vec::new();
        let defending = action == PlayerAction::Defend;

        match action {
            PlayerAction::Attack => {
                if intent == EnemyIntent::Defend && self.goblin_dodges() {
                    messages.push("The goblin dodges your attack completely.".into());
                } else {
                    let damage = if matches!(intent, EnemyIntent::Brace | EnemyIntent::Defend) {
                        PLAYER_DAMAGE / 2
                    } else {
                        PLAYER_DAMAGE
                    };
                    self.enemy_health = (self.enemy_health - damage).max(0);
                    messages.push(format!("You hit the {} for {damage} damage.", self.enemy_kind.name()));
                }
            }
            PlayerAction::Defend => messages.push("You brace for the enemy's move.".into()),
            PlayerAction::UseItem(_) => messages.push("That item has no effect on this enemy.".into()),
            PlayerAction::Flee => unreachable!(),
        }

        if self.enemy_health == 0 {
            self.status = EncounterStatus::Victory;
            messages.push(format!("The {} is defeated.", self.enemy_kind.name()));
            return self.result(messages);
        }

        match intent {
            EnemyIntent::Attack => {
                let mut damage = self.enemy_kind.damage();
                if defending {
                    damage = (damage + 1) / 2;
                }
                self.player_health = (self.player_health - damage).max(0);
                messages.push(format!(
                    "The {} hits you for {damage} damage.",
                    self.enemy_kind.name()
                ));
            }
            EnemyIntent::Brace => messages.push("The guard holds its defensive stance.".into()),
            EnemyIntent::Defend => messages.push("The goblin stays low, watching for your next move.".into()),
        }

        if self.player_health == 0 {
            self.status = EncounterStatus::Defeat;
            messages.push("You have been defeated.".into());
        } else {
            messages.push(format!(
                "Health: you {}, {} {}.",
                self.player_health,
                self.enemy_kind.name(),
                self.enemy_health
            ));
        }
        self.result(messages)
    }

    fn intent_for_round(&self, round: u32) -> EnemyIntent {
        match self.enemy_kind {
            EnemyKind::Guard if round % 3 == 0 => EnemyIntent::Brace,
            EnemyKind::Guard => EnemyIntent::Attack,
            EnemyKind::Goblin if round % 3 == 0 => EnemyIntent::Defend,
            EnemyKind::Goblin => EnemyIntent::Attack,
        }
    }

    fn goblin_dodges(&self) -> bool {
        let mut hasher = RandomState::new().build_hasher();
        (self.round, self.enemy_health).hash(&mut hasher);
        hasher.finish() % 2 == 0
    }

    fn result(&self, messages: Vec<String>) -> RoundResult {
        RoundResult { messages, status: self.status }
    }
}
