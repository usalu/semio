//! 📦️ A sealed original job payload supplies immutable replay bytes under its own issued identity.
use semio_framework_job_payload::{RetainedPayloadBuilder,RetainedJobPayload,JobPayloadStep,JobPayloadStream,RetainedWorkOutcome};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits};
use semio_os_spr::{RetainedWireByteSource,OriginalWireSourceIdentity};
use std::sync::atomic::{AtomicU64,Ordering};
pub(crate) static NEXT_ISSUANCE:AtomicU64=AtomicU64::new(1);
/// 📏️ Bounds source access work for every original byte lookup.
pub trait ReplayFrameInput:RetainedWireByteSource{fn lookup_work(&self)->u64;}
/// 🧺️ Owns the existing funded page builder until its explicit controlled closure.
pub struct ReplayFrameSource{builder:RetainedPayloadBuilder,issuance:Option<(u64,u64)>}
/// 📖️ Borrows only a sealed, ledger-backed original payload.
pub struct ReplayFrameView<'a>{payload:&'a RetainedJobPayload,issuance:(u64,u64)}
impl ReplayFrameSource{
 pub fn birth_demands()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),capacity_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()}}
 pub fn new(stream:JobPayloadStream)->Self{Self{builder:RetainedPayloadBuilder::new(stream),issuance:None}}
 pub fn initialization_demand(&self)->RetirementDemand{self.builder.initialization_demand()}
 pub fn append_demand(&self,grant:semio_framework_value::RetainedCloneGrant)->Result<RetirementDemand,ValueError>{self.builder.append_demand(grant)}
 pub fn advance_initialization(&mut self,cx:&impl JobPayloadStep)->RetainedWorkOutcome{self.builder.advance_initialization(cx)}
 pub fn append_original(&mut self,cx:&mut impl JobPayloadStep,bytes:&[u8],cursor:&mut usize)->RetainedWorkOutcome{self.builder.append_original(cx,bytes,cursor)}
 pub fn seal(&mut self,cx:&impl JobPayloadStep)->RetainedWorkOutcome{self.builder.seal(cx)}
 /// 🪪️ Issues one non-reusable process-local identity only after the original ledger and sealed pages exist.
 pub fn issue(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if self.issuance.is_some(){return Ok(None)}let payload=self.builder.published().ok_or_else(||ValueError::invariant("replay frame source is not sealed"))?;let (_,_,ledger)=payload.original_wire_identity();let operation=ledger.ok_or_else(||ValueError::invariant("replay frame source has no original ledger"))?.0;
  let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Option<(u64,u64)>>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(None)}let stamp=NEXT_ISSUANCE.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|value|value.checked_add(1)).map_err(|_|ValueError::invariant("replay frame source issuance exhausted"))?;self.issuance=Some((operation,stamp));Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
 }
 pub fn view(&self)->Option<ReplayFrameView<'_>>{let payload=self.builder.published()?;let issuance=self.issuance?;payload.original_wire_identity().2?;Some(ReplayFrameView{payload,issuance})}
 pub fn retirement_demands(&self)->Result<RetirementDemand,ValueError>{if self.issuance.is_some(){Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<(u64,u64)>>(),depth:1,..Default::default()})}else{self.builder.retirement_demands()}}
 pub fn retirement_work(&self)->Result<u64,ValueError>{if self.issuance.is_some(){Ok(1)}else{self.builder.retirement_work()}}
 pub fn terminal_is_empty(&self)->bool{self.issuance.is_none()&&self.builder.terminal_is_empty()}
 /// ♻️ Returns issuance before delegating the exact original payload pages and ledger.
 pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
  if self.issuance.is_some(){let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Option<(u64,u64)>>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),demand){return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}match effect.performed(1){Ok(true)=>{},Ok(false)=>return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0},Err(error)=>return RetainedWorkOutcome{result:Err(error),work:0}}self.issuance=None;return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}}
  self.builder.close_step(effect)
 }
}
impl RetainedWireByteSource for ReplayFrameView<'_>{
 fn original_source_identity(&self)->OriginalWireSourceIdentity{let(address,extent,_)=self.payload.original_wire_identity();OriginalWireSourceIdentity{address,extent,range_start:0,authority:Some(self.issuance)}}
 fn byte_at(&self,index:usize)->Option<u8>{self.payload.original_byte_at(index)}
}
impl ReplayFrameInput for ReplayFrameView<'_>{fn lookup_work(&self)->u64{self.payload.page_count().max(1) as u64}}
#[cfg(test)]
mod tests{
 use super::*;use semio_framework_job_payload::{JobPayloadAuthority,JobPayloadOperationLedger};use semio_framework_value::{RetainedCloneGrant,AuthoringWallet};use semio_framework_trace::{Generation,OperationId};use std::sync::Arc;
 struct Context{ledger:Arc<JobPayloadOperationLedger>,grant:RetainedCloneGrant,used:bool}
 impl JobPayloadStep for Context{fn payload_ledger(&self)->&Arc<JobPayloadOperationLedger>{&self.ledger}fn payload_page_granted(&self)->bool{self.used}fn grant_payload_page(&mut self){self.used=true}fn is_cancelled(&self)->bool{false}fn should_yield(&self)->bool{false}fn retained_grant(&self)->RetainedCloneGrant{self.grant}fn consume_retained(&mut self,_:RetainedCloneProgress)->Result<(),ValueError>{Ok(())}}
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
 fn funded<R>(operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{AuthoringWallet::new(grant(),1<<20).run_invoked(grant(),1<<20,|outer|{let mut effect=outer.reborrow(grant(),1<<20).unwrap();operation(&mut effect)}).unwrap().unwrap().output}
 #[test]fn original_pages_issue_distinct_authorities_and_close(){
  let cases:serde_json::Value=serde_json::from_str(include_str!("replay-source.json")).unwrap();let mut actual=None;let(mut authority,_)=JobPayloadAuthority::admit(OperationId(7311),Generation(9),grant(),&mut actual).result.unwrap().unwrap();let mut cx=Context{ledger:Arc::clone(authority.original().unwrap()),grant:grant(),used:false};let mut sources=[Box::new(ReplayFrameSource::new(JobPayloadStream::Preview)),Box::new(ReplayFrameSource::new(JobPayloadStream::Preview))];
  for source in &mut sources{assert!(source.view().is_none());source.advance_initialization(&cx).result.unwrap();let bytes=[1,2,3,4];let mut cursor=0;for _ in 0..1000{if cursor==bytes.len(){break}cx.used=false;source.append_original(&mut cx,&bytes,&mut cursor).result.unwrap();}assert_eq!(cursor,bytes.len());source.seal(&cx).result.unwrap();assert!(source.view().is_none());assert!(funded(|effect|source.issue(effect)).unwrap().is_some());let view=source.view().unwrap();assert_eq!((0..4).map(|i|view.byte_at(i).unwrap()).collect::<Vec<_>>(),bytes);assert!(view.original_source_identity().authority.is_some());}
  let first=sources[0].view().unwrap().original_source_identity();let second=sources[1].view().unwrap().original_source_identity();assert_ne!(first.authority,second.authority);for c in cases.as_array().unwrap(){let state=c["sealed"].as_bool().unwrap()&&c["issued"].as_bool().unwrap()&&c["same"].as_bool().unwrap();assert_eq!(state,c["available"].as_bool().unwrap(),"{}",c["id"])}
  for source in &mut sources{for _ in 0..10000{if source.terminal_is_empty(){break}funded(|effect|source.close_step(effect)).result.unwrap();}assert!(source.terminal_is_empty())}drop(cx);for _ in 0..10000{if authority.terminal_is_empty(){break}funded(|effect|authority.close_step(effect)).result.unwrap();}assert!(authority.terminal_is_empty());
 }
}
