#![allow(dead_code)]
const RASTER_UPLOAD_BYTE_CAPACITY:usize=1048576;
struct CanvasRasterRequest { key:String, source:String, surface_id:String, layer_id:String }
mod semio_framework_value {
 #[derive(Default,Clone,Copy)] pub struct RetainedCloneProgress{pub copied_items:usize}
 #[derive(Default,Clone,Copy)] pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_depth:usize,pub maximum_copy_bytes:usize}
 pub struct RetainedAllocationEffect<'a>{pub grant:RetainedCloneGrant,pub _phantom:std::marker::PhantomData<&'a ()>}
 impl RetainedAllocationEffect<'_>{pub fn grant(&self)->RetainedCloneGrant{self.grant}}
}
mod semio_ui_prepared {
 pub struct PreparedRasterReservation(pub String); pub struct PreparedRasterRejected; pub struct PreparedRasterProducer(pub String); impl PreparedRasterProducer {pub fn key(&self)->&str{&self.0}}
 impl PreparedRasterReservation {pub fn try_reserve_source(k:String,_:usize)->Result<Self,PreparedRasterRejected>{Ok(Self(k))} pub fn claim(self,_:u32,_:u32)->Result<Self,PreparedRasterRejected>{Ok(self)} pub fn reject(self,_:&str,_:Vec<u8>)->PreparedRasterRejected{PreparedRasterRejected}}
}
mod semio_framework_pixels {
 pub struct RasterImage{pub width:u32,pub height:u32,pub pixels:Vec<u8>}
 pub mod image_decoding {use super::*; use crate::semio_framework_value::*;
 pub struct ImageDecodeInput<'a>{pub mime:&'a str,pub data:&'a str,pub max_source_bytes:usize,pub max_bytes:usize,pub max_pixels:usize,pub max_chunks:usize}
 pub struct Progress{pub done:bool}
 pub struct ImageDecodeJob{ptr:usize,done:bool,cancelled:bool}
 impl ImageDecodeJob {pub fn new(i:ImageDecodeInput<'_>)->Result<Self,()>{Ok(Self{ptr:i.data.as_ptr() as usize,done:false,cancelled:false})} pub fn progress(&self)->Progress{Progress{done:self.done}} pub fn advance(&mut self,s:&str,_:&mut RetainedAllocationEffect<'_>)->Result<(Progress,RetainedCloneProgress),()>{assert_eq!(self.ptr,s.as_ptr() as usize); if self.cancelled{return Err(())} self.done=true;Ok((self.progress(),RetainedCloneProgress{copied_items:1}))} pub fn take_result(&mut self,g:RetainedCloneGrant)->Result<Option<(RasterImage,RetainedCloneProgress)>,()>{if g.maximum_items==0{return Ok(None)} Ok(Some((RasterImage{width:1,height:1,pixels:vec![0;4]},RetainedCloneProgress{copied_items:1})))} pub fn cancel(&mut self){self.cancelled=true}}
 }
}
include!("canvas-raster-decoder-turn-dec13.rs");
fn effect(items:usize)->semio_framework_value::RetainedAllocationEffect<'static>{semio_framework_value::RetainedAllocationEffect{grant:semio_framework_value::RetainedCloneGrant{maximum_items:items,maximum_depth:1,maximum_copy_bytes:4096},_phantom:std::marker::PhantomData}}
fn request()->CanvasRasterRequest{CanvasRasterRequest{key:"canvas-image:s:a".into(),source:"data:image/png;base64,abc".into(),surface_id:"s".into(),layer_id:"a".into()}}
#[test] fn progresses_without_global_publication_and_retains_result(){let mut d=CanvasRasterDecodeTurn::new(request());assert!(matches!(d.step(&mut effect(1)).0,CanvasRasterDecodeStep::Pending));assert!(matches!(d.step(&mut effect(0)).0,CanvasRasterDecodeStep::Pending));assert!(matches!(d.step(&mut effect(1)).0,CanvasRasterDecodeStep::Pending));assert!(matches!(d.step(&mut effect(1)).0,CanvasRasterDecodeStep::NeedsFinalization));assert!(d.take_finalization(effect(0).grant).is_none());let f=d.take_finalization(effect(1).grant).unwrap();assert_eq!((f.image.width,f.image.height),(1,1));assert!(matches!(d.step(&mut effect(1)).0,CanvasRasterDecodeStep::Pending));assert!(d.receive_finalization(Ok((semio_ui_prepared::PreparedRasterProducer(f.reservation.0.clone()),f.reservation.0))).is_ok());assert!(matches!(d.step(&mut effect(1)).0,CanvasRasterDecodeStep::Ready));assert!(d.take_producer().is_some());}
#[test] fn cancelled_conversion_retains_owners(){let mut d=CanvasRasterDecodeTurn::new(request());d.cancel();assert!(matches!(d.step(&mut effect(1)).0,CanvasRasterDecodeStep::Fault(_)));assert!(d.rejected.is_some());assert!(d.decoder.is_some());assert!(!d.request.source.is_empty());}
