use crate::textures::SpriteSheet;
use ggez::glam::Vec2;
use ggez::graphics::Canvas;
use ggez::input::keyboard::KeyCode;
use ggez::{graphics, Context, GameResult};

pub struct InputState{
    pub movement: Vec2, // which direction do we want to go
    pub mouse_pose: Vec2,
}
impl Default for InputState {
    fn default() -> Self {
        InputState{ movement: Vec2::new(0.0, 0.0), mouse_pose: Vec2::new(0.0, 0.0)}
    }
}

struct AnimationData {
    flipped: bool,
    current_animation: String
}

pub struct Player{
    pub position: Vec2,
    speed: Vec2,
    angle: f32,
    sprite_sheet: SpriteSheet,
    animation_data: AnimationData
}

impl Player{
    pub fn new(ctx: &mut Context, position: (f32, f32)) -> Player{
        Player{
            position: Vec2::new(position.0, position.1),
            speed: Vec2::new(0.0, 0.0),
            angle: 0.0,
            sprite_sheet: SpriteSheet::new(ctx, "Ani"),
            animation_data: AnimationData{
                flipped: false,
                current_animation: "Idle".to_string()
            }
        }
    }

    pub fn update(&mut self){
        self.position = self.position + self.speed;
        if self.speed.x.abs() < 1.0 {
            self.speed.x = 0.0;
        }
        if self.speed.y.abs() < 1.0 {
            self.speed.y = 0.0;
        }
        if self.speed.x < 0.0{
            self.animation_data.flipped = true;
        }
        if self.speed.x > 1.0{ // else include 0 so if front_left vs front_right
            self.animation_data.flipped = false;
        }
        if self.speed.length() > 5.0{
            self.animation_data.current_animation = "Run".to_string();
        }
        else{
            self.animation_data.current_animation = "Idle".to_string();
        }
        self.speed /= 1.05;

        if self.position.x < 0.0 {
            self.position.x = 0.0;
        }
        if self.position.x > 1920.0{
            self.position.x = 1920.0;
            // println!("Pose: {}", self.position.x)
        }
        if self.position.y < 0.0{
            self.position.y = 0.0;
        }
        if self.position.y > 1080.0{
            self.position.y = 1080.0;
        }
    }

    pub fn draw(&mut self, canvas: &mut Canvas){
        // currently uses index, todo: make the animation handle most of the draw logic.
        // not exactly sure how to do it but probably to change the get_animation_frame somehow or remove it and use a draw_animation something?
        let image_index: u8;
        if self.animation_data.current_animation == "Idle"{
            image_index = (self.angle.abs() / (3.15 / 10.0)).floor() as u8
        }
        else{
            image_index = 0;
        }

        let mut effect = Vec2::new(1.0, 1.0);
        // default is 1(facing_right) so no need to handle that
        if self.animation_data.current_animation == "Idle"{
            if self.angle.is_sign_negative(){
                effect.x = -1.0;
            }
        }else if self.animation_data.flipped{
            effect.x = -1.0;
        }
        if self.speed.x.abs() > 1.0{
            effect.y *= (1.0 - self.speed.x.abs() / 20.0).max(0.5) // squishes the player to make it feel like it has motion
        }


        if let Some(source_rect) = self.sprite_sheet.get_animation_frame(&self.animation_data.current_animation, image_index){
            let dest_rect = graphics::Rect::new(
                self.position.x,
                self.position.y,
                1.0,
                1.0
            );

            canvas.draw(&self.sprite_sheet.sprite_sheet_image,
                        graphics::DrawParam::new()
                            .src(*source_rect)
                            .dest_rect(dest_rect)
                            // .rotation(rotation_rads)
                            .offset(Vec2::new(0.5, 0.5))
                            .scale(effect)
            )
        }
    }

    pub fn handle_input(&mut self, input: &InputState, delta_time: f32) -> GameResult{
        // example had "input" struct with xaxis, yaxis, and shoot, And keydown set them to 1 or -1 and keyup reset them to 0.
        // also match input.event.logical_key then Key::Named(NamedKey::ArrowLeft){} or Key::Character(c).
        if input.movement.x != 0.0{
            self.speed.x = input.movement.x * 20.0;
        }
        if input.movement.y != 0.0{
            self.speed.y = input.movement.y * 20.0;
        }
        let dx = input.mouse_pose.x - self.position.x;
        let dy = input.mouse_pose.y - self.position.y;

        let angle_rad = dx.atan2(dy);
        self.angle = angle_rad;

        Ok(())
    }
}