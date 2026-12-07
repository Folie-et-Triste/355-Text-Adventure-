use super::player::Player;
use super::enemy::DungeonGuard;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

pub struct World {
    pub player: Player,
    width: usize,
    height: usize,
    guard: Option<((usize, usize), Direction, DungeonGuard)>,
}

impl World {
    /// Creates a rectangular world, with (0, 0) at the top left.
    pub fn new(width: usize, height: usize, player: Player) -> Self {
        assert!(width > 0 && height > 0, "world dimensions must be positive");
        assert!(player.position().0 < width && player.position().1 < height, "player must be inside the world");
        Self { player, width, height, guard: None }
    }

    /// Place a guard in a room, blocking the specified exit from that room.
    pub fn place_guard(&mut self, position: (usize, usize), exit: Direction) {
        assert!(position.0 < self.width && position.1 < self.height, "guard must be inside the world");
        self.guard = Some((position, exit, DungeonGuard::new()));
    }

    /// Position of the active guard, if it has not been defeated or frightened away.
    pub fn guard_position(&self) -> Option<(usize, usize)> {
        self.guard.as_ref().and_then(|(position, _, guard)| {
            guard.blocks_passage().then_some(*position)
        })
    }

    /// Access the guard and player together only when they are in the same room.
    pub fn guard_encounter(&mut self) -> Option<(&mut DungeonGuard, &mut Player)> {
        let (position, _, guard) = self.guard.as_mut()?;
        if *position == self.player.position() {
            Some((guard, &mut self.player))
        } else {
            None
        }
    }

    /// Moves the player one cell, returning false at the edge of the world.
    pub fn move_player(&mut self, direction: Direction) -> bool {
        let (x, y) = self.player.position();
        if let Some((position, exit, guard)) = &self.guard {
            if *position == (x, y) && *exit == direction && guard.blocks_passage() {
                return false;
            }
        }
        let destination = match direction {
            Direction::Left => x.checked_sub(1).map(|x| (x, y)),
            Direction::Right => x.checked_add(1).map(|x| (x, y)),
            Direction::Up => y.checked_sub(1).map(|y| (x, y)),
            Direction::Down => y.checked_add(1).map(|y| (x, y)),
        };
        if let Some((x, y)) = destination {
            if x < self.width && y < self.height {
                self.player.x_position = x;
                self.player.y_position = y;
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{Direction, Player, World};
    use crate::assets::enemy::AttackResult;

    #[test]
    fn guard_blocks_exit_until_defeated_and_key_is_taken_once() {
        let mut world = World::new(2, 1, Player::new("player"));
        world.place_guard((0, 0), Direction::Right);
        assert!(!world.move_player(Direction::Right));
        let (guard, player) = world.guard_encounter().unwrap();
        assert!(!guard.take_key(player));
        assert_eq!(guard.attack(player), AttackResult::Exchanged { guard_health: 20, player_health: 95 });
        assert_eq!(guard.attack(player), AttackResult::Exchanged { guard_health: 10, player_health: 90 });
        assert_eq!(guard.attack(player), AttackResult::GuardDefeated);
        assert!(guard.take_key(player));
        assert!(!guard.take_key(player));
        assert!(player.inventory().contains("Key"));
        assert!(world.move_player(Direction::Right));
        assert!(world.guard_encounter().is_none());
    }

    #[test]
    fn torch_bypasses_guard_without_being_consumed() {
        let mut world = World::new(2, 1, Player::new("player"));
        world.place_guard((0, 0), Direction::Right);
        let (guard, player) = world.guard_encounter().unwrap();
        assert!(!guard.use_torch(player));
        player.inventory_mut().add_item("Torch".into());
        assert!(guard.use_torch(player));
        assert!(player.inventory().contains("Torch"));
        assert!(guard.take_key(player));
        assert!(world.move_player(Direction::Right));
    }

    #[test]
    fn moves_and_stops_at_each_edge() {
        let mut world = World::new(2, 2, Player::new("player"));
        assert!(!world.move_player(Direction::Left));
        assert!(!world.move_player(Direction::Up));
        assert_eq!(world.player.position(), (0, 0));
        assert!(world.move_player(Direction::Right));
        assert!(!world.move_player(Direction::Right));
        assert!(world.move_player(Direction::Down));
        assert!(!world.move_player(Direction::Down));
        assert_eq!(world.player.position(), (1, 1));
        assert!(world.move_player(Direction::Left));
        assert!(world.move_player(Direction::Up));
        assert_eq!(world.player.position(), (0, 0));
    }
}
