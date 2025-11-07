use sdl2::keyboard::Keycode;

pub struct Input {
    pub quit: bool,
    pub up: bool,
    pub down: bool,
}

impl Input {
    pub fn new() -> Self {
        Self {
            quit: false,
            up: false,
            down: false,
        }
    }

    pub fn handle_keydown(&mut self, code: &Keycode) {
        match code {
            &Keycode::ESCAPE => self.quit = true,
            &Keycode::UP => self.up = true,
            &Keycode::DOWN => self.down = true,
            _ => (),
        }
    }

    pub fn handle_keyup(&mut self, code: &Keycode) {
        match code {
            &Keycode::ESCAPE => self.quit = false,
            &Keycode::UP => self.up = false,
            &Keycode::DOWN => self.down = false,
            _ => (),
        }
    }
}
