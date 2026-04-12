// mod game;
mod textures;
mod player;

use ggez::{event, graphics, Context, GameResult};
use std::{env, path};
use ggez::graphics::Color;
use ggez::glam::{Vec2};
use ggez::input::keyboard::{KeyCode, KeyInput};
use crate::player::{InputState, Player};
use crate::textures::Animator;

struct GameState{
    player: Player,
}

struct Game {
    animator: Animator,
    state: GameState,
    input: InputState,
}
impl Game{
    fn new(ctx: &mut Context) -> GameResult<Game> {
        let state = GameState {
            player: Player::new(ctx, (50.0, 50.0), ),
        };

        // width, height = ctx.gfx.drawable_size();

        Ok(Game {
            animator: Animator::new(ctx),
            state,
            input: InputState::default(),
        })
    }
}

impl event::EventHandler for Game {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        const DESIRED_FPS: u32 = 60;
        while ctx.time.check_update_time(DESIRED_FPS) {
            let delta_time = 1.0 / DESIRED_FPS as f32;

            self.state.player.handle_input(&self.input, delta_time)?;
            self.state.player.update();
        }

        Ok(())
    }
    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, graphics::Color::from([0.1, 0.2, 0.3, 1.0]));

        // check this later:
        // let mut canvas = graphics::Canvas::from_screen_image(ctx, &mut self.screen, Color::BLACK);

        self.animator.draw(&mut canvas, std::slice::from_ref(&self.state.player));

        // self.state.player.draw(&mut canvas);

        canvas.draw(
            &graphics::Text::new("Hello world!"),
            graphics::DrawParam::from(Vec2::new(5.0, 5.0)).color(Color::WHITE),
        );

        canvas.finish(ctx)?;

        Ok(())
    }
    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        match input.keycode{
            Some(KeyCode::Escape) => {
                ctx.request_quit()
            }
            Some(KeyCode::Up) | Some(KeyCode::W) => {
                self.input.movement.y = -1.0;
            }
            Some(KeyCode::Down) | Some(KeyCode::S) => {
                self.input.movement.y = 1.0;
            }
            Some(KeyCode::Left) | Some(KeyCode::A) => {
                self.input.movement.x = -1.0;
            }
            Some(KeyCode::Right) | Some(KeyCode::D) => {
                self.input.movement.x = 1.0;
            }
            Some(KeyCode::Space) => {
                let pose = ctx.mouse.position();
                self.input.mouse_pose = Vec2::new(pose.x, pose.y);
            }

            _ => ()
        }
        Ok(())
    }
    fn key_up_event(&mut self, _ctx: &mut Context, input: KeyInput) -> GameResult { // it spams this function if held, check how to fix?
        // println!("Key pressed: {:?}", input);
        match input.keycode{
            Some(KeyCode::Up) | Some(KeyCode::W) | Some(KeyCode::Down) | Some(KeyCode::S) => {
                self.input.movement.y = 0.0;
            }
            Some(KeyCode::Left) | Some(KeyCode::A) | Some(KeyCode::Right) | Some(KeyCode::D) => {
                self.input.movement.x = 0.0;
            }
            _ => ()
        }
        Ok(())
    }
}

fn main() -> GameResult {
    let resource_dir = if let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR") {
        let mut path = path::PathBuf::from(manifest_dir);
        path.push("resources/");
        path
    } else {
        path::PathBuf::from("./resources/")
    };
    let cb = ggez::ContextBuilder::new("Game", "Me")
        .add_resource_path(resource_dir)
        .window_setup(ggez::conf::WindowSetup::default().title("Atelier's beginning"))
        .window_mode(ggez::conf::WindowMode::default()
                         .dimensions(1920.0, 1080.0)
                         .fullscreen_type(ggez::conf::FullscreenType::Desktop) // never set this to true
        );

    let (mut ctx, event_loop) = cb.build()?;

    let game = Game::new(&mut ctx)?;

    event::run(ctx, event_loop, game);
}