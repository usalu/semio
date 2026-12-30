//! 🖼️ Paid original first-file selection for retained image imports.
use super::pending::Files;
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
use std::mem::size_of;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum ImageStep{Pending,Missing,Unsupported,Ready(&'static str)}

#[derive(Default)]
pub(super) struct ImageAdmission{binding:Option<OriginalSourceBinding>,files:usize,rows:usize,count:usize,name:usize,name_len:usize,bytes:usize,bytes_len:usize,result:Option<ImageStep>,closed:bool}
impl ImageAdmission{
 pub(super) fn quote()->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Self>()+13,..Default::default()}}
 fn bound(&self,files:&Files,cx:&StepContext<'_>)->bool{
  let first=files.first();self.binding.is_none_or(|binding|binding.matches(cx)&&self.files==files as *const _ as usize&&self.rows==files.as_ptr() as usize&&self.count==files.len()&&self.name==first.map_or(0,|f|f.0.as_ptr() as usize)&&self.name_len==first.map_or(0,|f|f.0.len())&&self.bytes==first.map_or(0,|f|f.1.as_ptr() as usize)&&self.bytes_len==first.map_or(0,|f|f.1.len()))
 }
 pub(super) fn advance(&mut self,files:&Files,cx:&mut StepContext<'_>)->Result<ImageStep,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.closed||!self.bound(files,cx){return Err(ValueError::invariant("image original changed").into())}if cx.is_cancelled(){return Ok(ImageStep::Pending)}if let Some(result)=self.result{return Ok(result)}
  let progress=Self::quote();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()<14||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(ImageStep::Pending)}
  cx.consume_work(14);cx.consume_retained(progress)?;self.binding=Some(OriginalSourceBinding::borrow(cx));self.files=files as *const _ as usize;self.rows=files.as_ptr() as usize;self.count=files.len();
  let result=if let Some((name,bytes))=files.first(){self.name=name.as_ptr() as usize;self.name_len=name.len();self.bytes=bytes.as_ptr() as usize;self.bytes_len=bytes.len();if bytes.starts_with(&[137,80,78,71,13,10,26,10]){ImageStep::Ready("image/png")}else if bytes.starts_with(&[255,216,255]){ImageStep::Ready("image/jpeg")}else if bytes.len()>12&&bytes.starts_with(b"RIFF")&&&bytes[8..12]==b"WEBP"{ImageStep::Ready("image/webp")}else{ImageStep::Unsupported}}else{ImageStep::Missing};self.result=Some(result);Ok(result)
 }
 pub(super) fn classification(&self,files:&Files,cx:&StepContext<'_>)->Option<ImageStep>{if self.closed||cx.is_cancelled()||!self.bound(files,cx){None}else{self.result}}
 pub(super) fn selected<'a>(&self,files:&'a Files,cx:&StepContext<'_>)->Option<(&'a str,&'a [u8])>{if self.closed||cx.is_cancelled()||self.result.is_none()||!self.bound(files,cx){return None}files.first().map(|(name,bytes)|(name.as_str(),bytes.as_slice()))}
 pub(super) fn empty(&self)->bool{self.binding.is_none()||self.closed}
 pub(super) fn close_demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()}}
 pub(super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("image retirement source changed").into())}if self.empty(){return Ok(true)}let demand=self.close_demands();let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth<demand.depth||!progress.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(progress)?;self.closed=true;Ok(true)
 }
}
#[path="image-admission-tests.rs"]
mod tests;
