#[derive(Default)] pub struct RasterImage { pub width:u32,pub height:u32,pub pixels:Vec<u8> }
impl RasterImage { pub fn new(width:u32,height:u32)->Self { Self { width,height,pixels:vec![0;(width as usize)*(height as usize)*4] } } }
#[path="../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🦀️.rs"] mod orientation;
pub use orientation::{encoded_orientation,tiff_orientation,Orientation};
#[path="../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧼️metadata/🦀️.rs"] mod metadata;
fn main() { for line in std::io::stdin().lines() { let line=line.unwrap(); let source=(0..line.len()).step_by(2).map(|i|u8::from_str_radix(&line[i..i+2],16).unwrap()).collect::<Vec<_>>(); let mut job=metadata::MetadataRemovalJob::new(&source); while !job.advance(1) {} let image=job.result().unwrap(); let bytes=image.bytes(); assert_eq!(bytes,metadata::remove_image_metadata(&source)); let mut copy=vec![0;bytes.len()]; assert_eq!(image.read(0,&mut copy),bytes.len()); assert_eq!(copy,bytes); for b in bytes { print!("{b:02x}"); } println!(); } }
use std::io::BufRead;
