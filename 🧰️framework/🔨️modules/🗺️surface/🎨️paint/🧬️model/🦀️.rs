//! 🧬️ Raster document, compositing and upload ownership shared by paint hosts.

use canvas::*;
use serde::Deserialize;
use std::{collections::HashMap, sync::Arc};
use semio_framework_pixels::compositing::layers::{RasterStackContent, RasterStackLayer};

/// ⚠️ Raster-paint host errors — JSON decode failures, unsupported document schema, and image decode failures.
#[derive(Debug)]
pub enum FrameworkSurfacePaintError {
    Json(serde_json::Error),
    Image(String),
    UnsupportedSchema(String),
    Composite(String),
}

impl std::fmt::Display for FrameworkSurfacePaintError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(error) => error.fmt(formatter),
            Self::Image(message) => formatter.write_str(message),
            Self::UnsupportedSchema(schema) => write!(formatter, "unsupported schema {schema}"),
            Self::Composite(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for FrameworkSurfacePaintError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Image(_) | Self::UnsupportedSchema(_) | Self::Composite(_) => None,
        }
    }
}

impl From<serde_json::Error> for FrameworkSurfacePaintError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<semio_framework_pixels::RasterError> for FrameworkSurfacePaintError {
    fn from(error: semio_framework_pixels::RasterError) -> Self {
        Self::Image(error.to_string())
    }
}

#[path = "../📄️document-json/🦀️.rs"]
pub mod document;
use document::*;
#[path = "../🧩️compositing/🦀️.rs"]
pub mod compositing;

pub fn layer_pixel_buffer_key(id: &str) -> String { format!("layer:{id}") }

use semio_framework_pixels::{editing::PixelProgress, PngScanlineDecoder, PngScanlineStep, RasterImage as PixelImage};
use std::collections::VecDeque;

/// 🧮️ One unit is one compressed or inflated byte; a finished scanline is charged twice its raw bytes.
pub const FRAME_UPLOAD_UNITS:usize=65536;
/// 🎞️ The slice a scene build advances itself.
pub const SCENE_UPLOAD_UNITS:usize=32768;

/// 🧵️ One queued decode and every key that receives its image.
struct PendingUpload {keys:Vec<String>,tag:Option<String>,decoder:PngScanlineDecoder,image:PixelImage,rows:u32,started:bool}

#[derive(Default)]
pub struct UploadQueue {pending:VecDeque<PendingUpload>,generation:u64}

