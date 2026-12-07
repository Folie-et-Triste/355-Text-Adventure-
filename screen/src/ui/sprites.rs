use macroquad::prelude::*;

/// Textures used to render the screen. Create after the window is initialized.
pub struct ScreenSprites {
    pub(super) walls: Texture2D,
    pub(super) floors: Texture2D,
    pub(super) knight: Texture2D,
    pub(super) guard: Texture2D,
}

impl ScreenSprites {
    pub fn new() -> Self {
        let walls = Texture2D::from_file_with_format(
            include_bytes!("../sprites/walls.png"),
            Some(ImageFormat::Png),
        );
        walls.set_filter(FilterMode::Nearest);
        let floors = Texture2D::from_file_with_format(
            include_bytes!("../sprites/tiles.png"),
            Some(ImageFormat::Png),
        );
        floors.set_filter(FilterMode::Nearest);
        let mut knight_image = Image::from_file_with_format(
            include_bytes!("../sprites/knight.png"),
            Some(ImageFormat::Png),
        ).expect("embedded knight sprite must be a valid PNG");
        clear_sprite_background(&mut knight_image, 40, 45, 260, 310);
        let knight = Texture2D::from_image(&knight_image);
        knight.set_filter(FilterMode::Nearest);
        let mut guard_image = Image::from_file_with_format(
            include_bytes!("../sprites/guard.png"),
            Some(ImageFormat::Png),
        ).expect("embedded guard sprite must be a valid PNG");
        clear_sprite_background(&mut guard_image, 15, 105, 320, 220);
        let guard = Texture2D::from_image(&guard_image);
        guard.set_filter(FilterMode::Nearest);
        Self { walls, floors, knight, guard }
    }
}

// The supplied sheet has a painted, opaque backdrop. Flood-fill the backdrop
// around the first idle pose, stopping at the knight's dark outline.
fn clear_sprite_background(image: &mut Image, origin_x: u32, origin_y: u32, width: u32, height: u32) {
    let mut visited = vec![false; (width * height) as usize];
    let mut pending = Vec::new();
    for x in 0..width {
        pending.push((x, 0));
        pending.push((x, height - 1));
    }
    for y in 0..height {
        pending.push((0, y));
        pending.push((width - 1, y));
    }
    while let Some((x, y)) = pending.pop() {
        let index = (y * width + x) as usize;
        if visited[index] { continue; }
        visited[index] = true;
        let pixel = image.get_pixel(origin_x + x, origin_y + y);
        if pixel.r.min(pixel.g).min(pixel.b) < 0.22 || pixel.r < pixel.b * 0.95 {
            continue;
        }
        image.set_pixel(origin_x + x, origin_y + y, Color::new(pixel.r, pixel.g, pixel.b, 0.0));
        if x > 0 { pending.push((x - 1, y)); }
        if x + 1 < width { pending.push((x + 1, y)); }
        if y > 0 { pending.push((x, y - 1)); }
        if y + 1 < height { pending.push((x, y + 1)); }
    }
}

impl Default for ScreenSprites {
    fn default() -> Self {
        Self::new()
    }
}
