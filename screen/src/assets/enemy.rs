use super::player::Player;

/// What happened when the player attacked the guard.
#[derive(Debug, PartialEq, Eq)]
pub enum AttackResult {
    PlayerDefeated,
    GuardUnavailable,
    GuardDefeated,
    Exchanged { guard_health: i32, player_health: i32 },
}

/// A guard that blocks a passage until defeated or frightened away.
pub struct DungeonGuard {
    health: i32,
    fled: bool,
    key_available: bool,
}

impl Default for DungeonGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl DungeonGuard {
    pub fn new() -> Self {
        Self { health: 30, fled: false, key_available: true }
    }

    pub fn description(&self) -> &'static str {
        if self.fled {
            "The guard has fled, leaving a key behind."
        } else if self.health == 0 {
            "The defeated guard lies beside a cracked shield."
        } else {
            "A dungeon guard blocks the passage. It carries a key and a cracked shield."
        }
    }

    pub fn blocks_passage(&self) -> bool {
        self.health > 0 && !self.fled
    }

    pub fn health(&self) -> i32 {
        self.health
    }

    /// The player deals 10 damage; a surviving guard deals 5 in return.
    pub fn attack(&mut self, player: &mut Player) -> AttackResult {
        if player.health() <= 0 { return AttackResult::PlayerDefeated; }
        if !self.blocks_passage() { return AttackResult::GuardUnavailable; }
        self.health = (self.health - 10).max(0);
        if self.health == 0 { return AttackResult::GuardDefeated; }
        player.take_damage(5);
        if player.health() == 0 { AttackResult::PlayerDefeated } else {
            AttackResult::Exchanged { guard_health: self.health, player_health: player.health() }
        }
    }

    /// A torch in the player's inventory frightens the guard away; it is not consumed.
    pub fn use_torch(&mut self, player: &Player) -> bool {
        if player.health() <= 0 || !self.blocks_passage() || !player.inventory().contains("Torch") {
            return false;
        }
        self.fled = true;
        true
    }

    /// Take the key once the guard has been defeated or frightened away.
    pub fn take_key(&mut self, player: &mut Player) -> bool {
        if player.health() <= 0 || self.blocks_passage() || !self.key_available { return false; }
        self.key_available = false;
        player.inventory_mut().add_item("Key".into());
        true
    }
}