impl UploadQueue {
    fn changed(&mut self){self.generation=self.generation.checked_add(1).expect("upload generation exhausted");}
    pub fn generation(&self)->u64{self.generation}
    pub fn is_empty(&self)->bool{self.pending.is_empty()}
    pub fn contains(&self,key:&str)->bool{self.pending.iter().any(|upload|upload.keys.iter().any(|held|held==key))}
    /// ✂️ Takes `key` out of the queue; a decode that no other key waits for is dropped.
    pub fn remove(&mut self,key:&str){
        if !self.contains(key){return;}
        for upload in &mut self.pending{upload.keys.retain(|held|held!=key);}
        self.pending.retain(|upload|!upload.keys.is_empty());
        self.changed();
    }
    /// ⏩️ Takes `key` out of every decode that has not begun, because a newer image for it is coming. The decode under way
    /// stays, so a key that keeps changing still receives pictures.
    fn skip_outdated(&mut self,key:&str){
        for (index,upload) in self.pending.iter_mut().enumerate(){if index>0||!upload.started{upload.keys.retain(|held|held!=key);}}
        self.pending.retain(|upload|!upload.keys.is_empty());
    }
    /// 🫂️ Lets `key` receive every image still being decoded for `source`; answers `false` when nothing is queued for it.
    pub fn follow(&mut self,source:&str,key:&str)->bool{
        if !self.contains(source){return false;}
        if source!=key{
            self.remove(key);
            for upload in &mut self.pending{if upload.keys.iter().any(|held|held==source){upload.keys.push(key.to_owned());}}
            self.changed();
        }
        true
    }
    pub fn cancel(&mut self){if !self.pending.is_empty(){self.pending.clear();self.changed();}}
    pub fn close_step(&mut self)->bool{if self.pending.pop_front().is_some(){self.changed();false}else{true}}
    pub fn begin(&mut self,key:&str,tag:Option<String>,bytes:&[u8])->Result<(),FrameworkSurfacePaintError>{
        if bytes.len()>67108864{return Err(semio_framework_pixels::RasterError::Codec("PNG byte limit exceeded".into()).into());}
        let decoder=PngScanlineDecoder::new(bytes)?;
        let (width,height)=(decoder.width(),decoder.height());
        let extent=(width as usize).checked_mul(height as usize).filter(|pixels|*pixels<=16777216).and_then(|pixels|pixels.checked_mul(4)).ok_or_else(||semio_framework_pixels::RasterError::Codec("PNG pixel limit exceeded".into()))?;
        self.skip_outdated(key);
        self.pending.push_back(PendingUpload {keys:vec![key.to_owned()],tag,decoder,image:PixelImage {width,height,pixels:Vec::with_capacity(extent)},rows:0,started:false});
        self.changed();
        Ok(())
    }
    pub fn progress(&self)->PixelProgress{
        let (completed,total)=self.pending.iter().fold((0,0),|(completed,total),upload|(completed+upload.rows as usize,total+upload.image.height as usize));
        PixelProgress {completed,total,done:self.pending.is_empty()}
    }
    /// ⏭️ Decodes the front upload for at most `units`; a failed upload is dropped and leaves every installed image untouched.
    pub fn advance(&mut self,units:usize)->Result<Option<(Vec<String>,Option<String>,PixelImage)>,FrameworkSurfacePaintError>{
        let Some(upload)=self.pending.front_mut() else{return Ok(None)};
        upload.started=true;
        let row_units=upload.image.width as usize*8+2;let mut left=units;
        let result:Result<bool,semio_framework_pixels::RasterError>=(||{while left>0{match upload.decoder.step(left)?{
            PngScanlineStep::Pending=>return Ok(false),
            PngScanlineStep::Row(row)=>{upload.image.pixels.extend_from_slice(&row);upload.rows+=1;left=left.saturating_sub(row_units);}
            PngScanlineStep::Done=>return Ok(true),
        }}Ok(false)})();
        match result{
            Ok(true)=>{let upload=self.pending.pop_front().ok_or_else(||semio_framework_pixels::RasterError::Codec("PNG upload lost".into()))?;self.changed();
                if upload.image.pixels.len()!=upload.image.width as usize*upload.image.height as usize*4{return Err(semio_framework_pixels::RasterError::Codec("PNG decoded extent mismatch".into()).into());}
                Ok(Some((upload.keys,upload.tag,upload.image)))}
            Ok(false)=>Ok(None),
            Err(error)=>{self.pending.pop_front();self.changed();Err(error.into())}
        }
    }
}


/// 🧰️ The stroke name a paint utility records, `None` for a utility that paints no pointer gesture.
pub fn stroke_tool(utility: &str) -> Option<&'static str> {
    Some(match utility {
        "paintBrush" => "brush",
        "paintPencil" => "pencil",
        "paintEraser" => "eraser",
        "paintGradient" => "gradient",
        "retouchClone" => "clone",
        "retouchHeal" => "heal",
        "retouchSmudge" => "smudge",
        "retouchDodge" => "dodge",
        "retouchBurn" => "burn",
        _ => return None,
    })
}

/// 🎯️ Whether a stroke of `tool` reads from a source point.
pub fn samples_source(tool: &str) -> bool {
    matches!(tool, "clone" | "heal")
}

/// 🌗️ The tonal range a dodge or burn stroke names; anything unknown is the midtones.
pub fn tonal_range_name(range: &str) -> &'static str {
    match range {
        "shadows" => "shadows",
        "highlights" => "highlights",
        "all" => "all",
        _ => "midtones",
    }
}


