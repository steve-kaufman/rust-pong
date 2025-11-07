use std::time::Duration;

use sdl2::{EventPump, event::Event};

use crate::{input::Input, player::Player, renderer::Renderer, ticker::Ticker};

const FRAMERATE: u32 = 1_000_000_000u32 / 100;

pub struct GameLoop {
    event_pump: EventPump,
    ticker: Ticker,
}

impl GameLoop {
    pub fn new(event_pump: EventPump) -> Self {
        Self {
            event_pump,
            ticker: Ticker::new(),
        }
    }

    pub fn run(&mut self, input: &mut Input, player: &mut Player, renderer: &mut Renderer) {
        'running: loop {
            for event in self.event_pump.poll_iter() {
                match event {
                    Event::Quit { .. } => break 'running,
                    Event::KeyDown {
                        keycode: Some(keycode),
                        ..
                    } => input.handle_keydown(&keycode),
                    Event::KeyUp {
                        keycode: Some(keycode),
                        ..
                    } => input.handle_keyup(&keycode),
                    _ => (),
                }
            }

            if input.quit {
                break 'running;
            }

            let dt = self.ticker.tick();

            player.update(dt, &input);

            renderer.render(player);

            std::thread::sleep(Duration::new(0, FRAMERATE));
        }
    }
}
