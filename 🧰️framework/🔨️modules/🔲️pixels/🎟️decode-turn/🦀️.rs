//! 🎟️ Caller-funded resumable decoding turns shared by the first-party image decoders.
use semio_framework_pixels_raster::RasterImage;
use semio_framework_value::{RetainedAllocationEffect,retained_clone::RetainedCloneProgress};

#[path="🗜️huffman/🦀️.rs"]
pub mod huffman;

/// 🧾️ Why a decoder refuses its source; every message is shown to people in English and German.
#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub enum DecodeError{Invalid(&'static str),Unsupported(&'static str),Incomplete,Cancelled,WorkLimit,AllocationFailed}

/// 📦️ An encoded image and the limits a decode must stay within.
#[derive(semio_framework_value::RetireOwned)]
pub struct DecodeInput{pub data:Vec<u8>,pub max_pixels:usize,pub max_bytes:usize}

/// 📊️ Pixels finished so far out of the pixels of the image.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct DecodeProgress{pub pixels:usize,pub total_pixels:usize,pub work:u64,pub done:bool}

/// 🎚️ The turn bookkeeping every decode job holds.
#[derive(Clone,Copy,Default,semio_framework_value::RetireOwned)]
pub struct DecodeControl{work:u64,cancelled:bool,failed:Option<DecodeError>,transferred:bool}

/// 🧱️ One decoder as a sequence of small steps, each with a known physical demand.
pub trait DecodeMachine{
 fn control(&self)->&DecodeControl;
 fn control_mut(&mut self)->&mut DecodeControl;
 /// 🏁️ Whether the image is complete.
 fn finished(&self)->bool;
 /// 📊️ Finished and total pixels.
 fn pixels(&self)->(usize,usize);
 /// 📏️ Bytes the next step may write.
 fn copy_demand(&self)->usize;
 /// 🏛️ Bytes the next step allocates.
 fn capacity_demand(&self)->usize;
 /// 📏️ Bounds ownership traversal depth for the next step.
 fn depth_demand(&self)->usize{1}
 /// ⛽️ Bounds computation and source traversal independently of copied bytes.
 fn work_demand(&self)->u64{(self.copy_demand() as u64).max(16)}
 /// ▶️ Runs the next step.
 fn step(&mut self)->Result<(),DecodeError>;
 /// 🎟️ Selects a step that needs the original allocator and its receipt.
 fn has_funded_step(&self)->bool{false}
 /// 🧾️ Advances one original allocation step and reports its physical progress.
 fn funded_step(&mut self,_effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,DecodeError>{Err(DecodeError::WorkLimit)}
 /// 🎨️ The PNG color type that describes the decoded channels (0, 2, 3, 4 or 6).
 fn color_type(&self)->u8;
 fn image(&self)->&RasterImage;
 fn image_mut(&mut self)->&mut RasterImage;
}

/// ▶️ The interface of a resumable decode job: funded turns, progress, cancellation and a single result transfer.
pub trait ResumableDecode:DecodeMachine{
 fn progress(&self)->DecodeProgress{let(pixels,total_pixels)=self.pixels();DecodeProgress{pixels,total_pixels,work:self.control().work,done:self.finished()}}
 fn next_copy_byte_demand(&self)->usize{if self.finished()||self.control().transferred{0}else{self.copy_demand()}}
 fn next_capacity_byte_demand(&self)->usize{if self.finished()||self.control().transferred{0}else{self.capacity_demand()}}
 fn next_depth_demand(&self)->usize{if self.finished()||self.control().transferred{0}else{self.depth_demand().max(1)}}
 /// 🧮️ Quotes the work required for one step before it can touch the source.
 fn next_work_unit_demand(&self)->u64{if self.finished()||self.control().transferred{0}else{self.work_demand().max(1)}}
 fn cancel(&mut self){self.control_mut().cancelled=true;}
 fn check(&self)->Result<(),DecodeError>{if self.control().cancelled{Err(DecodeError::Cancelled)}else if let Some(error)=self.control().failed{Err(error)}else{Ok(())}}
 fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(DecodeProgress,RetainedCloneProgress),DecodeError>{
  self.check()?;let grant=effect.grant();let mut receipt=RetainedCloneProgress::default();let mut charged=0u64;let budget=effect.remaining_work_units().unwrap_or(0);
  if self.has_funded_step()&&!self.finished()&&!self.control().transferred{
   if grant.maximum_items==0||grant.maximum_depth<self.depth_demand().max(1)||grant.maximum_copy_bytes<self.copy_demand()||grant.maximum_capacity_bytes<self.capacity_demand()||budget<self.work_demand().max(1){return Ok((self.progress(),receipt))}
   let before=effect.performed_work();
   let step=self.funded_step(effect);
   let work=u64::try_from(effect.performed_work()-before).map_err(|_|DecodeError::WorkLimit)?;
   self.control_mut().work=self.control().work.checked_add(work).ok_or(DecodeError::WorkLimit)?;
   return match step{
    Ok(receipt)=>Ok((self.progress(),receipt)),
    Err(error)=>{self.control_mut().failed=Some(error);Err(error)}
   }
  }
  for _ in 0..grant.maximum_items{
   if self.finished()||self.control().transferred||self.has_funded_step(){break}
   let copy=self.copy_demand();let cost=self.work_demand().max(1);let capacity=self.capacity_demand();
   if budget.saturating_sub(charged)<cost||grant.maximum_depth<self.depth_demand().max(1)||copy>grant.maximum_copy_bytes.saturating_sub(receipt.copied_bytes)||capacity>grant.maximum_capacity_bytes.saturating_sub(receipt.retained_capacity_bytes){break}
   if let Err(error)=self.step(){self.control_mut().failed=Some(error);let _=effect.performed(charged+cost);return Err(error)}
   charged+=cost;self.control_mut().work+=cost;receipt.copied_items+=1;receipt.copied_bytes+=copy;receipt.retained_capacity_bytes+=capacity;
  }
  if charged>0&&!matches!(effect.performed(charged),Ok(true)){self.control_mut().failed=Some(DecodeError::WorkLimit);return Err(DecodeError::WorkLimit)}
  Ok((self.progress(),receipt))
 }
 fn result(&self)->Result<&RasterImage,DecodeError>{self.check()?;if !self.finished()||self.control().transferred{return Err(DecodeError::Incomplete)}Ok(self.image())}
 fn take_result(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(RasterImage,RetainedCloneProgress)>,DecodeError>{
  self.result()?;let grant=effect.grant();
  if grant.maximum_items<1||grant.maximum_copy_bytes<size_of::<RasterImage>()||grant.maximum_depth<1{return Ok(None)}
  if !matches!(effect.performed(1),Ok(true)){return Err(DecodeError::WorkLimit)}
  self.control_mut().work+=1;self.control_mut().transferred=true;
  Ok(Some((std::mem::take(self.image_mut()),RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<RasterImage>(),..Default::default()})))
 }
}
impl<M:DecodeMachine+?Sized> ResumableDecode for M{}

/// 🧮️ Reserves exactly `count` elements, reporting refusal instead of aborting.
pub fn reserve<T>(values:&mut Vec<T>,count:usize)->Result<(),DecodeError>{values.try_reserve_exact(count).map_err(|_|DecodeError::AllocationFailed)}

/// ⬛️ Appends zeroes up to `total`, at most `chunk` elements per call; `true` once complete.
pub fn fill_zero<T:Clone+Default>(values:&mut Vec<T>,total:usize,chunk:usize)->bool{let next=values.len()+chunk.min(total-values.len());values.resize(next,T::default());next==total}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