pub fn checkerboard_rgba(width: u32, height: u32, light_cell: u8, dark_cell: u8) -> Vec<u8> {
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    let cell = 16u32;
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            let on = ((x / cell) + (y / cell)).is_multiple_of(2);
            let v = if on { light_cell } else { dark_cell };
            rgba[idx] = v;
            rgba[idx + 1] = v;
            rgba[idx + 2] = v;
            rgba[idx + 3] = 255;
        }
    }
    rgba
}


#[path = "../✍️gesture/📌️held-previews/🦀️.rs"]
pub mod held_previews;
#[path = "../✍️gesture/📮️resend/🦀️.rs"]
pub mod resend;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PaintTarget {Pixels,Mask}

/// ✉️ What an edit carries besides its points: nothing for a stroke or a fill, the source offset and tonal range of a retouch
/// stroke, the shape and dithering of a gradient.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub enum EditParams {#[default] None,Retouch {offset:[i32;2],range:&'static str},Gradient {radial:bool,dither:bool}}

#[derive(Clone,Debug,PartialEq)]
pub struct PaintEditCommand {
    pub layer_id:String,
    pub target:PaintTarget,
    pub tool:&'static str,
    pub points:Vec<[f64;2]>,
    /// 🖊️ One pen pressure byte per point, 255 for a pointer without one.
    pub pressures:Vec<u8>,
    pub params:EditParams,
    /// 🌊️ Where the edit sits in a streamed stroke (`stream`, `commit`, `abort`); `None` for a whole stroke or a click.
    pub phase:Option<&'static str>,
    /// 🧯️ Why a streamed stroke was abandoned (`captureLost`); `None` otherwise.
    pub reason:Option<&'static str>,
    /// 🆔️ The id of the gesture this edit comes from: every tick, commit and abort of a streamed stroke share one, and the
    /// guest's press ledger names it.
    pub press:String,
}

impl PaintEditCommand {
    /// 🏷️ The verb the edit dispatches, whatever its target: a bucket click fills, a stroke paints; the editor reads the
    /// target from its session.
    pub fn action(&self)->&'static str{match self.params{EditParams::Retouch{..}=>"retouchStroke",EditParams::Gradient{..}=>"paintGradient",EditParams::None=>if self.tool=="bucket"{"fillRegion"}else if self.tool=="magicEraser"{"magicErase"}else{"paintStroke"}}}
    /// 🎯️ The target the edit paints: the layer's pixels or its mask.
    pub fn target(&self)->PaintTarget{self.target}
    pub fn close_step(&mut self)->bool{
        self.layer_id.pop().is_none()&&self.points.pop().is_none()&&self.pressures.pop().is_none()&&self.press.pop().is_none()
    }
}

/// 🎨️ The straight RGBA colour of `stops` at `position` (0..=1, clamped).
pub fn gradient_color(stops: &[(u32, [u8; 4])], position: f64) -> [u8; 4] {
    let at = (position.clamp(0.0, 1.0) * 65536.0).round() as u32;
    let next = stops.iter().position(|stop| stop.0 >= at).unwrap_or(stops.len().saturating_sub(1));
    let Some(&(high, to)) = stops.get(next) else { return [0; 4] };
    let Some(&(low, from)) = next.checked_sub(1).and_then(|previous| stops.get(previous)) else { return to };
    if high <= low || at >= high {
        return to;
    }
    let share = f64::from(at.saturating_sub(low)) / f64::from(high - low);
    std::array::from_fn(|channel| (f64::from(from[channel]) + (f64::from(to[channel]) - f64::from(from[channel])) * share).round() as u8)
}

/// ✉️ Maximum encoded retouch path bytes in one edit.
pub const RETOUCH_PATH_BYTES:usize=15*1024;
#[path = "../✍️gesture/🪢️compaction/🦀️.rs"]
pub mod compaction;
