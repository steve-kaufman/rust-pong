use crate::{context::WIN_HEIGHT, input::Input, renderer::UNIT};

const SPEED: f32 = 100.;
const WIN_HEIGHT_UNITS: f32 = WIN_HEIGHT as f32 / UNIT as f32;

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Player {
    pub fn new() -> Self {
        Self {
            x: 4.,
            y: 0.,
            w: 2.,
            h: 8.,
        }
    }

    pub fn update(&mut self, dt: f32, input: &Input) {
        if input.up {
            self.y -= SPEED * dt;
        }
        if input.down {
            self.y += SPEED * dt;
        }
        if self.y < 0. {
            self.y = 0.
        }
        if (self.y + self.h) > WIN_HEIGHT_UNITS {
            self.y = WIN_HEIGHT_UNITS - self.h
        }
    }
}
