//! 📚️ Large replay frames retain exact bytes in funded, indexed native pages.
use crate::replay_source::{ReplayFrameInput,NEXT_ISSUANCE};
use semio_os_spr::{CausalPayload,RetainedWireByteSource,OriginalWireSourceIdentity};
use semio_framework_value::{ByteReadSource,RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits,retirement::controlled::ControlledRetirement};
use std::{mem::{ManuallyDrop,size_of},sync::atomic::Ordering};
const MAX:usize=64*1024*1024;
const LOOKUP_WORK:u64=64;
fn invalid()->ValueError{ValueError::invariant("large replay frame source is invalid or exceeds its exact extent")}
/// 🧺️ Owns at most 64 MiB of immutable original replay bytes after sealing.
pub struct ReplayLargeFrameSource{payload:ManuallyDrop<Option<CausalPayload>>,expected:usize,operation:u64,issuance:Option<u64>}
/// 📖️ Borrows the exact sealed original page tree for one job turn.
pub struct ReplayLargeFrameView<'a>{payload:&'a CausalPayload,operation:u64,issuance:u64}
impl ReplayLargeFrameSource{
 pub fn birth_demands()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>(),capacity_bytes:size_of::<Self>(),depth:1,..Default::default()}}
 pub fn new(expected:usize,operation:u64)->Result<Self,ValueError>{if expected==0||expected>MAX{return Err(invalid())}Ok(Self{payload:ManuallyDrop::new(Some(CausalPayload::default())),expected,operation,issuance:None})}
 pub fn len(&self)->usize{self.payload.as_ref().map_or(0,CausalPayload::len)}
 pub fn append_demands(&self,maximum:usize)->Result<RetirementDemand,ValueError>{if self.issuance.is_some(){return Err(invalid())}let payload=self.payload.as_ref().ok_or_else(invalid)?;let demand=payload.byte_backing_demand()?;if demand.capacity_bytes>0||demand.copy_bytes>0{return Ok(demand)}Ok(RetirementDemand{copy_bytes:maximum.min(self.expected.saturating_sub(payload.len())).min(4096),depth:1,..Default::default()})}
 pub fn append_work(&self,maximum:usize)->Result<u64,ValueError>{let payload=self.payload.as_ref().ok_or_else(invalid)?;let d=payload.byte_backing_demand()?;if d.capacity_bytes>0||d.copy_bytes>0{payload.byte_backing_work()}else{Ok((maximum.min(self.expected.saturating_sub(payload.len())).min(4096) as u64).saturating_mul(LOOKUP_WORK))}}
 /// ✍️ Reserves one original page or copies a bounded prefix into paid backing.
 pub fn append(&mut self,chunk:&[u8],cursor:&mut usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if self.issuance.is_some()||*cursor>chunk.len(){return Err(invalid())}let payload=self.payload.as_mut().ok_or_else(invalid)?;if chunk.len()-*cursor>self.expected.saturating_sub(payload.len()){return Err(invalid())}if *cursor==chunk.len(){return Ok(None)}
  let backing=payload.byte_backing_demand()?;if backing.capacity_bytes>0||backing.copy_bytes>0{if !retained_clone_grant_admits(effect.grant(),backing){return Ok(None)}return payload.reserve_byte_backing_funded(effect).map(Some)}
  let count=(chunk.len()-*cursor).min(payload.reserved_byte_slots()).min(effect.grant().maximum_copy_bytes).min(usize::try_from(effect.remaining_work_units()?/LOOKUP_WORK).unwrap_or(usize::MAX)).min(4096);if count==0||effect.grant().maximum_items==0||effect.grant().maximum_depth==0||!effect.performed((count as u64)*LOOKUP_WORK)?{return Ok(None)}let mut copied=0;for byte in &chunk[*cursor..*cursor+count]{if let Err(error)=payload.push_reserved_byte(*byte){*cursor+=copied;return Err(error.with_retained_progress(RetainedCloneProgress{copied_items:usize::from(copied>0),copied_bytes:copied,..Default::default()}))}copied+=1}*cursor+=copied;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()}))
 }
 /// 🔏️ Seals only the complete original byte extent and issues a fresh non-reusable identity.
 pub fn seal(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if self.issuance.is_some(){return Ok(None)}if self.len()!=self.expected{return Err(invalid())}let demand=RetirementDemand{copy_bytes:size_of::<Option<u64>>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(None)}let stamp=NEXT_ISSUANCE.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|value|value.checked_add(1)).map_err(|_|invalid())?;self.issuance=Some(stamp);Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
 pub fn view(&self)->Option<ReplayLargeFrameView<'_>>{Some(ReplayLargeFrameView{payload:self.payload.as_ref()?,operation:self.operation,issuance:self.issuance?})}
 pub fn terminal_is_empty(&self)->bool{self.payload.is_none()&&self.issuance.is_none()}
 pub fn retirement_transfer_demands()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<CausalPayload>>()+size_of::<Option<u64>>()+size_of::<ControlledRetirement<CausalPayload>>(),depth:1,..Default::default()}}
 /// ♻️ Returns the same original page tree to its controlled retirement cursor.
 pub fn take_retirement(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(ControlledRetirement<CausalPayload>,RetainedCloneProgress)>,ValueError>{let demand=Self::retirement_transfer_demands();if self.payload.is_none()||!retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(None)}let payload=self.payload.take().ok_or_else(invalid)?;self.issuance=None;Ok(Some((ControlledRetirement::retain(payload),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))}
}
impl Drop for ReplayLargeFrameSource{fn drop(&mut self){assert!(self.terminal_is_empty()||std::thread::panicking(),"large replay frame abandoned its original pages");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.payload)}}}}
impl RetainedWireByteSource for ReplayLargeFrameView<'_>{fn original_source_identity(&self)->OriginalWireSourceIdentity{OriginalWireSourceIdentity{address:self.payload as *const CausalPayload as usize,extent:self.payload.len(),range_start:0,authority:Some((self.operation,self.issuance))}}fn byte_at(&self,index:usize)->Option<u8>{ByteReadSource::byte_at(self.payload,index)}fn contiguous_prefix(&self,start:usize,maximum:usize)->Option<&[u8]>{let bytes=self.payload.contiguous_at(start)?;Some(&bytes[..bytes.len().min(maximum)])}}
impl ReplayFrameInput for ReplayLargeFrameView<'_>{fn lookup_work(&self)->u64{LOOKUP_WORK}}

