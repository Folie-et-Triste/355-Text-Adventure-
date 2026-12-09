use macroquad::prelude::*;

use super::{DESIGN_HEIGHT, DESIGN_WIDTH};

/// Maps design coordinates to the window without magnifying rasterized glyphs.
pub(super) struct Canvas<'a> {
    font: &'a Font,
    scale: f32,
    origin: Vec2,
    dpi: f32,
}

impl<'a> Canvas<'a> {
    pub fn fit(font: &'a Font) -> Option<Self> {
        let window = vec2(screen_width(), screen_height());
        let design = vec2(DESIGN_WIDTH as f32, DESIGN_HEIGHT as f32);
        let scale = (window.x / design.x).min(window.y / design.y);
        if scale <= 0.0 {
            return None;
        }
        Some(Self {
            font,
            scale,
            origin: (window - design * scale) * 0.5,
            dpi: screen_dpi_scale(),
        })
    }

    fn pixel(&self, value: f32) -> f32 {
        (value * self.dpi).round() / self.dpi
    }

    fn font_size(&self, size: f32) -> u16 {
        (size * self.scale).round().max(1.0) as u16
    }

    pub fn text(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        draw_text_ex(
            text,
            self.pixel(self.origin.x + x * self.scale),
            self.pixel(self.origin.y + y * self.scale),
            TextParams {
                font: Some(self.font),
                font_size: self.font_size(size),
                color,
                ..Default::default()
            },
        );
    }

    pub fn text_width(&self, text: &str, size: f32) -> f32 {
        measure_text(text, Some(self.font), self.font_size(size), 1.0).width / self.scale
    }

    fn rect(&self, x: f32, y: f32, width: f32, height: f32) -> Rect {
        let left = self.pixel(self.origin.x + x * self.scale);
        let top = self.pixel(self.origin.y + y * self.scale);
        let right = self.pixel(self.origin.x + (x + width) * self.scale);
        let bottom = self.pixel(self.origin.y + (y + height) * self.scale);
        Rect::new(left, top, right - left, bottom - top)
    }

    pub fn rule(&self, x: f32, y: f32, width: f32, height: f32, color: Color) {
        let rect = self.rect(x, y, width, height);
        let pixel = 1.0 / self.dpi;
        draw_rectangle(rect.x, rect.y, rect.w.max(pixel), rect.h.max(pixel), color);
    }

    pub fn panel(&self, bounds: Rect, fill: Color, border: Color) {
        let rect = self.rect(bounds.x, bounds.y, bounds.w, bounds.h);
        let stroke = self.pixel(self.scale).max(1.0 / self.dpi);
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, border);
        if rect.w > stroke * 2.0 && rect.h > stroke * 2.0 {
            draw_rectangle(
                rect.x + stroke,
                rect.y + stroke,
                rect.w - stroke * 2.0,
                rect.h - stroke * 2.0,
                fill,
            );
        }
    }
}
