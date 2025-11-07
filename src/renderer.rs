use sdl2::{pixels::Color, rect::Rect, render::WindowCanvas};

use crate::player::Player;

pub const UNIT: f32 = 8.;

pub struct Renderer {
    pub canvas: WindowCanvas,
}

impl Renderer {
    pub fn new(mut canvas: WindowCanvas) -> Self {
        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();
        canvas.present();
        Self { canvas }
    }

    pub fn render(&mut self, player: &Player) {
        self.canvas.set_draw_color(Color::RGB(0, 0, 0));
        self.canvas.clear();
        self.canvas.set_draw_color(Color::RGB(255, 255, 255));
        self.canvas
            .fill_rect(Rect::new(
                (player.x * UNIT) as i32,
                (player.y * UNIT) as i32,
                (player.w * UNIT) as u32,
                (player.h * UNIT) as u32,
            ))
            .unwrap();
        self.canvas.present();
    }
}
