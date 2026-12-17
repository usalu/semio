//! 📤️ Reborrows a job-owned SPB1 output page while retaining the exact raster lease.
use std::{mem::ManuallyDrop,sync::Arc};
use semio_framework_hash::Hasher;
use semio_framework_pixels::PagedRaster;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::retained_clone_grant_admits};
use semio_framework_value_control_contract::OriginalSourceTurnIdentity;
use super::guard::VerifiedDispatch;
const PAYLOAD:usize=65480;const HEADER:usize=56;const MAX:u64=268435456;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"owned raster page cursor refused")}
pub struct OwnedPageCursor{source:OriginalSourceTurnIdentity,raster_addr:usize,raster:ManuallyDrop<Option<Arc<PagedRaster>>>,header:[u8;56],index:u32,size:u64,pages:u32,at:usize,length:usize,hash:Hasher,digest:Option<[u8;32]>,accepted:bool,cancelled:bool}
impl OwnedPageCursor{
 pub fn admit(raster:&Arc<PagedRaster>,page:&PagedBytes<{usize::MAX}>,index:u32,next:[u8;32],output:&mut Option<Self>,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let before=effect.performed_work();let result=(||{if output.is_some()||!page.is_empty(){return Err(invalid())}if !dispatch.permits(effect){return Err(invalid())}let source=effect.work_source_turn().ok_or_else(invalid)?;let samples=u64::from(raster.width).checked_mul(u64::from(raster.height)).ok_or_else(invalid)?;let size=samples.checked_mul(4).ok_or_else(invalid)?;if size==0||size>MAX||usize::try_from(samples).ok()!=Some(raster.samples.len()){return Err(invalid())}let pages=u32::try_from(size.div_ceil(PAYLOAD as u64)).map_err(|_|invalid())?;if index>=pages||((index+1==pages)!=next.iter().all(|b|*b==0)){return Err(invalid())}let count=(size-u64::from(index)*PAYLOAD as u64).min(PAYLOAD as u64)as usize;let d=RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}let mut header=[0;56];header[..4].copy_from_slice(b"SPB1");header[4..8].copy_from_slice(&index.to_be_bytes());header[8..12].copy_from_slice(&pages.to_be_bytes());header[12..20].copy_from_slice(&size.to_be_bytes());header[20..24].copy_from_slice(&(count as u32).to_be_bytes());header[24..56].copy_from_slice(&next);*output=Some(Self{source,raster_addr:Arc::as_ptr(raster) as usize,raster:ManuallyDrop::new(Some(Arc::clone(raster))),header,index,size,pages,at:0,length:HEADER+count,hash:Hasher::new(),digest:None,accepted:false,cancelled:false});Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 pub fn matches_source(&self,raster:&Arc<PagedRaster>)->bool{self.raster_addr==Arc::as_ptr(raster) as usize}
 pub fn index(&self)->u32{self.index}
 pub fn source_returned(&self)->bool{self.raster.is_none()}pub fn next_link(&self)->[u8;32]{self.header[24..56].try_into().unwrap()}
 pub fn cancel(&mut self){self.cancelled=true}pub fn digest(&self)->Option<[u8;32]>{if self.cancelled{None}else{self.digest}}pub fn confirmed(&self)->Option<(u32,u32,u64,[u8;32])>{if !self.accepted||self.cancelled{return None}Some((self.index,self.pages,self.size,self.digest?))}
 pub fn step(&mut self,page:&mut PagedBytes<{usize::MAX}>,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  let before=effect.performed_work();
  let result=(||{
   if self.cancelled||!dispatch.permits_source(self.source,effect)||page.len()!=self.at{return Err(invalid())}
   if self.digest.is_some(){return Ok(Default::default())}
   let grant=effect.grant();
   if page.cold_free_slots()==0{
    let demand=page.byte_backing_demand()?;
    if !retained_clone_grant_admits(grant,demand)||effect.remaining_work_units()?<1{return Ok(Default::default())}
    if !effect.performed(1)?{return Err(invalid())}
    return page.reserve_byte_backing(grant)
   }
   let limit=(self.length-self.at).min(page.cold_free_slots()).min(4096).min(grant.maximum_copy_bytes);
   if limit==0||!retained_clone_grant_admits(grant,RetirementDemand{copy_bytes:1,depth:1,..Default::default()}){return Ok(Default::default())}
   let available=effect.remaining_work_units()?;
   let bytes=if self.at<HEADER{
    &self.header[self.at..]
   }else{
    let raster=self.raster.as_ref().ok_or_else(invalid)?;
    let offset=self.index as usize*PAYLOAD+self.at-HEADER;
    let lookup=raster.samples.get_source_work_demand(offset/4).map_err(ValueError::from)?;
    if available<=lookup{return Ok(Default::default())}
    if !effect.performed(lookup)?{return Err(invalid())}
    let leaf=raster.samples.contiguous_at(offset/4).ok_or_else(invalid)?;
    &leaf.as_flattened()[offset%4..]
   };
   let count=limit.min(bytes.len()).min(usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX));
   if count==0{return Ok(Default::default())}
   if !effect.performed(count as u64)?{return Err(invalid())}
   let bytes=&bytes[..count];
   self.hash.update(bytes);
   if page.cold_push_slice(bytes)!=count{return Err(invalid())}
   self.at+=count;
   if self.at==self.length{self.digest=Some(*self.hash.finalize().as_bytes())}
   Ok(RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()})
  })();
  RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 pub fn acknowledge(&mut self,reply:&[u8],dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let before=effect.performed_work();let result=(||{if self.cancelled||self.accepted||!dispatch.permits_source(self.source,effect)||self.digest.is_none_or(|d|!super::reply::matches_reply(reply,self.index,d)){return Err(invalid())}let d=RetirementDemand{copy_bytes:1,depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}self.accepted=true;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 pub fn return_source(&mut self,output:&mut Option<Arc<PagedRaster>>,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let before=effect.performed_work();let result=(||{if (!self.cancelled&&!self.accepted)||!dispatch.permits_source(self.source,effect)||output.is_some(){return Err(invalid())}if self.raster.is_none(){return Ok(Default::default())}let d=RetirementDemand{copy_bytes:std::mem::size_of::<Arc<PagedRaster>>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}*output=self.raster.take();Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}
impl Drop for OwnedPageCursor{fn drop(&mut self){assert!(std::thread::panicking()||self.raster.is_none(),"raster page cursor abandoned its source lease")}}
