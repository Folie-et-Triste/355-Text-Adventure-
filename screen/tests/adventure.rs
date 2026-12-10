#[path = "../src/preview.rs"]
mod preview;

use room::{Item, Location};
use screen::game::{Game, PreviewPlayer};

#[test]
fn goblin_uses_adventure_health_and_inventory() {
    let mut game = Game::new(PreviewPlayer::default());
    for command in ["west", "challenge goblin"] {
        preview::submit(&mut game, command).unwrap();
    }
    assert!(preview::submit(&mut game, "use silver coin").unwrap().contains("do not have"));
    preview::submit(&mut game, "attack").unwrap();
    assert_eq!(game.view().health, 97);
    preview::submit(&mut game, "east").unwrap();
    assert_eq!(game.view().location, Location::Study);
    preview::submit(&mut game, "flee").unwrap();
    assert_eq!(game.view().location, Location::Corridor);
    assert!(game.view().encounter.is_none());

    for command in [
        "north", "take water flask", "water plant", "take silver coin", "south",
        "west", "challenge goblin",
    ] {
        preview::submit(&mut game, command).unwrap();
    }
    assert_eq!(game.view().encounter.unwrap().player_health(), 97);
    preview::submit(&mut game, "use silver coin").unwrap();
    assert!(game.view().encounter.is_none());
    assert!(!game.view().goblin_present);
    assert!(!game.view().inventory.contains(&Item::Coin));
    assert_eq!(game.view().health, 97);
}

#[test]
fn submitted_commands_complete_all_three_rooms() {
    let mut game = Game::new(PreviewPlayer::default());
    assert_eq!(game.view().location, Location::Corridor);
    assert!(game.view().visited.is_empty());
    assert!(preview::submit(&mut game, "help").unwrap().contains("go north"));
    assert!(preview::submit(&mut game, " nonsense ").unwrap().contains("not recognized"));
    assert!(preview::submit(&mut game, "south").unwrap().contains("no passage"));
    assert_eq!(game.view().location, Location::Corridor);
    assert!(game.view().visited.is_empty());

    for (enter, leave, supply, solve, reward) in [
        (" GO  NORTH ", "south", Item::Flask, "water plant", Item::Coin),
        ("west", "east", Item::Book, "shelve book", Item::Bookmark),
        ("east", "west", Item::Matches, "light lantern", Item::Map),
    ] {
        preview::submit(&mut game, enter).unwrap();
        let score = game.view().score;
        assert_eq!(preview::hint(&game.view()), format!("Try: take {}", supply.name()));
        preview::submit(&mut game, solve).unwrap();
        assert_eq!(game.view().score, score);

        preview::submit(&mut game, &format!("take {}", supply.name())).unwrap();
        assert_eq!(preview::hint(&game.view()), format!("Try: {solve}"));
        let result = preview::submit(&mut game, solve).unwrap();
        if game.view().completed == 3 {
            assert!(result.contains("All three rooms are solved"));
        }
        preview::submit(&mut game, solve).unwrap();
        assert_eq!(game.view().score, score + 10);
        assert!(!game.view().inventory.contains(&supply));

        let pickup = format!("take {}", reward.name());
        assert_eq!(preview::hint(&game.view()), format!("Try: {pickup}"));
        preview::submit(&mut game, &pickup).unwrap();
        assert!(preview::submit(&mut game, &pickup).unwrap().contains("not here"));
        preview::submit(&mut game, leave).unwrap();
    }

    let view = game.view();
    assert_eq!(view.completed, 3);
    assert_eq!(view.visited.len(), 3);
    assert_eq!(view.inventory, &[Item::Coin, Item::Bookmark, Item::Map]);
    assert_eq!(view.location, Location::Corridor);
    assert_eq!(view.score, 30);
    assert_eq!(view.health, 100);
    assert!(preview::submit(&mut game, "quit").is_none());
}
