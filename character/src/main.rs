use std::io::{self, Write};

use character::{CombatEncounter, EnemyKind, EncounterStatus, Item, PlayerAction};

fn main() {
    println!("Text Adventure Combat Prototype");
    println!("Choose an encounter to try. Each encounter starts with 100 health, a Torch, and a Coin.\n");

    loop {
        println!("1) Guard encounter");
        println!("2) Goblin encounter");
        println!("0) Quit");
        let Some(choice) = read_number("Choose: ") else {
            break;
        };

        let kind = match choice {
            1 => EnemyKind::Guard,
            2 => EnemyKind::Goblin,
            0 => break,
            _ => {
                println!("Choose 1, 2, or 0.\n");
                continue;
            }
        };

        run_encounter(kind);
        println!();
    }

    println!("Goodbye.");
}

fn run_encounter(kind: EnemyKind) {
    let mut encounter = CombatEncounter::new(kind);
    println!("\nA {} blocks your way.", kind.name());
    println!("{}", encounter.next_intent().description());

    while encounter.status() == EncounterStatus::Ongoing {
        println!("\nYour health: {} | {} health: {}", encounter.player_health(), kind.name(), encounter.enemy_health());
        let Some(action) = choose_action(&encounter) else {
            return;
        };

        let result = encounter.act(action);
        for message in result.messages {
            println!("{message}");
        }

        if result.status == EncounterStatus::Ongoing {
            println!("{}", encounter.next_intent().description());
        }
    }

    match encounter.status() {
        EncounterStatus::Victory => println!("You can now move past the defeated enemy."),
        EncounterStatus::Defeat => println!("Encounter over: you were defeated."),
        EncounterStatus::Fled => println!("Encounter over: you returned to the previous room."),
        EncounterStatus::Ongoing => unreachable!(),
    }
}

fn choose_action(encounter: &CombatEncounter) -> Option<PlayerAction> {
    loop {
        println!("1) Attack");
        println!("2) Defend");
        println!("3) Use an item");
        println!("4) Flee to the previous room");

        match read_number("Choose an action: ")? {
            1 => return Some(PlayerAction::Attack),
            2 => return Some(PlayerAction::Defend),
            3 => {
                if let Some(item) = choose_item(encounter)? {
                    return Some(PlayerAction::UseItem(item));
                }
            }
            4 => return Some(PlayerAction::Flee),
            _ => println!("Choose 1, 2, 3, or 4."),
        }
    }
}

fn choose_item(encounter: &CombatEncounter) -> Option<Option<Item>> {
    println!("Items:");
    for (index, item) in encounter.inventory().iter().enumerate() {
        println!("{}) {}", index + 1, item.name());
    }
    println!("0) Cancel");

    loop {
        let choice = read_number("Choose an item: ")?;
        if choice == 0 {
            return Some(None);
        }
        if let Some(item) = encounter.inventory().get((choice - 1) as usize) {
            return Some(Some(*item));
        }
        println!("Choose one of the listed items, or 0 to cancel.");
    }
}

fn read_number(prompt: &str) -> Option<u32> {
    loop {
        print!("{prompt}");
        io::stdout().flush().ok()?;

        let mut input = String::new();
        if io::stdin().read_line(&mut input).ok()? == 0 {
            return None;
        }
        match input.trim().parse::<u32>() {
            Ok(number) => return Some(number),
            Err(_) => println!("Enter a number from the menu."),
        }
    }
}
