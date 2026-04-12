use crate::textures::{SheetImages, SpriteEntity};
use ggez::glam::Vec2;
use ggez::graphics::Rect;
use ggez::{Context, GameResult};

pub struct InputState{
    pub movement: Vec2, // which direction do we want to go
    pub mouse_pose: Vec2,
}
impl Default for InputState {
    fn default() -> Self {
        InputState{ movement: Vec2::new(0.0, 0.0), mouse_pose: Vec2::new(0.0, 0.0)}
    }
}

#[derive(PartialEq, Eq)] // telling the compiler to try and implement == yourself
enum PlayerAnimationTypes{
    Idle,
    Running,
}

struct AnimationData {
    flipped: bool,
    current_animation: PlayerAnimationTypes
}

pub struct Player{
    pub position: Vec2,
    speed: Vec2,
    angle: f32,
    animation_data: AnimationData
}


impl Player{
    pub fn new(_ctx: &mut Context, initial_position: (f32, f32)) -> Player{
        Player{
            position: Vec2::new(initial_position.0, initial_position.1),
            speed: Vec2::new(0.0, 0.0),
            angle: 0.0,
            animation_data: AnimationData{
                flipped: false,
                current_animation: PlayerAnimationTypes::Idle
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
            self.animation_data.current_animation = PlayerAnimationTypes::Running
        }
        else{
            self.animation_data.current_animation = PlayerAnimationTypes::Idle;
        }
        self.speed /= 1.05;

        if self.position.x < 0.0 {
            self.position.x = 0.0;
        }
        if self.position.x > 1920.0{
            self.position.x = 1920.0;
        }
        if self.position.y < 0.0{
            self.position.y = 0.0;
        }
        if self.position.y > 1080.0{
            self.position.y = 1080.0;
        }
    }

    pub fn handle_input(&mut self, input: &InputState, _delta_time: f32) -> GameResult{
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

impl SpriteEntity for Player{
    fn get_sheet_image() -> SheetImages {
        SheetImages::Player
    }

    fn get_rects(&self) -> [Rect; 2] {
        let image_index: u8;
        if self.animation_data.current_animation == PlayerAnimationTypes::Idle{
            image_index = 5 + (self.angle.abs() / (3.15 / 10.0)).floor() as u8
        }
        else{ // running
            image_index = 0;
        }

        let mut effect = Vec2::new(1.0, 1.0);
        // default is 1(facing_right) so no need to handle that
        if self.animation_data.current_animation == PlayerAnimationTypes::Idle{
            if self.angle.is_sign_negative(){
                effect.x = -1.0; // making the output rect have negative width flips the image.
            }
        }else if self.animation_data.flipped{
            effect.x = -1.0;
        }
        if self.speed.x.abs() > 1.0{
            effect.y *= (1.0 - self.speed.x.abs() / 20.0).max(0.5) // squishes the player to make it feel like it has motion
        }

        // Better way is to read the values from a config file but seeing as the data of the rectangles here are uniform(x+64*n, y+64*n, 64, 64)
        // and the run/walk are simply rows 0 and 2,3 I'm fine with hardcoding it for now.
        let mut source_rect = Rect::new(0.0, 0.0, 64.0, 64.0);
        if image_index < 5 { // running frames:
            source_rect.x = 64.0 * image_index as f32;
            source_rect.y = 0.0;
        }
        else{
            source_rect.x = 64.0 * (image_index % 5) as f32; // 5 columns per row so % would divide the lines nicely.
            source_rect.y = 128.0 + (image_index > 9) as i32 as f32 * 64.0; // bool converts to 1 then converts to 1.0
        }

        // The source rect is in texture coordinates(from 0.1) so we need to divide the x values by image width and y values by image height.
        source_rect.x /= 320.0;
        source_rect.y /= 512.0;
        source_rect.w /= 320.0;
        source_rect.h /= 512.0;
        [
            source_rect,
            Rect::new(self.position.x, self.position.y, effect.x, effect.y),
        ]
    }
}
