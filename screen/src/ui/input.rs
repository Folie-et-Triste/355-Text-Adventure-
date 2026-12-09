use macroquad::prelude::*;

pub fn poll_command(buffer: &mut String) -> Option<String> {
    while let Some(character) = get_char_pressed() {
        if !character.is_control() && buffer.len() < 256 {
            buffer.push(character);
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        buffer.pop();
    }
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
        let submitted = std::mem::take(buffer);
        let command = submitted.trim();
        if !command.is_empty() {
            return Some(command.to_owned());
        }
    }
    None
}

/// Keep the latest characters visible without cutting through a UTF-8 character.
pub fn visible_tail(mut text: &str, fits: impl Fn(&str) -> bool) -> &str {
    while let Some(first) = text.chars().next() {
        if fits(text) {
            break;
        }
        text = &text[first.len_utf8()..];
    }
    text
}
