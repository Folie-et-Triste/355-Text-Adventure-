
use super::{Exit, flooded_archive, forgotten_mine};
use crate::assets::{player::Player, world::Direction::*};

#[test]
fn guard_appears_with_player_and_disappears_when_defeated() {
    use crate::{Cell, ScreenState};
    let mut level = forgotten_mine(Player::new("player"));
    let mut screen = ScreenState::default();
    screen.set_level(&level);
    assert_eq!(screen.grid.get(7, 2), Some(Cell::Guard));
    for direction in [Right, Right, Down, Down, Right, Right, Right, Right, Right] {
        assert!(level.move_player(direction));
    }
    screen.set_level(&level);
    assert_eq!(screen.grid.get(7, 2), Some(Cell::PlayerAndGuard));
    assert!(!level.move_player(Right));
    let (guard, player) = level.guard_encounter().unwrap();
    guard.attack(player);
    guard.attack(player);
    guard.attack(player);
    screen.set_level(&level);
    assert_eq!(screen.grid.get(7, 2), Some(Cell::Player));
    assert!(level.move_player(Right));
}

#[test]
fn map_reflects_rooms_items_exit_and_player_movement() {
    use crate::{Cell, ScreenState};
    let mut level = forgotten_mine(Player::new("player"));
    let mut screen = ScreenState::default();
    screen.set_level(&level);
    assert_eq!(screen.grid.get(0, 0), Some(Cell::Player));
    assert_eq!(screen.grid.get(0, 1), Some(Cell::Wall));
    assert_eq!(screen.grid.get(1, 0), Some(Cell::Floor));
    assert_eq!(screen.grid.get(2, 0), Some(Cell::Item));
    assert_eq!(screen.grid.get(8, 4), Some(Cell::Exit));
    assert!(level.move_player(Right));
    screen.set_level(&level);
    assert_eq!(screen.grid.get(0, 0), Some(Cell::Floor));
    assert_eq!(screen.grid.get(1, 0), Some(Cell::Player));
    assert!(level.move_player(Right));
    assert!(level.take_item("lantern"));
    assert!(level.take_item("pickaxe"));
    assert!(level.move_player(Left));
    screen.set_level(&level);
    assert_eq!(screen.grid.get(2, 0), Some(Cell::Floor));
    assert_eq!(screen.inventory, ["Lantern", "Pickaxe"]);
}

#[test]
fn mine_connects_to_archive_and_preserves_inventory() {
    let mut mine = forgotten_mine(Player::new("player"));
    assert_eq!(mine.player().position(), (0, 0));
    assert!(!mine.move_player(Down));
    for direction in [Right, Right] {
        assert!(mine.move_player(direction));
    }
    assert!(mine.take_item("lantern"));
    assert!(!mine.take_item("lantern"));
    for direction in [Down, Down, Right, Right, Down, Down, Right, Right, Right, Right] {
        assert!(mine.move_player(direction));
    }
    assert_eq!(mine.exit_here(), Some(Exit::NextLevel));
    let mut archive = flooded_archive(mine.into_player());
    assert_eq!(archive.player().position(), (0, 4));
    assert!(archive.player().inventory().contains("Lantern"));
    for direction in [Right, Right, Right, Right, Up, Up, Right, Right] {
        assert!(archive.move_player(direction));
    }
    assert!(archive.take_item("Glass Bottle"));
    for direction in [Left, Left, Up, Up, Right, Right, Right, Right] {
        assert!(archive.move_player(direction));
    }
    assert_eq!(archive.exit_here(), Some(Exit::DungeonExit));
}

#[test]
fn every_room_and_item_can_be_reached() {
    use std::collections::{HashSet, VecDeque};
    for level in [
        forgotten_mine(Player::new("player")),
        flooded_archive(Player::new("player")),
    ] {
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([level.player().position()]);
        while let Some((x, y)) = queue.pop_front() {
            if !seen.insert((x, y)) {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx >= 0 && ny >= 0 && level.room(nx as usize, ny as usize).is_some() {
                    queue.push_back((nx as usize, ny as usize));
                }
            }
        }
        for y in 0..super::HEIGHT {
            for x in 0..super::WIDTH {
                if level.room(x, y).is_some() {
                    assert!(
                        seen.contains(&(x, y)),
                        "unreachable room {x},{y} in {}",
                        level.name
                    );
                }
            }
        }
    }
}