#[cfg(test)]
mod tests{
 use super::*;use semio_framework_value::{AuthoringWallet,RetainedCloneGrant};
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
 fn funded<R>(operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{AuthoringWallet::new(grant(),1<<20).run_invoked(grant(),1<<20,|outer|{let mut effect=outer.reborrow(grant(),1<<20).unwrap();operation(&mut effect)}).unwrap().unwrap().output}
 fn close(source:&mut ReplayLargeFrameSource){let(mut retirement,_)=funded(|effect|source.take_retirement(effect)).unwrap().unwrap();for _ in 0..100000{if retirement.terminal_is_empty(){break}crate::test_effect::step(funded(|effect|retirement.step(4096,effect)));}assert!(retirement.terminal_is_empty());assert!(source.terminal_is_empty())}
 #[test]fn indexed_pages_seal_exact_extent_and_return_original_owners(){
  let cases:serde_json::Value=serde_json::from_str(include_str!("replay-large-source.json")).unwrap();for case in cases.as_array().unwrap(){let size=case["bytes"].as_u64().unwrap() as usize;let result=ReplayLargeFrameSource::new(size,17);assert_eq!(result.is_ok(),case["allowed"].as_bool().unwrap(),"{}",case["id"]);if let Ok(mut source)=result{assert!(source.view().is_none());close(&mut source)}}
  let bytes:Vec<u8>=(0..9000).map(|i|(i%251)as u8).collect();let mut first=Box::new(ReplayLargeFrameSource::new(bytes.len(),17).unwrap());let mut second=Box::new(ReplayLargeFrameSource::new(bytes.len(),17).unwrap());for source in [&mut first,&mut second]{let mut cursor=0;assert!(funded(|effect|source.seal(effect)).is_err());for _ in 0..10000{if cursor==bytes.len(){break}funded(|effect|source.append(&bytes,&mut cursor,effect)).unwrap();}assert_eq!(cursor,bytes.len());assert!(source.view().is_none());funded(|effect|source.seal(effect)).unwrap().unwrap();let view=source.view().unwrap();for i in [0,4095,4096,8191,8999]{assert_eq!(view.byte_at(i),Some(bytes[i]))}assert_eq!(view.byte_at(bytes.len()),None);}
  assert_ne!(first.view().unwrap().original_source_identity().authority,second.view().unwrap().original_source_identity().authority);close(&mut first);close(&mut second);
 }
}
