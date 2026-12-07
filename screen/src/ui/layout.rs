use macroquad::prelude::Rect;

/// The independent regions of the screen, computed from the current window size.
pub struct Layout {
    pub health: Rect,
    pub dungeon: Rect,
    pub status: Rect,
    pub inventory: Rect,
    pub input: Rect,
}

impl Layout {
    pub fn new(width: f32, height: f32) -> Self {
        let width = width.max(0.0);
        let height = height.max(0.0);
        let margin = (width.min(height) * 0.025).min(24.0);
        let gap = margin;
        let inner_width = (width - 2.0 * margin).max(0.0);
        let inner_height = (height - 2.0 * margin).max(0.0);
        let header_height = (inner_height * 0.14).min(82.0);
        let input_height = (inner_height * 0.16).min(80.0);
        let body_height = (inner_height - header_height - input_height - 2.0 * gap).max(0.0);
        let body_y = margin + header_height + gap;
        let (dungeon, status, inventory) = if inner_width >= 600.0 {
            let status_width = (inner_width * 0.27).min(280.0);
            let dungeon_width = (inner_width - status_width - gap).max(0.0);
            let status_height = (body_height * 0.55).min(status_width * 1.12);
            let inventory_y = body_y + status_height + gap;
            (
                Rect::new(margin, body_y, dungeon_width, body_height),
                Rect::new(
                    margin + dungeon_width + gap,
                    body_y,
                    status_width,
                    status_height,
                ),
                Rect::new(
                    margin + dungeon_width + gap,
                    inventory_y,
                    status_width,
                    (body_height - status_height - gap).max(0.0),
                ),
            )
        } else {
            let secondary_height = (body_height * 0.32).min(inner_width * 0.55);
            let dungeon_height = (body_height - secondary_height - gap).max(0.0);
            let status_height = (secondary_height - gap).max(0.0) * 0.55;
            let inventory_y = body_y + dungeon_height + gap + status_height + gap;
            (
                Rect::new(margin, body_y, inner_width, dungeon_height),
                Rect::new(
                    margin,
                    body_y + dungeon_height + gap,
                    inner_width,
                    status_height,
                ),
                Rect::new(
                    margin,
                    inventory_y,
                    inner_width,
                    (secondary_height - status_height - gap).max(0.0),
                ),
            )
        };
        Self {
            health: Rect::new(margin, margin, inner_width, header_height),
            dungeon,
            status,
            inventory,
            input: Rect::new(
                margin,
                margin + inner_height - input_height,
                inner_width,
                input_height,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_stay_separate_and_within_window() {
        for (width, height) in [(960.0, 720.0), (480.0, 800.0), (100.0, 100.0)] {
            let layout = Layout::new(width, height);
            let regions = [
                layout.health,
                layout.dungeon,
                layout.status,
                layout.inventory,
                layout.input,
            ];
            for (i, a) in regions.iter().enumerate() {
                assert!(a.x >= 0.0 && a.y >= 0.0 && a.x + a.w <= width && a.y + a.h <= height);
                for b in &regions[i + 1..] {
                    assert!(
                        a.x + a.w <= b.x
                            || b.x + b.w <= a.x
                            || a.y + a.h <= b.y
                            || b.y + b.h <= a.y
                    );
                }
            }
        }
    }
}
