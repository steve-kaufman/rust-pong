use sdl2::{EventPump, Sdl, VideoSubsystem, render::WindowCanvas};

pub const WIN_WIDTH: u32 = 1200;
pub const WIN_HEIGHT: u32 = 800;

pub struct Context {
    pub sdl_context: Sdl,
    pub video_subsystem: VideoSubsystem,
}

impl Context {
    pub fn new() -> Self {
        let sdl_context = sdl2::init().unwrap();
        let video_subsystem = sdl_context.video().unwrap();
        Self {
            sdl_context,
            video_subsystem,
        }
    }

    pub fn init_canvas(&self) -> WindowCanvas {
        let window = self
            .video_subsystem
            .window("Rust Pong", WIN_WIDTH, WIN_HEIGHT)
            .position_centered()
            .build()
            .unwrap();

        window.into_canvas().build().unwrap()
    }

    pub fn event_pump(&self) -> EventPump {
        self.sdl_context.event_pump().unwrap()
    }
}
