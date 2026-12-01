use super::theme;
use macroquad::prelude::*;

/// Read all text events for this frame and return a command on Enter.
pub fn poll(input: &mut String) -> Option<String> {
    while let Some(character) = get_char_pressed() {
        if !character.is_control() {
            input.push(character);
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        input.pop();
    }
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
        return submit(input);
    }
    None
}

fn submit(input: &mut String) -> Option<String> {
    let text = std::mem::take(input);
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

pub fn draw(input: &str, area: Rect) {
    if area.w <= 0.0 || area.h <= 0.0 {
        return;
    }
    draw_rectangle(area.x, area.y, area.w, area.h, theme::PANEL);
    draw_rectangle_lines(area.x, area.y, area.w, area.h, 2.0, theme::BORDER);
    let pad = (area.h * 0.2).clamp(2.0, 12.0);
    let font = (area.h * 0.5).clamp(8.0, 40.0);
    let available = (area.w - 2.0 * pad).max(0.0);
    if input.is_empty()
        && measure_text("> Enter a command...", None, font as u16, 1.0).width <= available
    {
        draw_text(
            "> Enter a command...",
            area.x + pad,
            area.y + (area.h + font) / 2.0,
            font,
            theme::MUTED,
        );
        return;
    }
    let mut visible = input;
    while !visible.is_empty()
        && measure_text(&format!("> {visible}_"), None, font as u16, 1.0).width > available
    {
        visible = &visible[visible.chars().next().unwrap().len_utf8()..];
    }
    draw_text(
        &format!("> {visible}_"),
        area.x + pad,
        area.y + (area.h + font) / 2.0,
        font,
        theme::TEXT,
    );
}

#[cfg(test)]
mod tests {
    use super::submit;

    #[test]
    fn submission_trims_and_clears_input() {
        let mut input = String::from("  go north  ");
        assert_eq!(submit(&mut input).as_deref(), Some("go north"));
        assert!(input.is_empty());
    }

    #[test]
    fn blank_submission_is_ignored_and_cleared() {
        let mut input = String::from("  ");
        assert_eq!(submit(&mut input), None);
        assert!(input.is_empty());
    }
}
