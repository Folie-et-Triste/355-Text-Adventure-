use super::theme;
use crate::{Cell, Grid};
use macroquad::prelude::*;

pub fn draw(grid: &Grid, area: Rect, title: &str, sprites: Option<&super::ScreenSprites>) {
    if area.w <= 0.0 || area.h <= 0.0 {
        return;
    }
    draw_rectangle(area.x, area.y, area.w, area.h, theme::PANEL);
    draw_rectangle_lines(area.x, area.y, area.w, area.h, 2.0, theme::BORDER);
    let pad = (area.w.min(area.h) * 0.06).clamp(2.0, 16.0);
    let font = (area.w.min(area.h) * 0.085).clamp(8.0, 22.0);
    draw_text(title, area.x + pad, area.y + pad + font, font, theme::TEXT);
    let rule_y = area.y + pad * 1.5 + font;
    draw_line(
        area.x + pad,
        rule_y,
        area.x + area.w - pad,
        rule_y,
        1.0,
        theme::BORDER,
    );
    let top = pad * 2.0 + font;
    let cell = ((area.w - 2.0 * pad) / grid.width() as f32)
        .min((area.h - top - pad) / grid.height() as f32)
        .max(0.0);
    let left = area.x + (area.w - cell * grid.width() as f32) / 2.0;
    let top = area.y + top + ((area.h - top - pad - cell * grid.height() as f32) / 2.0).max(0.0);
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let tile = grid.get(x, y).unwrap_or_default();
            let color = match tile {
                Cell::Unknown => theme::UNKNOWN,
                Cell::Explored => theme::EXPLORED,
                Cell::Wall => theme::WALL,
                Cell::Floor | Cell::Item | Cell::Exit | Cell::Player | Cell::Guard | Cell::PlayerAndGuard => theme::FLOOR,
            };
            let screen_x = left + x as f32 * cell;
            let screen_y = top + y as f32 * cell;
            draw_rectangle(screen_x, screen_y, cell, cell, color);
            if let Some(sprites) = sprites {
                let image = match tile {
                    Cell::Wall => Some((&sprites.walls, wall_sprite(), 0.0)),
                    Cell::Floor | Cell::Item | Cell::Exit | Cell::Player | Cell::Guard | Cell::PlayerAndGuard => {
                        Some((&sprites.floors, floor_sprite(), 0.0))
                    }
                    _ => None,
                };
                if let Some((texture, source, rotation)) = image {
                    draw_texture_ex(texture, screen_x, screen_y, WHITE, DrawTextureParams {
                        dest_size: Some(vec2(cell, cell)),
                        source: Some(source),
                        rotation,
                        ..Default::default()
                    });
                }
            }
            // Leave textured tiles seamless; the outline is useful only for the
            // flat-color fallback and unexplored cells.
            if sprites.is_none() || matches!(tile, Cell::Unknown | Cell::Explored) {
                draw_rectangle_lines(screen_x, screen_y, cell, cell, 1.0, theme::BORDER);
            }
            match tile {
                Cell::Player | Cell::PlayerAndGuard => {
                    if let Some(sprites) = sprites {
                        let shared = tile == Cell::PlayerAndGuard;
                        draw_texture_ex(
                            &sprites.knight,
                            screen_x + cell * if shared { 0.02 } else { 0.1 },
                            screen_y + cell * if shared { 0.24 } else { 0.04 },
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(if shared { vec2(cell * 0.48, cell * 0.7) } else { vec2(cell * 0.8, cell * 0.92) }),
                                source: Some(Rect::new(40.0, 45.0, 260.0, 310.0)),
                                ..Default::default()
                            },
                        );
                    } else {
                        draw_marker(screen_x, screen_y, cell, theme::PLAYER, "P");
                    }
                    if tile == Cell::PlayerAndGuard {
                        draw_guard(sprites, screen_x + cell * 0.48, screen_y + cell * 0.3, cell * 0.5);
                    }
                }
                Cell::Guard => draw_guard(sprites, screen_x, screen_y, cell),
                Cell::Item => draw_marker(screen_x, screen_y, cell, theme::ITEM, "I"),
                Cell::Exit => draw_marker(screen_x, screen_y, cell, theme::EXIT, "E"),
                _ => {}
            }
        }
    }
}

fn draw_guard(sprites: Option<&super::ScreenSprites>, x: f32, y: f32, cell: f32) {
    if let Some(sprites) = sprites {
        draw_texture_ex(&sprites.guard, x + cell * 0.05, y + cell * 0.2, WHITE, DrawTextureParams {
            dest_size: Some(vec2(cell * 0.9, cell * 0.62)),
            source: Some(Rect::new(15.0, 105.0, 320.0, 220.0)),
            ..Default::default()
        });
    } else {
        draw_marker(x, y, cell, theme::HEALTH, "G");
    }
}

// Use square crops throughout so tiles retain the same scale and never include
// the painted backdrop around decorative sprites on the sheets.
fn wall_sprite() -> Rect {
    Rect::new(2084.0, 80.0, 250.0, 250.0)
}

fn floor_sprite() -> Rect {
    Rect::new(25.0, 422.0, 296.0, 296.0)
}

fn draw_marker(x: f32, y: f32, cell: f32, color: Color, label: &str) {
    let center = vec2(x + cell / 2.0, y + cell / 2.0);
    let radius = cell * 0.25;
    draw_circle(center.x, center.y, radius + cell * 0.035, theme::PANEL);
    draw_circle(center.x, center.y, radius, color);
    let size = cell * 0.32;
    let text = measure_text(label, None, size.max(1.0) as u16, 1.0);
    draw_text(label, center.x - text.width / 2.0, center.y + text.height / 2.0, size, theme::PANEL);
}
