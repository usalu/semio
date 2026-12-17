from pathlib import Path
p=Path(__file__).parent
s=(p/"prepared-raster-finalization-test-dec13.rs").read_text()
s=s.replace("pub use super::{RetainedCloneGrant,RetainedCloneProgress};", "pub use super::{RetainedCloneGrant,RetainedCloneProgress,RetainedAllocationEffect};\n pub mod retirement { pub mod controlled { pub struct ControlledRetirement<T>{v:Option<T>} impl<T> ControlledRetirement<T>{pub fn retain(v:T)->Self{Self{v:Some(v)}} pub fn original(&self)->Option<&T>{self.v.as_ref()} pub fn original_mut(&mut self)->Option<&mut T>{self.v.as_mut()} pub fn original_is_untouched(&self)->bool{self.v.is_some()} pub fn take_original(&mut self)->Option<T>{self.v.take()} pub fn terminal_is_empty(&self)->bool{self.v.is_none()} pub fn test_retire(&mut self){self.v=None;} } } }")
s=s.replace("struct RetainedAllocationEffect<'a>","pub struct RetainedAllocationEffect<'a>")
s=s.replace("fn performed(&mut self,_:u64)","fn nested(&mut self,g:RetainedCloneGrant)->RetainedAllocationEffect<'_>{RetainedAllocationEffect{g,actual:self.actual,work:self.work}} fn performed(&mut self,_:u64)")
s=s.replace("impl PreparedRasterReservation {fn reject_with_retained", "impl PreparedRasterReservation {fn try_reserve_source(k:String,n:usize)->Result<Self,PreparedRasterRejected>{Ok(Self{key:k,credit:Some(Credit{slot:4,epoch:7}),claim:None,source_bytes:n})} fn claim(mut self,w:u32,h:u32)->Result<Self,PreparedRasterRejected>{self.claim=Some(Claim{width:w,height:h,byte_len:w as usize*h as usize*4,page_capacity:2,rows_per_page:1});Ok(self)} fn reject(self,f:&str,s:Vec<u8>)->PreparedRasterRejected{self.reject_with_retained(f,s,Vec::new())} fn reject_with_retained")
s=s.replace("struct PreparedRasterProducer{", "struct PreparedRasterProducer{")
a='include!("prepared-raster-finalization-dec13.rs");'
insert=r"""
include!("../prepared-raster-finalization-dec13.rs");
mod semio_ui_prepared { pub(crate) use crate::{PreparedRasterProducer,PreparedRasterRejected,PreparedRasterReservation,PreparedRasterFinalize,PreparedRasterFinalizeStep,PreparedRasterGeneration}; }
const RASTER_UPLOAD_BYTE_CAPACITY:usize=1048576;
struct CanvasRasterRequest { key:String, source:String }
mod semio_framework_pixels {
 pub struct RasterImage { pub width:u32,pub height:u32,pub pixels:Vec<u8> }
 pub mod image_decoding { use super::*; use crate::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneGrant};
  pub struct ImageDecodeInput<'a>{pub mime:&'a str,pub data:&'a str,pub max_source_bytes:usize,pub max_bytes:usize,pub max_pixels:usize,pub max_chunks:usize}
  pub struct Progress{pub done:bool}
  pub struct ImageDecodeJob{ptr:usize,done:bool}
  impl ImageDecodeJob {pub fn new(i:ImageDecodeInput<'_>)->Result<Self,()>{Ok(Self{ptr:i.data.as_ptr() as usize,done:false})} pub fn progress(&self)->Progress{Progress{done:self.done}} pub fn advance(&mut self,s:&str,_:&mut RetainedAllocationEffect<'_>)->Result<(Progress,RetainedCloneProgress),()>{assert_eq!(self.ptr,s.as_ptr() as usize);self.done=true;Ok((self.progress(),RetainedCloneProgress{copied_items:1,..Default::default()}))} pub fn take_result(&mut self,_:RetainedCloneGrant)->Result<Option<(RasterImage,RetainedCloneProgress)>,()>{Ok(Some((RasterImage{width:1,height:1,pixels:vec![0;4]},RetainedCloneProgress{copied_items:1,..Default::default()})))}pub fn cancel(&mut self){} }
 }
}
include!("../canvas-raster-conversion-owner-dec13.rs");
#[test] fn converter_checks_frame_and_waits_for_source_retirement(){
 let req=CanvasRasterRequest{key:"canvas".into(),source:"data:image/png;base64,abc".into()}; let mut marker=None;let mut e=RetainedAllocationEffect{g:full(),actual:&mut marker,work:50}; let (mut owner,_)=CanvasRasterConversion::new(req,42,&mut e).unwrap_or_else(|_|panic!());
 for _ in 0..10 {marker=None;let mut e=RetainedAllocationEffect{g:full(),actual:&mut marker,work:50};if matches!(owner.step(&mut e),CanvasRasterConversionStep::Cleanup){break}}
 assert!(owner.take_ready(42,full()).is_none());assert!(owner.request_retirement().is_none());owner.decoder_retirement().unwrap().test_retire();owner.request_retirement().unwrap().test_retire();
 assert!(owner.take_ready(43,full()).is_none());let (producer,_)=owner.take_ready(42,full()).unwrap();assert_eq!(producer.key,"canvas");assert!(owner.take_ready(42,full()).is_none());assert!(owner.terminal_is_empty());assert!(owner.reap(full()).is_some());
}
#[test] fn converter_cancellation_retains_rejection(){let req=CanvasRasterRequest{key:"canvas".into(),source:"data:image/png;base64,abc".into()};let mut marker=None;let mut e=RetainedAllocationEffect{g:full(),actual:&mut marker,work:50};let (mut o,_)=CanvasRasterConversion::new(req,1,&mut e).unwrap_or_else(|_|panic!());o.begin_close();assert!(o.rejected().is_some());assert!(o.request_retirement().is_none());assert!(o.take_ready(1,full()).is_none());}
"""
assert s.count(a)==1
s=s.replace(a,insert)
(p/"🗑️generated/canvas-raster-conversion-owner-test.rs").write_text(s)
