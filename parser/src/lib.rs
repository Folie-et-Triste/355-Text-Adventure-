use regex::Regex;
use std::collections::{HashMap, HashSet};
use room::{Direction, Item, Puzzle, Rooms};
use std::sync::LazyLock;
use character::player;
use character::{Item as CombatItem, PlayerAction};
use screen::game::{Action, Game, PlayerState};

extern crate screen;
extern crate room;
extern crate character;
//type Verb = Box<dyn Fn() + Send + Sync + 'static>;
//type VerbNoun = dyn Fn(String);
//type VerbNounNoun = dyn Fn(String,String);
// fn look(){
//print!("Look!");
//}
//fn inputhandle(input: String) -> Vec<str> {
    

//}
//fn moveparse(){

//}


static LOOK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(look|see|inspect|examine|view)\b").unwrap());


static GO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(go|move|walk|crawl)\b").unwrap());

static TAKE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(take|pick|grab|get|collect)\b").unwrap());

static SOLVE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(solve|answer|complete|figure)\b").unwrap());

static CHALLENGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(challenge|confront|taunt|provoke|fight)\b").unwrap());

static COMBAT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(attack|strike|hit|defend|block|dodge|parry)\b").unwrap());

fn CheckVerb(word: String) -> String {
let mut result= "";

if LOOK.is_match(&word) {
        result = "look";
    }else if GO.is_match(&word) {
        result = "go";
    }else if TAKE.is_match(&word){
        result = "take";
    }else if SOLVE.is_match(&word){
        result = "solve";
    }else if CHALLENGE.is_match(&word){
        result= "challenge";
    }else if COMBAT.is_match(&word){
        result = "combat";
    }
    else{
        result = "false";
    }
    result.to_string()
}
fn checkObject(word: String) -> Option<Item>{
    match word.as_str(){
        "water" => Some(Item::Flask),
        "flask" => Some(Item::Flask),
       "book" => Some(Item::Book),
        "matches" => Some(Item::Matches),
        "silver" => Some(Item::Coin),
        "coin" => Some(Item::Coin),
        "bookmark" => Some(Item::Bookmark),
        "map" => Some(Item::Map),
        _ => None
    }

}
pub fn parse(input: String, player: &Game<impl PlayerState>) -> Option<Action> {
    let input = input.to_ascii_lowercase();
    let line: Vec<&str> = input.split_whitespace().collect();
    let (verb, words) = line.split_first()?;
    match CheckVerb(verb.to_string()).as_str() {
        "look" => Some(Action::Look),
        "go" => Some(Action::Go(checkDirection(words.first()?.to_string())?)),
        "take" => match words {
            ["hand-drawn", "map"] => Some(Action::Take(Item::Map)),
            ["up", item, ..] | [item, ..] => Some(Action::Take(checkObject(item.to_string())?)),
            [] => None,
        },
        "solve" => Some(Action::Solve(checkLocation(player)?)),
        "challenge" => Some(Action::ChallengeGoblin),
        "combat" => match *verb {
            "attack" | "strike" | "hit" => Some(Action::Combat(PlayerAction::Attack)),
            "defend" | "block" | "dodge" | "parry" => Some(Action::Combat(PlayerAction::Defend)),
            _ => None,
        },
        _ => match line.as_slice() {
            ["north" | "south" | "east" | "west"] => {
                Some(Action::Go(checkDirection(verb.to_string())?))
            }
            ["water", "plant"] => Some(Action::Solve(Puzzle::WaterPlant)),
            ["shelve", "book"] => Some(Action::Solve(Puzzle::ShelveBook)),
            ["light", "lantern"] => Some(Action::Solve(Puzzle::LightLantern)),
            ["use", "coin"] | ["use", "silver", "coin"] => {
                Some(Action::Combat(PlayerAction::UseItem(CombatItem::Coin)))
            }
            ["flee"] => Some(Action::Combat(PlayerAction::Flee)),
            _ => {
                println!("Bad Command");
                None
            }
        },
    }
}
fn checkLocation(player: &Game<impl PlayerState>) -> Option<Puzzle> {
    match player.location.name(){
        "Gardener's Room" => Some(Puzzle::WaterPlant),
        "Lost Study" => Some(Puzzle::ShelveBook),
        "Lantern Room" => Some(Puzzle::LightLantern),
        _ => None
    }
}
fn checkDirection(word: String) -> Option<Direction>{
    match word.as_str(){
        "north" => Some(Direction::North),
        "south" => Some(Direction::South),
        "east" => Some(Direction::East),
        "west" => Some(Direction::West),
        _ => None
    }
}
fn addItem(item: &'static str, curScreen: &mut room::Room, mut player: player) -> bool{
    if curScreen.objects.contains(&item){
        curScreen.objects.retain(|&value| value != item);
        player.inventroy.push(item);

        return true;}
    return false;



    }
    // while loop that continues if there is no verbs and the vec is not empty
    //looking for one or two objects







fn main() {
    

}
