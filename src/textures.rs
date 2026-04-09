use ggez::graphics::{Image, Rect};
use ggez::Context;
use std::collections::HashMap;
use std::io::BufReader;
use ggez::filesystem::File;
use serde_json::{Value};
use anyhow::{anyhow, Result};

pub struct SpriteSheet{
    // 1. We keep the actual image file (the source)
    pub sprite_sheet_image: Image,
    // 2. We store where each sprite is located using a Map
    // Key = Name of the sprite (String)
    // Value = The Source Rectangle (Top-Left X, Top-Left Y, Width, Height)
    static_sprites: HashMap<String, Rect>,
    animations: HashMap<String, Animation> // for sprites with multiple options such as walking,
}

struct Animation{
    fps: Option<f32>,
    frames: Vec<Rect>,
}

impl SpriteSheet {
    /*
    Initializes the spritesheet.
    Gets context and name and creates an image of SpriteSheets/Image.png
     */
    pub(crate) fn new(ctx: &mut Context, name: &str) -> SpriteSheet {
        // Load the sprite sheet image
        let sprite_sheet_path = format!("/SpriteSheets/{}.png", name);
        let sprite_sheet_config_path = format!("/SpriteSheets/{}.json", name);

        let sprite_sheet_image = Image::from_path(ctx, sprite_sheet_path).expect("Failed to load image");
        println!("Image loaded: {} size: ({},{})", name, sprite_sheet_image.width(), sprite_sheet_image.height());

        let file = ctx.fs.open(sprite_sheet_config_path).expect("Failed to open image config");

        // Create a HashMap to store the sprite locations
        let mut static_sprites = HashMap::new();
        let mut animations = HashMap::new();


        SpriteSheet::load_sheet_config(
            file,
            (320.0, 512.0),
            &mut static_sprites,
            &mut animations
        ).expect("Invalid sprite config file");

        SpriteSheet {
            sprite_sheet_image,
            static_sprites,
            animations
        }
    }

    fn load_sheet_config(
        config_file: File,
        image_size: (f32, f32),
        static_sprites: &mut HashMap<String, Rect>,
        animations: &mut HashMap<String, Animation>
    ) -> Result<()> {
        let reader = BufReader::new(config_file);

        let config: Value = serde_json::from_reader(reader)?;

        if let Some(animations_data) = config["animations"].as_array() {
            for animation_data in animations_data {
                let name = animation_data["name"].as_str().ok_or_else(|| anyhow!("Failed to get animation name"))?;
                let fps = animation_data.get("fps")
                    .and_then(|v| v.as_f64())
                    .map(|v| v as f32);
                let frames = animation_data["frames"].as_array().ok_or_else(|| anyhow!("Failed to get frames"))?;
                let mut rects: Vec<Rect> = Vec::new();
                for frame_data in frames {
                    let rect = Rect{ // uses relative size(0.5 is middle) so need to divide by size
                        x: frame_data["x"].as_f64().unwrap() as f32 / image_size.0,
                        y: frame_data["y"].as_f64().unwrap() as f32 / image_size.1,
                        w: frame_data["w"].as_f64().unwrap() as f32 / image_size.0,
                        h: frame_data["h"].as_f64().unwrap() as f32 / image_size.1
                    };
                    rects.push(rect.clone());
                }
                animations.insert(
                    name.to_string(),
                    Animation {
                        fps,
                        frames: rects
                    }
                );
            }
        }
        Ok(())
    }

    pub fn get_static_sprite(&self, name: &str) -> Option<&Rect> {
        self.static_sprites.get(name)
    }

    pub fn get_animation_frame(&self, name: &str, index: u8) -> Option<&Rect> {
        if let Some(anim) = self.animations.get(name) {
            if index >= anim.frames.len() as u8 {
                None
            }else{
                Some(anim.frames.get(index as usize).unwrap())
            }
        }else {
            None
        }
    }
}