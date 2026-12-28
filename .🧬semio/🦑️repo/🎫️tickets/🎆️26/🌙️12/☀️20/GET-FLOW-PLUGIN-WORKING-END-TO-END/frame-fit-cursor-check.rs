//! 🧪️ Lightweight candidate-state smoke with a fixed-center frame double.
extern crate self as ui_scene;
#[derive(Clone,Debug)] pub struct Canvas2dFraming { pub revision:u32,pub bounds:[f64;4],pub padding:f64 }
#[derive(Clone,Copy,Debug)] pub struct Canvas2dFrameCamera { pub x:f64,pub y:f64,pub zoom:f64 }
impl Canvas2dFraming { pub fn fit(&self,_:f64,_:f64)->Option<Canvas2dFrameCamera>{Some(Canvas2dFrameCamera{x:0.0,y:0.0,zoom:8.0})} }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct GlyphBoundsToken {pub revision:u32,pub scene_epoch:u64,pub font_epoch:u64,pub zoom_bits:u32}
#[path="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🪀️widgets/🧰️kit/📷️fit-cursor/🦀️.rs"] mod fit_cursor;
use fit_cursor::{FrameFitCursor,FrameFitStep,FrameFitToken,FRAME_FIT_MAX_PROBES};
fn main(){
 let token=FrameFitToken{revision:7,scene_epoch:1,font_epoch:2,raster_scale_bits:1.0_f32.to_bits(),viewport_width_bits:100.0_f32.to_bits(),viewport_height_bits:100.0_f32.to_bits()};
 let request=Canvas2dFraming{revision:7,bounds:[0.0;4],padding:10.0};let mut cursor=FrameFitCursor::new(request.clone(),token).unwrap();let mut probes=0;
 loop { match cursor.poll(token){ FrameFitStep::Measure{token:measurement,..}=>{probes+=1;cursor.submit(token,measurement,Some([-20.0,-10.0,20.0,10.0]));},FrameFitStep::Ready{camera}=>{assert!(camera.zoom>=1.0 && camera.zoom<=2.0);assert!(probes<=FRAME_FIT_MAX_PROBES);break},other=>panic!("unexpected: {:?}",other)} }
 assert_eq!(cursor.poll(FrameFitToken{scene_epoch:3,..token}),FrameFitStep::Stale);
 let mut cancelled=FrameFitCursor::new(request.clone(),token).unwrap();cancelled.cancel();assert_eq!(cancelled.poll(token),FrameFitStep::Cancelled);
 let mut overflow=FrameFitCursor::new(request,token).unwrap();loop{match overflow.poll(token){FrameFitStep::Measure{token:measurement,..}=>{overflow.submit(token,measurement,Some([-10000.0,-10000.0,10000.0,10000.0]));},FrameFitStep::Overflow=>break,other=>panic!("unexpected: {:?}",other)}}
}
