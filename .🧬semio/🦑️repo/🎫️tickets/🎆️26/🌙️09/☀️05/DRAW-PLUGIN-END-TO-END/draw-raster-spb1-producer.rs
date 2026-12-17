//! 📤️ Produces one reverse-linked SPB1 raster page under original Source funding.
use semio_framework_hash::Hasher;
use semio_framework_pixels::PagedRaster;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::retained_clone_grant_admits};
use semio_framework_value_control_contract::OriginalSourceTurnIdentity;
const PAYLOAD:usize=65480;const HEADER:usize=56;const MAX:u64=268435456;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Draw raster SPB1 producer refused")}
pub struct RasterPageProducer<'a,'b>{source:OriginalSourceTurnIdentity,raster:&'a PagedRaster,output:&'b mut PagedBytes<{usize::MAX}>,index:u32,pages:u32,size:u64,header:[u8;HEADER],at:usize,length:usize,hash:Hasher,digest:Option<[u8;32]>,accepted:bool,cancelled:bool}
impl<'a,'b> RasterPageProducer<'a,'b>{
 pub fn new(source:OriginalSourceTurnIdentity,raster:&'a PagedRaster,output:&'b mut PagedBytes<{usize::MAX}>,index:u32,next:[u8;32])->Result<Self,ValueError>{
  let samples=u64::from(raster.width).checked_mul(u64::from(raster.height)).ok_or_else(invalid)?;let size=samples.checked_mul(4).ok_or_else(invalid)?;
  if raster.width==0||raster.height==0||size>MAX||usize::try_from(samples).ok()!=Some(raster.samples.len())||!output.is_empty(){return Err(invalid())}let pages=u32::try_from(size.div_ceil(PAYLOAD as u64)).map_err(|_|invalid())?;
  if index>=pages||((index+1==pages)!=next.iter().all(|b|*b==0)){return Err(invalid())}let length=(size-u64::from(index)*PAYLOAD as u64).min(PAYLOAD as u64) as usize;let mut header=[0;HEADER];header[..4].copy_from_slice(b"SPB1");header[4..8].copy_from_slice(&index.to_be_bytes());header[8..12].copy_from_slice(&pages.to_be_bytes());header[12..20].copy_from_slice(&size.to_be_bytes());header[20..24].copy_from_slice(&(length as u32).to_be_bytes());header[24..56].copy_from_slice(&next);
  Ok(Self{source,raster,output,index,pages,size,header,at:0,length:HEADER+length,hash:Hasher::new(),digest:None,accepted:false,cancelled:false})
 }
 pub fn cancel(&mut self){self.cancelled=true}
 pub fn pending(&self)->Option<([u8;32],&PagedBytes<{usize::MAX}>)>{if self.cancelled||self.accepted{return None}Some((self.digest?,self.output))}
 pub fn confirmed(&self)->Option<(u32,u32,u64,[u8;32])>{if !self.accepted||self.cancelled{return None}Some((self.index,self.pages,self.size,self.digest?))}
 pub fn step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let before=effect.performed_work();let result=(||{
  if self.cancelled||effect.work_source_turn()!=Some(self.source){return Err(invalid())}if self.digest.is_some(){return Ok(Default::default())}let grant=effect.grant();
  if self.output.cold_free_slots()==0{let d=self.output.byte_backing_demand()?;if !retained_clone_grant_admits(grant,d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}return self.output.reserve_byte_backing(grant)}
  let limit=(self.length-self.at).min(self.output.cold_free_slots()).min(4096).min(grant.maximum_copy_bytes).min(usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX));let d=RetirementDemand{copy_bytes:limit,depth:1,..Default::default()};if limit==0||!retained_clone_grant_admits(grant,d){return Ok(Default::default())}if !effect.performed(limit as u64)?{return Err(invalid())}
  let mut bytes=[0u8;4096];for (i,b) in bytes[..limit].iter_mut().enumerate(){let pos=self.at+i;*b=if pos<HEADER{self.header[pos]}else{let offset=self.index as usize*PAYLOAD+pos-HEADER;let pixel=self.raster.samples.get(offset/4).ok_or_else(invalid)?;pixel[offset%4]};}self.hash.update(&bytes[..limit]);if self.output.cold_push_slice(&bytes[..limit])!=limit{return Err(invalid())}self.at+=limit;if self.at==self.length{self.digest=Some(*self.hash.finalize().as_bytes())}Ok(RetainedCloneProgress{copied_items:1,copied_bytes:limit,..Default::default()})
 })();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 pub fn acknowledge_reply(&mut self,reply:&[u8],effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let before=effect.performed_work();let result=(||{if self.cancelled||self.accepted||effect.work_source_turn()!=Some(self.source)||self.digest.is_none_or(|digest|!super::reply::matches_reply(reply,self.index,digest)){return Err(invalid())}let d=RetirementDemand{copy_bytes:1,depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}self.accepted=true;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}

/// 🔗️ The chain binds all page confirmations to the same borrowed raster and Source turn.
pub struct RasterPageChain<'a>{source:OriginalSourceTurnIdentity,raster:&'a PagedRaster,next:[u8;32],index:Option<u32>,root:Option<[u8;32]>}
impl<'a> RasterPageChain<'a>{
 pub fn new(source:OriginalSourceTurnIdentity,raster:&'a PagedRaster)->Result<Self,ValueError>{let size=u64::from(raster.width).checked_mul(u64::from(raster.height)).and_then(|n|n.checked_mul(4)).ok_or_else(invalid)?;if size==0||size>MAX||usize::try_from(size/4).ok()!=Some(raster.samples.len()){return Err(invalid())}let pages=u32::try_from(size.div_ceil(PAYLOAD as u64)).map_err(|_|invalid())?;Ok(Self{source,raster,next:[0;32],index:Some(pages-1),root:None})}
 pub fn begin<'b>(&self,output:&'b mut PagedBytes<{usize::MAX}>)->Result<RasterPageProducer<'a,'b>,ValueError>{RasterPageProducer::new(self.source,self.raster,output,self.index.ok_or_else(invalid)?,self.next)}
 pub fn root(&self)->Option<[u8;32]>{self.root}
 pub fn record(&mut self,page:&RasterPageProducer<'_,'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let before=effect.performed_work();let result=(||{let (index,_,_,digest)=page.confirmed().ok_or_else(invalid)?;if effect.work_source_turn()!=Some(self.source)||page.source!=self.source||!std::ptr::eq(page.raster,self.raster)||self.index!=Some(index)||page.header[24..56]!=self.next{return Err(invalid())}let d=RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}self.next=digest;self.index=index.checked_sub(1);if index==0{self.root=Some(digest)}Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}
