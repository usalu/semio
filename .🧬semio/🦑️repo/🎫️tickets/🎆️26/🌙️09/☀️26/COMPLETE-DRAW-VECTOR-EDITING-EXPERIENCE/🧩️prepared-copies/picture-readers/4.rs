//! 🖼️ The pictures of a scene: the original file behind a decoded raster, and the rasters shared by content and decoded size.
use semio_framework_pixels::{Orientation,PagedRaster};
use semio_s_artifact_draw_drawing_model::{picture_pixels::{self,PictureFault},DrawingImageAsset};
use std::sync::{Arc,Mutex,PoisonError};

/// 🧮️ Decoded rasters kept across preparations, in bytes.
pub const PICTURE_RASTER_CACHE_BYTES:usize=100_663_296;
/// 🖥️ The longest side a screen plan decodes.
pub const SCREEN_PICTURE_SIDE:u32=2048;

/// 🗂️ What a writer needs besides the decoded pixels: the upright authored size and the file as imported.
#[derive(Debug)]
pub struct ScenePicture{pub width:u32,pub height:u32,pub media_type:&'static str,pub orientation:Orientation,pub bytes:Arc<[u8]>}
impl ScenePicture{
 /// 🔎️ Reads the header of the asset's original, which must state the authored size, and shares its bytes.
 pub fn of(asset:&DrawingImageAsset)->Result<Arc<Self>,PictureFault>{let bytes=picture_pixels::original(asset);let info=picture_pixels::probe(&bytes)?;if[info.width,info.height]!=[asset.width,asset.height]{return Err(PictureFault::Unreadable);}Ok(Arc::new(Self{width:asset.width,height:asset.height,media_type:info.media_type,orientation:info.orientation,bytes}))}
 /// 📐️ The matrix that shows the stored file upright inside the unit square, y down.
 pub fn upright(&self)->Option<[f64;6]>{match self.orientation{
  Orientation::NoTransforms=>None,
  Orientation::FlipHorizontal=>Some([-1.0,0.0,0.0,1.0,1.0,0.0]),
  Orientation::Rotate180=>Some([-1.0,0.0,0.0,-1.0,1.0,1.0]),
  Orientation::FlipVertical=>Some([1.0,0.0,0.0,-1.0,0.0,1.0]),
  Orientation::Rotate90FlipHorizontal=>Some([0.0,1.0,1.0,0.0,0.0,0.0]),
  Orientation::Rotate90=>Some([0.0,1.0,-1.0,0.0,1.0,0.0]),
  Orientation::Rotate270FlipHorizontal=>Some([0.0,-1.0,-1.0,0.0,1.0,1.0]),
  Orientation::Rotate270=>Some([0.0,-1.0,1.0,0.0,0.0,1.0]),
 }}
 /// 🗜️ The colour channels of a JPEG that a page description can take as it is: grey or colour from the file's frame header.
 pub fn dct_components(&self)->Option<u8>{if self.media_type!="image/jpeg"{return None;}jpeg_frame_components(&self.bytes).filter(|count|matches!(count,1|3))}
 /// 📏️ The size of the file's own rows and columns, before the orientation turns it.
 pub fn stored_size(&self)->[u32;2]{match self.orientation{Orientation::Rotate90|Orientation::Rotate270|Orientation::Rotate90FlipHorizontal|Orientation::Rotate270FlipHorizontal=>[self.height,self.width],_=>[self.width,self.height]}}
}

fn jpeg_frame_components(bytes:&[u8])->Option<u8>{
 let mut at=2;
 loop{
  if *bytes.get(at)?!=0xff{return None;}
  let marker=*bytes.get(at+1)?;
  if marker==0xff{at+=1;continue;}
  if marker==0x01||(0xd0..=0xd8).contains(&marker){at+=2;continue;}
  if matches!(marker,0xc0..=0xc2){return bytes.get(at+9).copied();}
  if marker==0xd9||marker==0xda{return None;}
  at+=2+usize::from(u16::from_be_bytes([*bytes.get(at+2)?,*bytes.get(at+3)?]));
 }
}

struct Entry{key:[u8;32],side:Option<u32>,raster:Arc<PagedRaster>}
static RASTERS:Mutex<Vec<Entry>>=Mutex::new(Vec::new());

/// ♻️ The raster of this content at this decoded size, if an earlier preparation paged it; the newest use moves last.
pub fn cached(key:&[u8;32],side:Option<u32>)->Option<Arc<PagedRaster>>{let mut rasters=RASTERS.lock().unwrap_or_else(PoisonError::into_inner);let at=rasters.iter().position(|entry|entry.key==*key&&entry.side==side)?;let entry=rasters.remove(at);let raster=Arc::clone(&entry.raster);rasters.push(entry);Some(raster)}
/// 📥️ Keeps a paged raster for the next preparation; the least recently used leave above the byte bound.
pub fn keep(key:[u8;32],side:Option<u32>,raster:&Arc<PagedRaster>){let mut rasters=RASTERS.lock().unwrap_or_else(PoisonError::into_inner);rasters.retain(|entry|entry.key!=key||entry.side!=side);rasters.push(Entry{key,side,raster:Arc::clone(raster)});let mut bytes:usize=rasters.iter().map(|entry|entry.raster.samples.len()*4).sum();while bytes>PICTURE_RASTER_CACHE_BYTES&&rasters.len()>1{bytes-=rasters.remove(0).raster.samples.len()*4;}}

#[cfg(test)]
#[path="🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
