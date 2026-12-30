//! 🧮️ Unbound atomic edit identity comparison; it cannot issue archive coverage.
use super::Edit;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};
use std::mem::size_of;

const MAX_ROWS:usize=semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_ENVELOPES;
const MAX_ID:usize=semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_IDENTIFIER_BYTES;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct CandidateEpoch { pub issuance:u64,pub authority:usize,pub revision:u64 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum AtomicIdResult { MatchedIdsOnly,Different,Stale,Cancelled }
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"atomic candidate owner is not available")}
fn progress(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}

pub(super) trait OriginalGroup {fn edit_id(&self)->&str;fn count(&self)->usize;fn mutation_id(&self,index:usize)->Option<&str>;}
pub(super) trait CommittedGroup {fn edit_id(&self)->&str;fn count(&self)->usize;fn forward_count(&self)->usize;fn mutation_id(&self,index:usize)->Option<&str>;}
impl OriginalGroup for semio_os_spr::VerifiedAtomicEdit {
 fn edit_id(&self)->&str{self.edit_id()}
 fn count(&self)->usize{self.events().len()}
 fn mutation_id(&self,index:usize)->Option<&str>{self.events().get(index).map(|row|row.mutation_id.0.as_str())}
}
impl<M> CommittedGroup for Edit<M> {
 fn edit_id(&self)->&str{&self.id}
 fn count(&self)->usize{self.mutation_meta.len()}
 fn forward_count(&self)->usize{self.forwards.len()}
 fn mutation_id(&self,index:usize)->Option<&str>{self.mutation_meta.get(index)?.mutation_id.as_ref().map(|value|value.0.as_str())}
}

/** 🧷️ Borrows the exact original and candidate owners; agreement is only an identity filter. */
pub(super) struct AtomicIdGate<'a,O:OriginalGroup,C:CommittedGroup>{
 held:Option<(&'a O,&'a C)>,epoch:CandidateEpoch,row:usize,byte:usize,phase:u8,result:Option<AtomicIdResult>,
}
impl<'a,O:OriginalGroup,C:CommittedGroup> AtomicIdGate<'a,O,C>{
 pub(super) fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()}}
 pub(super) fn begin(original:&'a O,committed:&'a C,epoch:CandidateEpoch,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  let demand=Self::demand();if out.is_some()||!retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
  *out=Some(Self{held:Some((original,committed)),epoch,row:0,byte:0,phase:0,result:None});Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)))
 }
 pub(super) fn pending(&self)->bool{self.held.is_some()&&self.phase<3}
 fn reject(&mut self,result:AtomicIdResult){self.result=Some(result);self.phase=3}
 /// ⏱️ Compares at most one pair of original bytes on one funded turn.
 pub(super) fn step(&mut self,epoch:CandidateEpoch,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  if !self.pending(){return Ok(RetainedCloneStep::Progress(Default::default()))}
  let demand=Self::demand();let work=if epoch!=self.epoch{3}else{8};if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work||!effect.performed(work)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
  if epoch!=self.epoch{self.reject(AtomicIdResult::Stale);return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)))}
  let (original,committed)=self.held.ok_or_else(invalid)?;
  if self.phase==0 {
   let n=original.count();if n==0||n>MAX_ROWS||committed.count()!=n||committed.forward_count()!=n{self.reject(AtomicIdResult::Different)}else{self.phase=1;}
  }else if self.phase==1{
   let left=original.edit_id().as_bytes();let right=committed.edit_id().as_bytes();
   if left.is_empty()||left.len()>MAX_ID||left.len()!=right.len()||left[self.byte]!=right[self.byte]{self.reject(AtomicIdResult::Different)}else{self.byte+=1;if self.byte==left.len(){self.byte=0;self.phase=2;}}
  }else{
   let Some(left)=original.mutation_id(self.row) else{self.reject(AtomicIdResult::Different);return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)))};
   let Some(right)=committed.mutation_id(self.row) else{self.reject(AtomicIdResult::Different);return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)))};
   let left=left.as_bytes();let right=right.as_bytes();if left.is_empty()||left.len()>MAX_ID||left.len()!=right.len()||left[self.byte]!=right[self.byte]{self.reject(AtomicIdResult::Different)}else{self.byte+=1;if self.byte==left.len(){self.byte=0;self.row+=1;if self.row==original.count(){self.reject(AtomicIdResult::MatchedIdsOnly)}}}
  }
  Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)))
 }
 /// 🧺️ Spends at most 64 small comparisons in one caller-owned grant.
 pub(super) fn step_many(&mut self,epoch:CandidateEpoch,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  let grant=effect.grant();let mut total=RetainedCloneProgress::default();
  for _ in 0..maximum.min(64){
   if !self.pending(){break}let work=effect.remaining_work_units()?;if work==0{break}
   let child=semio_framework_value::RetainedCloneGrant{maximum_items:grant.maximum_items.saturating_sub(total.copied_items),maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(total.copied_bytes),maximum_capacity_bytes:grant.maximum_capacity_bytes.saturating_sub(total.retained_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.saturating_sub(total.released_bytes),maximum_depth:grant.maximum_depth};
   let before=effect.performed_work();let turn=self.step(epoch,&mut effect.nested_within(child,work)).map_err(|error|{let more=error.retained_progress();error.with_retained_progress(total.saturating_add(more))})?;
   let p=turn.progress();total=total.saturating_add(p);if !total.fits(grant){return Err(invalid().with_retained_progress(total))}if p==RetainedCloneProgress::default()&&effect.performed_work()==before{break}
  }
  Ok(RetainedCloneStep::Progress(total))
 }
 /// 🛑️ Cancels the comparison without granting any positive result.
 pub(super) fn cancel(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if self.held.is_none()||self.result==Some(AtomicIdResult::Cancelled){return Ok(None)}let demand=Self::demand();
  if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
  self.reject(AtomicIdResult::Cancelled);Ok(Some(progress(demand.copy_bytes)))
 }
 /// ♻️ Returns both borrowed originals before an identity-only result can be observed.
 pub(super) fn retire(&mut self,epoch:CandidateEpoch,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  if self.held.is_none(){return Ok(RetainedCloneStep::Complete(Default::default()))}
  let demand=Self::demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<4||!effect.performed(4)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
  if epoch!=self.epoch{self.result=Some(AtomicIdResult::Stale)}else if self.result.is_none(){self.result=Some(AtomicIdResult::Cancelled)}
  self.held=None;self.phase=4;Ok(RetainedCloneStep::Complete(progress(demand.copy_bytes)))
 }
 pub(super) fn result(&self,epoch:CandidateEpoch)->Option<AtomicIdResult>{if self.held.is_some(){None}else if epoch!=self.epoch{Some(AtomicIdResult::Stale)}else{self.result}}
}
impl<O:OriginalGroup,C:CommittedGroup> Drop for AtomicIdGate<'_,O,C>{fn drop(&mut self){assert!(self.held.is_none()||std::thread::panicking(),"atomic candidate still borrows its original owners")}}

/** 🧪️ Exact native types only; the captured epoch must come from the still-live Store owner. */
pub(super) type AtomicGroupCandidate<'a,M> = AtomicIdGate<'a,semio_os_spr::VerifiedAtomicEdit,Edit<M>>;

#[cfg(test)]
#[path = "atomic-candidate-test.rs"]
mod tests;
