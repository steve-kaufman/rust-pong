use crate::{
    context::Context, game_loop::GameLoop, input::Input, player::Player, renderer::Renderer,
};

mod context;
mod game_loop;
mod input;
mod player;
mod renderer;
mod ticker;

fn main() {
    let context = Context::new();

    let mut input = Input::new();
    let mut player = Player::new();
    let mut renderer = Renderer::new(context.init_canvas());

    let mut game_loop = GameLoop::new(context.event_pump());

    game_loop.run(&mut input, &mut player, &mut renderer);
}
