//! 🧪️ Lightweight cursor contract smoke with a deterministic glyph double.
extern crate self as semio_ui_text;
pub const GLYPH_PROBE_MAX_DEVICE_PX:f32=128.0;
#[derive(Clone,Copy)] pub enum TextFace { Sans }
pub struct Glyph { pub bearing_x:f32,pub bearing_y:f32,pub advance:f32 }
impl Glyph { pub fn logical_width(&self)->f32{2.0} pub fn logical_height(&self)->f32{3.0} }
pub struct FontAtlas;
impl FontAtlas { pub fn raster_scale(&self)->f32{1.0} pub fn probe_glyph_for(&mut self,_:TextFace,_:char,_:f32)->Option<Glyph>{Some(Glyph{bearing_x:0.0,bearing_y:0.0,advance:2.0})} pub fn pen_kerning(&mut self,_:TextFace,_:Option<char>,_:f32,_:char,_:f32)->f32{0.0} }
#[path="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🪀️widgets/🧰️kit/📏️glyph-cursor/🦀️.rs"] mod glyph_cursor;
use glyph_cursor::{GlyphBoundsCursor,GlyphBoundsStep,GlyphBoundsToken};
fn main(){
 let token=GlyphBoundsToken{revision:1,scene_epoch:3,font_epoch:2,zoom_bits:1.0_f32.to_bits()}; let mut atlas=FontAtlas;
 let mut cursor=GlyphBoundsCursor::new("A\r\nB",token,TextFace::Sans,(0.0,10.0),10.0,12.0,[1.0,0.0,0.0,1.0,0.0,0.0],&atlas);
 assert!(matches!(cursor.step("A\r\nB",&mut atlas,token),GlyphBoundsStep::Pending{completed:1,total:4}));
 assert!(matches!(cursor.step("A\r\nB",&mut atlas,token),GlyphBoundsStep::Pending{completed:3,total:4}));
 assert_eq!(cursor.step("A\r\nB",&mut atlas,token),GlyphBoundsStep::Complete{bounds:Some([0.0,7.0,2.0,22.0])});
 assert_eq!(cursor.step("A\r\nB",&mut atlas,GlyphBoundsToken{revision:2,..token}),GlyphBoundsStep::Stale);
 let first=String::from("AB");let replacement=String::from("AB");let mut changed=GlyphBoundsCursor::new(&first,token,TextFace::Sans,(0.0,10.0),10.0,12.0,[1.0,0.0,0.0,1.0,0.0,0.0],&atlas);
 assert!(matches!(changed.step(&first,&mut atlas,token),GlyphBoundsStep::Pending{..}));assert_eq!(changed.step(&replacement,&mut atlas,token),GlyphBoundsStep::Stale);
 let mut detached=GlyphBoundsCursor::new(&first,token,TextFace::Sans,(0.0,10.0),10.0,12.0,[1.0,0.0,0.0,1.0,0.0,0.0],&atlas);drop(first);assert_eq!(detached.step(&replacement,&mut atlas,GlyphBoundsToken{scene_epoch:4,..token}),GlyphBoundsStep::Stale);
 let mut cancelled=GlyphBoundsCursor::new("A",token,TextFace::Sans,(0.0,10.0),10.0,12.0,[1.0,0.0,0.0,1.0,0.0,0.0],&atlas);cancelled.cancel();assert_eq!(cancelled.step("A",&mut atlas,token),GlyphBoundsStep::Cancelled);
}
