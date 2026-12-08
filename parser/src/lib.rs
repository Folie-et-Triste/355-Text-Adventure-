use regex::{Regex, regex};
use std::collections::{HashMap, HashSet};
extern crate screen;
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
const THROW: &str = "throw|toss|huck|";

const GO: &str = "go|move|walk|crawl";
const take: &str = "take|pick|grab|";


fn CheckVerb(word: &str) -> &str {
let mut result= "";
    if regex!(r"throw|toss|huck").is_match(word){
        result = "throw:";
    }else if regex!(r"go|move|walk|crawl").is_match(word) {
        result = "go";
    }else if regex!(r"take|pick|grab|").is_match(word){
        result = "take";
    }else{
        result = "false";
    }
    return result;
}
fn checkObject(inv: Vec<&str>, items: Vec<&str>, word: &str) -> bool{
    if(inv.contains(&word) || items.contains(&word)){
        return true
    }else{
        return false;
    }
}
fn parse(input: String) {

    //splint user input by white space and pass it through lexing
 let line : Vec<&str> = input.split_whitespace().collect();
    if CheckVerb(line[0]) == "false"{
        println!("Bad Command");
    }
    let command = vec![line[0]];
    for word in line.iter(){
        if CheckVerb(word) == "false" {
            break;
        }

    }
fn addItem(item : &'static str, curScreen: &mut room::Room, mut player: character::player) -> bool{
    if curScreen.objects.contains(&item){
        curScreen.objects.retain(|&value| value != item);
        player.inventroy.push(item);

        return true;}
    return false;



    }
}

    // while loop that continues if there is no verbs and the vec is not empty
    //looking for one or two objects







fn main() {
    

}
