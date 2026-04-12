use ggez::glam::Vec2;
use ggez::graphics::{Canvas, DrawParam, Image, Rect};
use ggez::Context;
use std::collections::HashMap;

#[derive(PartialEq, Eq, Hash)]
pub enum SheetImages {
    Player,
    BackgroundObjects
}

pub trait SpriteEntity{
    fn get_sheet_image() -> SheetImages; // Which image is it?
    /*
    If needed later we can make a RenderData instead of returning the rects but for now it's fine.
    fn get_render_data(&self) -> &RenderData;
     */
    fn get_rects(&self) -> [Rect; 2]; // Source rect, Dest Rect
}

pub struct Animator{ // later break this off to be the camera.
    sprite_sheets: HashMap<SheetImages, Image>,
}

impl Animator {
    pub fn new(ctx: &mut Context) -> Self {
        let mut sprite_sheets = HashMap::new();
        sprite_sheets.insert(SheetImages::Player, Image::from_path(ctx, "/SpriteSheets/Ani.png").expect("Failed to load image"));
        // add more sheets as needed

        Animator{
            sprite_sheets,
        }
    }
    pub fn draw<T: SpriteEntity>(&mut self, canvas: &mut Canvas, sprites: &[T]){
        let sprite_sheet = T::get_sheet_image();
        let sprite_image = self.sprite_sheets.get(&sprite_sheet)
            .expect("Sprite sheet missing");

        for sprite in sprites {
            let rects = sprite.get_rects();

            canvas.draw(
                sprite_image,
                DrawParam::default()
                    .src(rects[0])
                    .dest_rect(rects[1])
                    .offset(Vec2::new(0.5, 0.5))
            );
        }

    }
}


// pub struct SpriteSheet{
//     pub sprite_sheet_image: Image,
//     sprites_config: Value, // might be better to keep it as serde Value
// }

// impl SpriteSheet {
//     /*
//     Initializes the spritesheet.
//     Gets context and name and creates an image of SpriteSheets/Image.png
//      */
//     pub(crate) fn new(ctx: &mut Context, name: &str) -> SpriteSheet {
//         // Load the sprite sheet image
//         let sprite_sheet_path = format!("/SpriteSheets/{}.png", name);
//         let sprite_sheet_config_path = format!("/SpriteSheets/{}.json", name);
//
//         let sprite_sheet_image = Image::from_path(ctx, sprite_sheet_path).expect("Failed to load image");
//         println!("Image loaded: {} size: ({},{})", name, sprite_sheet_image.width(), sprite_sheet_image.height());
//
//         let file = ctx.fs.open(sprite_sheet_config_path).expect("Failed to open image config");
//         let reader = BufReader::new(file);
//
//         let json_data = serde_json::from_reader(reader).expect("Failed to parse image config");
//
//         SpriteSheet {
//             sprite_sheet_image,
//             sprites_config: json_data,
//         }
//     }
//
//     // fn load_sheet_config(
//     //     config_file: File,
//     //     image_size: (u32, u32),
//     // ) -> Result<()> {
//     //     let image_size = (image_size.0 as f32, image_size.1 as f32); // makes sense to load them as unsigned numbers, but easy to use said numbers as float
//     //     let reader = BufReader::new(config_file);
//     //
//     //     let config: Value = serde_json::from_reader(reader)?;
//     //
//     //     if let Some(animations_data) = config["animations"].as_array() {
//     //         for animation_data in animations_data {
//     //             let name = animation_data["name"].as_str().ok_or_else(|| anyhow!("Failed to get animation name"))?;
//     //             let fps = animation_data.get("fps")
//     //                 .and_then(|v| v.as_f64())
//     //                 .map(|v| v as f32);
//     //             let frames = animation_data["frames"].as_array().ok_or_else(|| anyhow!("Failed to get frames"))?;
//     //             let mut rects: Vec<Rect> = Vec::new();
//     //             for frame_data in frames {
//     //                 let rect = Rect{ // uses relative size(0.5 is middle) so need to divide by size
//     //                     x: frame_data["x"].as_f64().unwrap() as f32 / image_size.0,
//     //                     y: frame_data["y"].as_f64().unwrap() as f32 / image_size.1,
//     //                     w: frame_data["w"].as_f64().unwrap() as f32 / image_size.0,
//     //                     h: frame_data["h"].as_f64().unwrap() as f32 / image_size.1
//     //                 };
//     //                 rects.push(rect.clone());
//     //             }
//     //             animations.insert(
//     //                 name.to_string(),
//     //                 Animation {
//     //                     fps,
//     //                     frames: rects
//     //                 }
//     //             );
//     //         }
//     //     }
//     //     Ok(())
//     // }
// }