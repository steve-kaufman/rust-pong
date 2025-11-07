use std::time::Instant;

#[derive(Debug)]
pub struct Ticker {
    last_time: Instant,
}

impl Ticker {
    pub fn new() -> Self {
        Self {
            last_time: Instant::now(),
        }
    }

    pub fn tick(&mut self) -> f32 {
        let now = Instant::now();
        let dt = now.duration_since(self.last_time.clone());
        self.last_time = now;
        (dt.as_millis() as f32) / 1000.
    }
}
