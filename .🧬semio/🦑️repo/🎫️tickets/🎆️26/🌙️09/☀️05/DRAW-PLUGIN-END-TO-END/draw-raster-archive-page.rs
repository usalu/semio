//! 🗂️ Copies one authenticated archive page into paid raster custody and rechecks its digest.
use semio_framework_hash::Hasher;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::retained_clone_grant_admits};
use semio_framework_value_control_contract::OriginalSourceTurnIdentity;
use super::closure::BlobClosureRange;
use super::reference::{AuthenticatedRasterPages,BlobReference,BLOB_PAYLOAD_BYTES};
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"archive raster page refused")}
pub struct ArchiveRasterPage<'a,'b>{range:&'a BlobClosureRange<'a>,output:&'b mut PagedBytes<{usize::MAX}>,source:OriginalSourceTurnIdentity,epoch:u64,at:usize,hash:Hasher,verified:bool,cancelled:bool,failed:bool}
impl<'a,'b> ArchiveRasterPage<'a,'b>{
 pub fn new(range:&'a BlobClosureRange<'a>,reference:BlobReference,epoch:u64,source:OriginalSourceTurnIdentity,output:&'b mut PagedBytes<{usize::MAX}>)->Result<Self,ValueError>{
  let expected=reference.size.checked_sub(u64::from(range.index())*BLOB_PAYLOAD_BYTES).ok_or_else(invalid)?.min(BLOB_PAYLOAD_BYTES) as usize;
  if reference.version!=1||!output.is_empty()||range.root()!=reference.root||range.size()!=reference.size||range.pages()!=reference.pages||range.index()>=reference.pages||range.length()!=56+expected||range.offset().checked_add(range.length()).is_none_or(|n|n>range.source().byte_len()){return Err(invalid())}
  Ok(Self{range,output,source,epoch,at:0,hash:Hasher::new(),verified:false,cancelled:false,failed:false})
 }
 pub fn cancel(&mut self){self.cancelled=true}
 pub fn verified(&self)->bool{self.verified&&!self.cancelled&&!self.failed}
 pub fn step(&mut self,epoch:u64,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  let before=effect.performed_work();let result=(||{
   if self.failed||self.cancelled||epoch!=self.epoch||effect.work_source_turn()!=Some(self.source){return Err(invalid())}if self.verified{return Ok(Default::default())}
   let payload=self.at>=56;let grant=effect.grant();let backing=payload&&self.output.cold_free_slots()==0;
   if backing{let quote=self.output.byte_backing_demand()?;if !retained_clone_grant_admits(grant,quote)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}return self.output.reserve_byte_backing(grant)}
   let remaining=if payload{(self.range.length()-self.at).min(self.output.cold_free_slots())}else{56-self.at};let work=usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);let count=remaining.min(4096).min(grant.maximum_copy_bytes).min(work);let quote=RetirementDemand{copy_bytes:count,depth:1,..Default::default()};
   if count==0||!retained_clone_grant_admits(grant,quote){return Ok(Default::default())}if !effect.performed(count as u64)?{return Err(invalid())}
   let mut bytes=[0u8;4096];let read=self.range.source().read_bytes(self.range.offset()+self.at,&mut bytes[..count]);if read!=count{self.failed=true;return Err(invalid().with_retained_progress(RetainedCloneProgress{copied_items:usize::from(read>0),copied_bytes:read,..Default::default()}))}self.hash.update(&bytes[..count]);if payload&&self.output.cold_push_slice(&bytes[..count])!=count{self.failed=true;return Err(invalid().with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()}))}self.at+=count;
   if self.at==self.range.length(){if self.hash.finalize().as_bytes()!=&self.range.digest(){self.failed=true;return Err(invalid().with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()}))}self.verified=true}
   Ok(RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()})
  })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}
impl AuthenticatedRasterPages for ArchiveRasterPage<'_,'_>{
 fn page_len(&self,blob:&BlobReference,index:u32)->Option<usize>{(self.verified()&&blob.root==self.range.root()&&blob.size==self.range.size()&&blob.pages==self.range.pages()&&index==self.range.index()).then_some(self.output.len())}
 fn pixel(&self,blob:&BlobReference,index:u32,offset:usize)->Option<[u8;4]>{self.page_len(blob,index)?;let p=self.output.retained_bytes();Some([*p.get(offset)?,*p.get(offset+1)?,*p.get(offset+2)?,*p.get(offset+3)?])}
}
