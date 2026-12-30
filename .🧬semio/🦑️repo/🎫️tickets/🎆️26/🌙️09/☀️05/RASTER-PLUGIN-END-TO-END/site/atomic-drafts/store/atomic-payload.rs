//! 🧵️ Unbound per-row atomic payload comparison; equality is never archive coverage.
use super::{ArtifactOperationWire,RetainedCloneProgress,RetainedCloneStep,ValueError};
use super::atomic_candidate::CandidateEpoch;
use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,ValueRefusalKind,retained_clone::{RetainedOwnedProjection,retained_clone_grant_admits}};
use semio_os_store_operation_wire::ArtifactOriginalOperationComparison;
use std::mem::size_of;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum AtomicPayloadResult{MatchedPayloadOnly,Different,Stale,Cancelled}
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"atomic payload source or paid close is unavailable")}
fn progress(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
fn carry(error:ValueError,prior:RetainedCloneProgress)->ValueError{let more=error.retained_progress();error.with_retained_progress(prior.saturating_add(more))}

/** 🧷️ Keeps the verified original row borrowed until the real typed-operation comparator returns its projection. */
pub(super) struct AtomicPayloadCandidate<'a,M:Sync>{
 original:Option<&'a semio_os_spr::VerifiedAtomicEdit>,index:usize,epoch:CandidateEpoch,
 comparison:Option<ArtifactOriginalOperationComparison<M>>,result:Option<AtomicPayloadResult>,closing:bool,done:bool,
}
impl<'a,M:Sync+'static> AtomicPayloadCandidate<'a,M>{
 fn metadata()->usize{size_of::<Self>()-size_of::<Option<ArtifactOriginalOperationComparison<M>>>()}
 pub(super) fn birth_demand()->RetirementDemand{let mut d=ArtifactOriginalOperationComparison::<M>::birth_demands();d.copy_bytes+=Self::metadata();d}
 /// 🎟️ Moves the caller's original committed projection; the caller must bind its edit key and ordinal.
 pub(super) fn admit(original:&'a semio_os_spr::VerifiedAtomicEdit,index:usize,projection:&mut Option<RetainedOwnedProjection<M>>,wire:ArtifactOperationWire<M>,epoch:CandidateEpoch,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  let d=Self::birth_demand();if out.is_some()||!retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(RetainedCloneStep::Progress(Default::default()))}
  let row=original.events().get(index).ok_or_else(invalid)?;let maximum=semio_os_spr::atomic_group::ATOMIC_BACKBONE_MAXIMUM_BYTES;let capacity=maximum.saturating_mul(2).saturating_add(1024*1024);
  if !effect.performed(1)?{return Err(invalid())}let grant=effect.grant();let child=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-Self::metadata(),..grant};
  let Some((comparison,mut p))=ArtifactOriginalOperationComparison::admit(projection,wire,&row.diff.payload,maximum,capacity,child)? else{return Ok(RetainedCloneStep::Progress(progress(Self::metadata())))};
  p.copied_bytes+=Self::metadata();*out=Some(Self{original:Some(original),index,epoch,comparison:Some(comparison),result:None,closing:false,done:false});Ok(RetainedCloneStep::Progress(p))
 }
 pub(super) fn demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.done{return Ok(Default::default())}let mut d=if let Some(comparison)=self.comparison.as_ref(){if self.closing&&comparison.terminal_is_empty(){RetirementDemand{copy_bytes:size_of::<Option<ArtifactOriginalOperationComparison<M>>>(),depth:1,..Default::default()}}else if self.closing{comparison.close_demands(body)?}else{comparison.demands(body)?}}else{RetirementDemand{depth:1,..Default::default()}};d.copy_bytes=d.copy_bytes.checked_add(Self::metadata()).ok_or_else(invalid)?;Ok(d)
 }
 pub(super) fn pending(&self)->bool{!self.done}
 /// ⏭️ Revalidates epoch, then advances the real bounded operation codec or its paid return.
 pub(super) fn step(&mut self,epoch:CandidateEpoch,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  if self.done{return Ok(RetainedCloneStep::Complete(Default::default()))}
  let d=self.demand(effect.grant().maximum_copy_bytes)?;if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(RetainedCloneStep::Progress(Default::default()))}
  if !effect.performed(1)?{return Err(invalid())}
  if epoch!=self.epoch{self.result=Some(AtomicPayloadResult::Stale);if !self.closing{self.comparison.as_mut().ok_or_else(invalid)?.begin_close();self.closing=true;}}
  if self.comparison.as_ref().is_some_and(|value|self.closing&&value.terminal_is_empty()){
   self.comparison=None;self.original=None;self.done=true;return Ok(RetainedCloneStep::Complete(progress(size_of::<Self>())))
  }
  let grant=effect.grant();let child=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-Self::metadata(),..grant};let work=effect.remaining_work_units()?;
  let comparison=self.comparison.as_mut().ok_or_else(invalid)?;let next=if self.closing{comparison.close_step(&mut effect.nested_within(child,work)).map_err(|error|carry(error,progress(Self::metadata())))?}else{
   let row=self.original.ok_or_else(invalid)?.events().get(self.index).ok_or_else(invalid)?;let next=comparison.advance(&row.diff.payload,&mut effect.nested_within(child,work)).map_err(|error|carry(error,progress(Self::metadata())))?;
   if let Some(equal)=comparison.result(){self.result=Some(if equal{AtomicPayloadResult::MatchedPayloadOnly}else{AtomicPayloadResult::Different});comparison.begin_close();self.closing=true;}next
  };let mut p=next.progress();p.copied_items=p.copied_items.max(1);p.copied_bytes=p.copied_bytes.checked_add(Self::metadata()).ok_or_else(||invalid().with_retained_progress(p))?;if !p.fits(grant){return Err(invalid().with_retained_progress(p))}Ok(RetainedCloneStep::Progress(p))
 }
 /// 🧺️ Batches bounded codec or comparison turns without crossing a physical allocation receipt.
 pub(super) fn step_many(&mut self,epoch:CandidateEpoch,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  let grant=effect.grant();let mut total=RetainedCloneProgress::default();
  for _ in 0..maximum.min(64){
   if self.done{break}let work=effect.remaining_work_units()?;if work==0{break}
   let child=semio_framework_value::RetainedCloneGrant{maximum_items:grant.maximum_items.saturating_sub(total.copied_items),maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(total.copied_bytes),maximum_capacity_bytes:grant.maximum_capacity_bytes.saturating_sub(total.retained_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.saturating_sub(total.released_bytes),maximum_depth:grant.maximum_depth};
   let before=effect.performed_work();let turn=self.step(epoch,&mut effect.nested_within(child,work)).map_err(|error|carry(error,total))?;let p=turn.progress();total=total.saturating_add(p);
   if !total.fits(grant){return Err(invalid().with_retained_progress(total))}if p.retained_capacity_bytes!=0||p.released_bytes!=0||(p==RetainedCloneProgress::default()&&effect.performed_work()==before){break}
  }
  Ok(if self.done{RetainedCloneStep::Complete(total)}else{RetainedCloneStep::Progress(total)})
 }
 /// 🛑️ A cancellation never preserves a provisional match.
 pub(super) fn cancel(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if self.done||self.result==Some(AtomicPayloadResult::Cancelled){return Ok(None)}let d=RetirementDemand{copy_bytes:Self::metadata(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
  self.result=Some(AtomicPayloadResult::Cancelled);if !self.closing{self.comparison.as_mut().ok_or_else(invalid)?.begin_close();self.closing=true}Ok(Some(progress(d.copy_bytes)))
 }
 pub(super) fn result(&self,epoch:CandidateEpoch)->Option<AtomicPayloadResult>{if !self.done{None}else if epoch!=self.epoch{Some(AtomicPayloadResult::Stale)}else{self.result}}
}
impl<M:Sync> Drop for AtomicPayloadCandidate<'_,M>{fn drop(&mut self){assert!(self.done||std::thread::panicking(),"atomic payload still owns its projection")}}
