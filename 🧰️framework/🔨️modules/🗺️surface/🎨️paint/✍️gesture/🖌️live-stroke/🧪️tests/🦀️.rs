//! 🧪️ The live tiles composited over a layer equal the released stroke, on the rows the React preview shares.
use super::*;
use image::Pixel;
use semio_framework_pixels::{editing::{paint_stroke_in_place,PixelBrush,PixelOperation},RasterImage as Pixels};

fn fixture()->serde_json::Value{serde_json::from_str(include_str!("../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🖌️live-stroke/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}

#[test]
fn the_tiles_composited_over_the_layer_equal_the_released_brush(){
    let fixture=fixture();
    let (width,height,clear)=(fixture["image"]["width"].as_u64().unwrap() as u32,fixture["image"]["height"].as_u64().unwrap() as u32,fixture["image"]["clearColumns"].as_u64().unwrap() as u32);
    let layer:Vec<u8>=(0..height).flat_map(|y|(0..width).flat_map(move |x|if x<clear{[0;4]}else{[(x*5) as u8,(y*7) as u8,(255-x*3) as u8,255]})).collect();
    let path:Vec<[f64;2]>=fixture["path"].as_array().unwrap().iter().map(|point|[point[0].as_f64().unwrap(),point[1].as_f64().unwrap()]).collect();
    for row in fixture["cases"].as_array().unwrap(){
        if row["tool"]!="brush"||row["selected"]==true{continue;}
        let (size,hardness,opacity)=(row["size"].as_f64().unwrap(),row["hardness"].as_f64().unwrap(),row["opacity"].as_f64().unwrap());
        let color:[u8;3]=std::array::from_fn(|channel|row["color"][channel].as_u64().unwrap() as u8);
        let mut released=Pixels{width,height,pixels:layer.clone()};
        let brush=PixelBrush{pen:None,points:path.clone(),size,opacity,hardness,color:[color[0],color[1],color[2],255],erase:false};
        paint_stroke_in_place(&mut released,&PixelOperation::Stroke(brush),None).unwrap();
        let mut live=LiveStroke::new((width,height),size,hardness,opacity,LiveInk::Color(color),None);
        for point in &path{live.extend(*point);}
        let mut shown=image::RgbaImage::from_raw(width,height,layer.clone()).unwrap();
        for (&(column,line),tile) in &live.tiles{
            for y in 0..LIVE_TILE.min(height){for x in 0..LIVE_TILE.min(width){
                let at=((y*LIVE_TILE+x)*4) as usize;let pixel=&tile.pixels[at..at+4];
                shown.get_pixel_mut(column*LIVE_TILE+x,line*LIVE_TILE+y).blend(&image::Rgba([pixel[0],pixel[1],pixel[2],pixel[3]]));
            }}
        }
        let worst=shown.as_raw().iter().zip(&released.pixels).map(|(a,b)|a.abs_diff(*b)).max().unwrap();
        assert!(worst<=1,"{}: {worst}",row["name"]);
    }
}
