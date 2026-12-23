//! 🫴️ Native snapshot encoding borrows original allocation and independent full ownership authority.
use semio_framework_value::{NativeEncodeControl,RetainedCloneGrant,RetainedAllocationEffect,OriginalRetirementPoll,OriginalRetirementFailure,RetainedWorkPoll,RetirementPollExit,RetirementDemand,record_retirement_work,close_factory_ticket,close_factory_ticket_controlled,close_factory_ticket_original,native_encoding::NativeEncodeEffectState};
use super::{NativeSnapshotBodyWallet,NativeSnapshotFailure,NativeSnapshotAllocationFailure};
#[path="🧾️settlement/🦀️.rs"]
mod settlement;
pub use settlement::NativeSnapshotEncodeSettlement;
#[path="📦️octets/🦀️.rs"]
mod octets;
/// 🎟️ Keeps the original caller's five-field grant immutable beside its cumulative native owner.
pub struct NativeSnapshotEncodeOwner<'owner,'control>{native:&'owner mut NativeEncodeControl<'control>,grant:RetainedCloneGrant,progress:RetainedCloneProgress,wallet:Option<&'owner mut RetainedCloneProgress>,pending:Option<&'owner mut Option<Box<dyn ErasedSnapshotRetirement>>>}
impl<'owner,'control> NativeSnapshotEncodeOwner<'owner,'control>{
 pub(super) fn borrowed_pending(native:&'owner mut NativeEncodeControl<'control>,grant:RetainedCloneGrant,wallet:&'owner mut RetainedCloneProgress,pending:Option<&'owner mut Option<Box<dyn ErasedSnapshotRetirement>>>)->Self{let mut owner=Self::borrowed(native,grant,wallet);owner.pending=pending;owner}
 pub(super) fn with_io<T,E:Into<NativeSnapshotFailure>>(&mut self,operation:impl FnOnce(&mut super::IoRunControl<'_,'control>)->RetainedWorkOutcome<T,E>)->RetainedWorkOutcome<T,NativeSnapshotFailure>{let mut run=super::IoRunControl::borrowed_encoding(self.native,self.grant,&mut self.progress,self.pending.as_deref_mut());let turn=operation(&mut run);RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work}}
 pub(super) fn with_io_companion<T,E:Into<NativeSnapshotFailure>>(&mut self,decode:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'control>,operation:impl FnOnce(&mut super::IoRunControl<'_,'control>)->RetainedWorkOutcome<T,E>)->RetainedWorkOutcome<T,NativeSnapshotFailure>{let mut run=super::IoRunControl::borrowed_native(decode,self.native,self.grant,&mut self.progress,self.pending.as_deref_mut(),super::IoNativeDirection::Encode);let turn=operation(&mut run);RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work}}
 /// 🧲️ Requires original native authority and an independently supplied full physical grant.
 pub fn new(native:&'owner mut NativeEncodeControl<'control>,grant:RetainedCloneGrant)->Self{Self{native,grant,progress:RetainedCloneProgress::default(),wallet:None,pending:None}}
 /// 🔗️ Reborrows the caller's existing physical wallet without resetting its accepted receipts.
 pub(super) fn borrowed(native:&'owner mut NativeEncodeControl<'control>,grant:RetainedCloneGrant,wallet:&'owner mut RetainedCloneProgress)->Self{let progress=*wallet;Self{native,grant,progress,wallet:Some(wallet),pending:None}}
 /// 📏️ Returns the exact original grant without promoting descriptive demands into authority.
 pub fn grant(&self)->RetainedCloneGrant{self.grant}
 /// 🧮 Returns unspent authority from the original caller's cumulative physical receipts.
 pub fn remaining_grant(&self)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:self.grant.maximum_items.saturating_sub(self.progress.copied_items),maximum_copy_bytes:self.grant.maximum_copy_bytes.saturating_sub(self.progress.copied_bytes),maximum_capacity_bytes:self.grant.maximum_capacity_bytes.saturating_sub(self.progress.retained_capacity_bytes),maximum_release_bytes:self.grant.maximum_release_bytes.saturating_sub(self.progress.released_bytes),maximum_depth:self.grant.maximum_depth}}
 /// 🧾 Observes only receipts accepted from actual owner turns.
 pub fn progress(&self)->RetainedCloneProgress{self.progress}
 /// 🔐 Refuses an overflowing or ungranted receipt before mutating the original wallet.
 pub fn record_progress(&mut self,progress:RetainedCloneProgress)->Result<(),ValueError>{let admitted=self.progress.fits(self.grant)&&progress.fits(self.remaining_grant());self.progress=self.progress.checked_add(progress).map_err(|error|error.with_retained_progress(progress))?;if !admitted{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot encoding receipt exceeds original grant").with_retained_progress(progress))}Ok(())}

 /// 🔭️ Reborrows the same original callback, allocation port and cumulative native receipt.
 pub fn native(&mut self)->&mut NativeEncodeControl<'control>{self.native}
 /// 💻️ Keeps actual parent custody and accepted receipts through original native scopes.
 pub fn scoped_native<O,E:Into<NativeSnapshotFailure>>(&mut self,maximum:usize,observer:&mut dyn FnMut(semio_framework_value::native_encoding::NativeEncodeProgress)->bool,operation:impl FnOnce(&mut NativeSnapshotEncodeOwner<'_,'_>)->RetainedWorkOutcome<O,E>)->RetainedWorkOutcome<O,NativeSnapshotFailure>{
  let grant=self.grant;let wallet=&mut self.progress;let pending=self.pending.as_deref_mut();let mut work=0;
  let result=self.native.scoped_maximum(maximum,|native|native.scoped_observer(observer,|native|{let mut original=NativeSnapshotEncodeOwner::borrowed(native,grant,wallet);original.pending=pending;let turn=operation(&mut original);work=turn.work;turn.result.map_err(Into::into)}));
  RetainedWorkOutcome{result:result.map_err(|error:NativeSnapshotFailure|error.with_retained_progress(self.progress)),work}
 }

}


impl Drop for NativeSnapshotEncodeOwner<'_, '_>{fn drop(&mut self){if let Some(wallet)=self.wallet.as_deref_mut(){*wallet=self.progress;}}}

use semio_framework_value::{ValueError,ValueRefusalKind,ErasedSnapshotRetirement,retirement::{RetireOwned,controlled::ControlledRetirement},retained_clone::{RetainedCloneStep,RetainedCloneProgress},RetainedWorkOutcome};
use semio_framework_value_native_owned::native_decoding::owned::native_reply_poll;
type SnapshotReply<'r>=semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>;
type SnapshotReplyComplete<'r>=semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>;
pub(crate) struct NativeSnapshotReceiving<T:RetireOwned,O:RetireOwned>{pending:std::mem::ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,intermediate:ControlledRetirement<Option<T>>,action_marker:super::NativeSnapshotEffectProgress,action_failure:Option<NativeSnapshotFailure>,unwind_failure:Option<ControlledRetirement<NativeSnapshotFailure>>,output:ControlledRetirement<Option<O>>}
fn settled(result:Result<RetainedCloneStep,OriginalRetirementFailure>)->OriginalRetirementPoll{RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:0})}
fn absorb(poll:OriginalRetirementPoll,work:&mut u128)->Result<RetainedCloneStep,RetirementPollExit>{let turn=RetirementPollExit::settled(poll)?;*work+=turn.work;turn.result.map_err(RetirementPollExit::from)}
impl<T:RetireOwned,O:RetireOwned> NativeSnapshotReceiving<T,O>{
 fn terminal_pending(&self)->bool{self.pending.as_ref().is_some_and(|pending|pending.terminal_is_empty())}
 fn action_pending(&self)->bool{self.pending.is_none()&&self.intermediate.terminal_is_empty()&&self.unwind_failure.as_ref().is_none_or(|failure|failure.terminal_is_empty())&&self.action_failure.is_some()}
 fn active(&self)->&dyn ErasedSnapshotRetirement{if let Some(pending)=self.pending.as_ref(){pending.as_ref()}else if !self.intermediate.terminal_is_empty(){&self.intermediate}else if let Some(failure)=self.unwind_failure.as_ref().filter(|failure|!failure.terminal_is_empty()){failure}else{&self.output}}
}
impl<T:RetireOwned,O:RetireOwned> ErasedSnapshotRetirement for NativeSnapshotReceiving<T,O>{
 fn visit_original(&mut self,identity:std::any::TypeId,visitor:&mut dyn FnMut(&mut dyn std::any::Any))->bool{if let Some(pending)=self.pending.as_mut(){return pending.visit_original(identity,visitor)}if identity!=std::any::TypeId::of::<(T,O)>(){return false}match self.intermediate.original_mut(){Some(frame)=>{visitor(frame);true},None=>false}}
    fn next_demand(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{if self.terminal_is_empty(){return Ok(Default::default())}if self.action_pending(){return Ok(semio_framework_value::RetirementDemand{depth:2,..Default::default()})}let mut demand=if let Some(pending)=self.pending.as_ref(){semio_framework_value::factory_ticket_demands(pending,body)?}else{self.active().next_demand(body)?};demand.depth=demand.depth.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"snapshot receiving child depth overflow"))?;Ok(demand)}
 fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{if self.terminal_is_empty(){Ok(0)}else if self.terminal_pending()||self.action_pending(){Ok(1)}else{self.active().next_computational_work(body)}}
 fn requires_original_control(&self)->bool{true}
 fn close_step_controlled(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,control:&mut dyn semio_framework_value::OriginalRetirementControl)->OriginalRetirementPoll{
  let grant=effect.grant();
  if !self.terminal_is_empty()&&control.failure_storage_pool().is_empty(){return semio_framework_value::refill_original_failure_storage(control,grant)}
  let demand=match self.next_demand(grant.maximum_copy_bytes){Ok(demand)=>demand,Err(error)=>return settled(Err(error.into()))};
  if self.terminal_is_empty(){return settled(Ok(RetainedCloneStep::Complete(Default::default())))}
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return settled(Ok(RetainedCloneStep::Progress(Default::default())))}
  let mut child=grant;child.maximum_depth=child.maximum_depth.saturating_sub(1);
  if self.pending.is_some(){return close_factory_ticket_controlled(&mut self.pending,body,&mut effect.nested(child),control)}
  if !self.intermediate.terminal_is_empty()&&ErasedSnapshotRetirement::requires_original_control(&self.intermediate){return ErasedSnapshotRetirement::close_step_controlled(&mut self.intermediate,body,&mut effect.nested(child),control)}
  if self.intermediate.terminal_is_empty(){if let Some(failure)=self.unwind_failure.as_mut().filter(|failure|!failure.terminal_is_empty()&&ErasedSnapshotRetirement::requires_original_control(&**failure)){return ErasedSnapshotRetirement::close_step_controlled(failure,body,&mut effect.nested(child),control)}}
  if self.intermediate.terminal_is_empty()&&self.unwind_failure.as_ref().is_none_or(|failure|failure.terminal_is_empty())&&self.action_failure.is_none()&&!self.output.terminal_is_empty()&&ErasedSnapshotRetirement::requires_original_control(&self.output){return ErasedSnapshotRetirement::close_step_controlled(&mut self.output,body,&mut effect.nested(child),control)}
  match self.next_computational_work(grant.maximum_copy_bytes){Ok(work)=>if work>effect.maximum_work_units(){return settled(Ok(RetainedCloneStep::Progress(Default::default())))},Err(error)=>return settled(Err(error.into()))}
  if let Err(error)=control.charge(demand.capacity_bytes){return settled(Err(error.into()))}
  self.close_step(body,effect)
 }
 fn close_original_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  let grant=effect.grant();
  if !self.terminal_is_empty()&&original.failure_storage_pool().is_empty(){return semio_framework_value::refill_original_failure_storage(original,grant)}
  let demand=match self.next_demand(grant.maximum_copy_bytes){Ok(demand)=>demand,Err(error)=>return settled(Err(error.into()))};
  if self.terminal_is_empty(){return settled(Ok(RetainedCloneStep::Complete(Default::default())))}
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return settled(Ok(RetainedCloneStep::Progress(Default::default())))}
  let mut child=grant;child.maximum_depth=child.maximum_depth.saturating_sub(1);
  if self.pending.is_some(){return close_factory_ticket_original(&mut self.pending,original,body,&mut effect.nested(child))}
  if !self.intermediate.terminal_is_empty()&&ErasedSnapshotRetirement::requires_original_control(&self.intermediate){return ErasedSnapshotRetirement::close_original_step(&mut self.intermediate,original,body,&mut effect.nested(child))}
  if self.intermediate.terminal_is_empty(){if let Some(failure)=self.unwind_failure.as_mut().filter(|failure|!failure.terminal_is_empty()&&ErasedSnapshotRetirement::requires_original_control(&**failure)){return ErasedSnapshotRetirement::close_original_step(failure,original,body,&mut effect.nested(child))}}
  if self.intermediate.terminal_is_empty()&&self.unwind_failure.as_ref().is_none_or(|failure|failure.terminal_is_empty())&&self.action_failure.is_none()&&!self.output.terminal_is_empty()&&ErasedSnapshotRetirement::requires_original_control(&self.output){return ErasedSnapshotRetirement::close_original_step(&mut self.output,original,body,&mut effect.nested(child))}
  match self.next_computational_work(grant.maximum_copy_bytes){Ok(work)=>if work>effect.maximum_work_units(){return settled(Ok(RetainedCloneStep::Progress(Default::default())))},Err(error)=>return settled(Err(error.into()))}
  if let Err(error)=original.charge(demand.capacity_bytes){return settled(Err(error.into()))}
  self.close_step(body,effect)
 }
 fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  let grant=effect.grant();let mut work=0u128;
  let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
   if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}
   if grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
   if grant.maximum_depth<self.next_depth_demand()?{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"snapshot receiving child exceeds parent depth").into())}
   let mut child=grant;child.maximum_depth=child.maximum_depth.saturating_sub(1);
   if self.pending.is_some(){absorb(close_factory_ticket(&mut self.pending,body,&mut effect.nested(child)),&mut work)}
   else if !self.intermediate.terminal_is_empty(){absorb(self.intermediate.step(body,&mut effect.nested(child)),&mut work)}
   else if let Some(failure)=self.unwind_failure.as_mut().filter(|failure|!failure.terminal_is_empty()){absorb(failure.step(body,&mut effect.nested(child)),&mut work)}
   else if self.action_failure.is_some(){let Some(failure)=self.action_failure.take()else{return Err(ValueError::invariant("snapshot receiving action failure absent").into())};self.unwind_failure=Some(ControlledRetirement::retain(failure));match record_retirement_work(effect,1){Ok(units)=>work+=units,Err((error,units))=>{work+=units;return Err(error.into())}}Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
   else{absorb(self.output.step(body,&mut effect.nested(child)),&mut work)}
  })();
  RetirementPollExit::finish(result,work)
 }
 fn close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:SnapshotReply<'r>)->Result<SnapshotReplyComplete<'r>,ValueError>{Ok(native_reply_poll(Self::close_step(self,body,effect),reply))}
 fn recover_close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:SnapshotReply<'r>)->Result<SnapshotReplyComplete<'r>,ValueError>{self.close_into(body,effect,reply)}
 fn close_original_into<'r>(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:SnapshotReply<'r>)->Result<SnapshotReplyComplete<'r>,ValueError>{Ok(native_reply_poll(Self::close_original_step(self,original,body,effect),reply))}
 fn recover_close_original_into<'r>(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:SnapshotReply<'r>)->Result<SnapshotReplyComplete<'r>,ValueError>{self.close_original_into(original,body,effect,reply)}
 fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{self.terminal_is_empty().then(||unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
 fn terminal_is_empty(&self)->bool{self.pending.is_none()&&self.intermediate.terminal_is_empty()&&self.action_failure.is_none()&&self.unwind_failure.as_ref().is_none_or(|failure|failure.terminal_is_empty())&&self.output.terminal_is_empty()}
 fn next_copy_byte_demand(&self)->Result<usize,ValueError>{if self.action_pending(){return Ok(0)}if let Some(pending)=self.pending.as_ref(){return Ok(semio_framework_value::factory_ticket_demands(pending,0)?.copy_bytes)}self.active().next_copy_byte_demand()}
 fn next_capacity_byte_demand(&self,copy:usize)->Result<usize,ValueError>{if self.action_pending(){return Ok(0)}if let Some(pending)=self.pending.as_ref(){return Ok(semio_framework_value::factory_ticket_demands(pending,copy)?.capacity_bytes)}self.active().next_capacity_byte_demand(copy)}
 fn next_release_byte_demand(&self)->Result<usize,ValueError>{if self.action_pending(){return Ok(0)}if let Some(pending)=self.pending.as_ref(){return Ok(semio_framework_value::factory_ticket_demands(pending,0)?.release_bytes)}self.active().next_release_byte_demand()}
 fn next_depth_demand(&self)->Result<usize,ValueError>{if self.terminal_is_empty(){return Ok(0)}if self.action_pending(){return Ok(2)}let depth=if let Some(pending)=self.pending.as_ref(){semio_framework_value::factory_ticket_demands(pending,0)?.depth}else{self.active().next_depth_demand()?};depth.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"snapshot receiving child depth overflow"))}
}
pub(super) trait SnapshotAdmission:Sized{
 fn quote_frame(&mut self,demand:semio_framework_value::RetirementDemand)->Result<Option<RetainedCloneGrant>,ValueError>;
 fn submit_frame(&mut self,grant:RetainedCloneGrant,progress:RetainedCloneProgress)->Result<(),ValueError>;
 fn checkpoint(&mut self)->Result<(),ValueError>;
 fn transitions(&self)->u64;
 fn prepare_action(&mut self)->Result<bool,ValueError>;
 fn commit_action(&mut self)->Result<(),ValueError>;
 fn cancel_action(&mut self)->Result<(),ValueError>;
 fn charge(&mut self,bytes:usize)->Result<(),ValueError>;
 fn take_retirement_owner(&mut self)->Option<Box<dyn ErasedSnapshotRetirement>>;
 fn restore_retirement_owner(&mut self,owner:Option<Box<dyn ErasedSnapshotRetirement>>);
 fn park_retirement_owner(&mut self,owner:Box<dyn ErasedSnapshotRetirement>)->Result<(),Box<dyn ErasedSnapshotRetirement>>;
 fn unpark_retirement_owner(&mut self)->Option<Box<dyn ErasedSnapshotRetirement>>;
 fn with_retirement_owner<T,E:From<ValueError>>(&mut self,bytes:usize,operation:impl FnOnce(&mut Self)->(Result<T,E>,Option<Box<dyn ErasedSnapshotRetirement>>))->Result<T,E>; fn retire_effect(&mut self,driver:&mut NativeSnapshotBodyWallet,performed:&mut RetainedCloneProgress,demand:RetirementDemand,maximum_work:u64,operation:&mut dyn FnMut(&mut RetainedAllocationEffect<'_>)->(OriginalRetirementPoll,usize))->(RetainedWorkOutcome<RetainedCloneStep,NativeSnapshotFailure>,RetainedCloneProgress);
}
macro_rules! snapshot_admission{
 ($native:ty,$quote:expr,$submit:expr,$retire:path,$transitions:expr,$park:expr,$unpark:expr)=>{impl SnapshotAdmission for $native{
  fn transitions(&self)->u64{($transitions)()}
  fn quote_frame(&mut self,demand:semio_framework_value::RetirementDemand)->Result<Option<RetainedCloneGrant>,ValueError>{($quote)(self,demand)}
  fn submit_frame(&mut self,grant:RetainedCloneGrant,progress:RetainedCloneProgress)->Result<(),ValueError>{($submit)(self,grant,progress)}
  fn checkpoint(&mut self)->Result<(),ValueError>{<$native>::checkpoint(self)}
  fn prepare_action(&mut self)->Result<bool,ValueError>{<$native>::prepare_work(self,1)}
  fn commit_action(&mut self)->Result<(),ValueError>{<$native>::commit_work(self,1)}
  fn cancel_action(&mut self)->Result<(),ValueError>{<$native>::cancel_work(self)}
  fn charge(&mut self,bytes:usize)->Result<(),ValueError>{<$native>::charge(self,bytes)}
  fn take_retirement_owner(&mut self)->Option<Box<dyn ErasedSnapshotRetirement>>{<$native>::take_retirement_owner(self)}
  fn restore_retirement_owner(&mut self,owner:Option<Box<dyn ErasedSnapshotRetirement>>){<$native>::restore_retirement_owner(self,owner)}
  fn park_retirement_owner(&mut self,owner:Box<dyn ErasedSnapshotRetirement>)->Result<(),Box<dyn ErasedSnapshotRetirement>>{($park)(self,owner)}
  fn unpark_retirement_owner(&mut self)->Option<Box<dyn ErasedSnapshotRetirement>>{($unpark)(self)}
  fn with_retirement_owner<T,E:From<ValueError>>(&mut self,bytes:usize,operation:impl FnOnce(&mut Self)->(Result<T,E>,Option<Box<dyn ErasedSnapshotRetirement>>))->Result<T,E>{<$native>::with_retirement_owner(self,bytes,operation)}
  fn retire_effect(&mut self,driver:&mut NativeSnapshotBodyWallet,performed:&mut RetainedCloneProgress,demand:RetirementDemand,maximum_work:u64,operation:&mut dyn FnMut(&mut RetainedAllocationEffect<'_>)->(OriginalRetirementPoll,usize))->(RetainedWorkOutcome<RetainedCloneStep,NativeSnapshotFailure>,RetainedCloneProgress){$retire(self,driver,performed,demand,maximum_work,operation)}
 }};
}
snapshot_admission!(NativeEncodeControl<'_>,|native:&mut NativeEncodeControl<'_>,demand:semio_framework_value::RetirementDemand|native.construction_grant(demand).map(Some),|native:&mut NativeEncodeControl<'_>,grant:RetainedCloneGrant,progress:RetainedCloneProgress|native.submit_constructed_progress(grant,progress),retire_encode,||0,|_:&mut NativeEncodeControl<'_>,owner:Box<dyn ErasedSnapshotRetirement>|Err(owner),|_:&mut NativeEncodeControl<'_>|None);
snapshot_admission!(semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,|native:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,demand:semio_framework_value::RetirementDemand|{let (grant,mut action)=super::hold_construction(native,demand)?;native.cancel_constructed_action(&mut action)?;Ok(Some(grant))},|native:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,grant:RetainedCloneGrant,progress:RetainedCloneProgress|{if !progress.fits(grant){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"constructed progress exceeds its original grant"))}let demand=RetirementDemand{copy_bytes:progress.copied_bytes,capacity_bytes:progress.retained_capacity_bytes,release_bytes:progress.released_bytes,depth:usize::from(grant.maximum_depth>0)};let (_,mut action)=super::hold_construction(native,demand)?;native.settle_constructed_progress(&mut action,progress)},retire_decode,semio_framework_value_native_owned::native_decoding::NativeDecodeControl::transitions,|native:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,owner:Box<dyn ErasedSnapshotRetirement>|native.park_retirement_owner(owner),|native:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>|native.unpark_retirement_owner());
#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
impl<'owner,'control> NativeSnapshotEncodeOwner<'owner,'control>{
 /// 🧾️ Runs one bounded original encoder effect with caller-retained progress and refusal slots.
 pub fn effect(&mut self,demand:RetainedCloneGrant,progress:&mut super::NativeSnapshotEffectProgress,unwind_failure:&mut Option<NativeSnapshotFailure>,effect:&mut impl FnMut(&mut bool,&mut RetainedCloneProgress)->Result<(),ValueError>)->RetainedWorkOutcome<(),NativeSnapshotFailure>{
  let mut body=super::SnapshotBodyScope{wallet:NativeSnapshotBodyWallet{grant:self.grant,progress:self.progress},progress:&mut self.progress};
  let super::NativeSnapshotEffectProgress{state,failure}=progress;
  body.wallet.encode_effect_in(self.native,demand,None,state,failure,unwind_failure,&mut |performed,physical,_|effect(performed,physical))
 }
 /// 🪢️ Moves one existing owner between caller-retained slots through the original encoder.
 pub fn move_existing<T>(&mut self,source:&mut Option<T>,output:&mut Option<T>,progress:&mut super::NativeSnapshotEffectProgress,unwind_failure:&mut Option<NativeSnapshotFailure>)->RetainedWorkOutcome<(),NativeSnapshotFailure>{
  if source.is_none()||output.is_some(){return RetainedWorkOutcome{work:0,result:Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"snapshot owner transfer requires a source and empty destination").into())}}
  self.effect(RetainedCloneGrant{maximum_items:1,maximum_depth:1,..Default::default()},progress,unwind_failure,&mut |performed,physical|{*output=source.take();*performed=true;*physical=RetainedCloneProgress{copied_items:1,..Default::default()};Ok(())})
 }
 /// 🪑️ Retains the caller's static cursor and accepted output until funded retirement completes.
 pub fn drive_cursor<T:RetireOwned,O:RetireOwned,E:Into<NativeSnapshotFailure>>(&mut self,cursor:&mut Option<T>,output:&mut Option<O>,advance:&mut impl FnMut(&mut T,&mut Option<O>,&mut super::NativeSnapshotEffectProgress,&mut Option<NativeSnapshotFailure>,&mut NativeEncodeControl<'_>,&mut NativeSnapshotBodyWallet)->RetainedWorkOutcome<(),E>)->RetainedWorkOutcome<(),NativeSnapshotFailure>{drive_cursor(self.native,self.grant,&mut self.progress,self.pending.as_deref_mut(),cursor,output,advance)}
 /// 🧾️ Runs a retained cursor with a reborrowed original wallet and callback authority.
 pub fn drive_cursor_receipted<T:RetireOwned,O:RetireOwned,E:Into<NativeSnapshotFailure>>(&mut self,cursor:&mut Option<T>,output:&mut Option<O>,advance:&mut impl FnMut(&mut T,&mut Option<O>,&mut super::NativeSnapshotEffectProgress,&mut Option<NativeSnapshotFailure>,&mut NativeSnapshotEncodeOwner<'_,'control>)->RetainedWorkOutcome<(),E>)->RetainedWorkOutcome<(),NativeSnapshotFailure>{drive_cursor(self.native,self.grant,&mut self.progress,self.pending.as_deref_mut(),cursor,output,&mut |cursor,output,marker,failure,native,body|{let mut owner=NativeSnapshotEncodeOwner::borrowed(native,body.grant,&mut body.progress);advance(cursor,output,marker,failure,&mut owner)})}
 /// ♻️ Releases the empty frame of a completed top-level receive back to this owner's recipient.
 pub fn release_receiving_frame(&mut self)->RetainedWorkOutcome<(),NativeSnapshotFailure>{release_receiving_frame(self.native,self.grant,&mut self.progress)}
 pub fn receive<T:RetireOwned,O:RetireOwned,E:Into<NativeSnapshotFailure>>(&mut self,output:&mut Option<O>,operation:&mut impl FnMut(&mut Option<T>,&mut Option<O>,&mut super::NativeSnapshotEffectProgress,&mut Option<NativeSnapshotFailure>,&mut NativeEncodeControl<'_>,&mut NativeSnapshotBodyWallet)->RetainedWorkOutcome<(),E>)->RetainedWorkOutcome<(),NativeSnapshotFailure>{receive(self.native,self.grant,&mut self.progress,self.pending.as_deref_mut(),output,&mut |slot,result,marker,failure,native,body,_pending|operation(slot,result,marker,failure,native,body))}
 pub fn receive_nested<T:RetireOwned,O:RetireOwned,E:Into<NativeSnapshotFailure>>(&mut self,output:&mut Option<O>,operation:&mut impl FnMut(&mut Option<T>,&mut Option<O>,&mut super::NativeSnapshotEffectProgress,&mut Option<NativeSnapshotFailure>,&mut NativeSnapshotEncodeOwner<'_,'control>)->RetainedWorkOutcome<(),E>)->RetainedWorkOutcome<(),NativeSnapshotFailure>{
  receive(self.native,self.grant,&mut self.progress,self.pending.as_deref_mut(),output,&mut |slot,result,marker,failure,native,body,pending|{let mut original=NativeSnapshotEncodeOwner::borrowed(native,body.grant,&mut body.progress);original.pending=Some(pending);operation(slot,result,marker,failure,&mut original)})
 }
}

fn publication_progress<O>(grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{
 let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<O>>(),..Default::default()};
 if grant.maximum_depth==0{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"snapshot publication requires original metadata depth"))}
 if !progress.fits(grant){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot publication exceeds original item grant"))}
 Ok(progress)
}
fn publish_output<T:RetireOwned,O:RetireOwned,N:SnapshotAdmission>(frame:&mut NativeSnapshotReceiving<T,O>,output:&mut Option<O>,native:&mut N,driver:&mut NativeSnapshotBodyWallet,performed:&mut RetainedCloneProgress,work:&mut u128)->Result<(),NativeSnapshotFailure>{
 let local=driver.remaining_grant();let progress=publication_progress::<O>(local)?;let demand=semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<O>>(),depth:1,..Default::default()};let quote=native.quote_frame(demand)?.unwrap_or(local);publication_progress::<O>(quote)?;
 if output.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"snapshot caller output slot must be empty").into())}
 if !frame.output.original_is_untouched()||frame.output.original().is_none_or(Option::is_none){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"snapshot output lost original ownership").into())}
 native.checkpoint()?;let next=work.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot publication work overflow"))?;if !native.prepare_action()?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot publication requires original work authority").into())}
 *output=frame.output.take_original().flatten();*work=next;let action=native.commit_action();let local=driver.record_progress(progress);*performed=driver.progress();let receipt=native.submit_frame(quote,progress);let mut failure=action.err().map(NativeSnapshotFailure::work_post);
 if let Err(error)=local{failure=Some(match failure{Some(failure)=>failure.with_context_refusal(error),None=>NativeSnapshotFailure::context(error)})}
 if let Err(error)=receipt{failure=Some(match failure{Some(failure)=>failure.with_receipt_refusal(error),None=>NativeSnapshotFailure::receipt(error)})}
 match failure{Some(failure)=>Err(failure),None=>Ok(())}
}

fn report_work(result:Result<(),super::NativeSnapshotFailure>,work:&mut u128,units:u128)->Result<(),super::NativeSnapshotFailure>{
 if let Some(total)=work.checked_add(units){*work=total;return result}
 let refusal=||ValueError::literal(ValueRefusalKind::WorkLimit,"native snapshot work report exceeds its original counter");
 match result{Ok(())=>Err(super::NativeSnapshotFailure::context(refusal())),Err(error)=>{if error.has_direct_context_refusal(){Err(error)}else{Err(error.with_context_refusal(refusal()))}}}
}
fn post(result:Result<(),super::NativeSnapshotFailure>,driver:&mut NativeSnapshotBodyWallet,performed:&mut RetainedCloneProgress,progress:RetainedCloneProgress)->Result<(),super::NativeSnapshotFailure>{
 if result.as_ref().err().is_some_and(|error|error.has_direct_receipt_refusal()){
  driver.progress=driver.progress.checked_add(progress).expect("actual original physical receipts fit address space");*performed=driver.progress();return result
 }
 let receipt=driver.record_progress(progress);*performed=driver.progress();
 match(result,receipt){(result,Ok(()))=>result,(Ok(()),Err(error))=>Err(super::NativeSnapshotFailure::receipt(error)),(Err(primary),Err(error))=>Err(primary.with_receipt_refusal(error))}
}
fn post_frame_birth<N:SnapshotAdmission>(native:&mut N,driver:&mut NativeSnapshotBodyWallet,performed:&mut RetainedCloneProgress,grant:RetainedCloneGrant,bytes:usize)->Result<(),super::NativeSnapshotFailure>{
 let progress=RetainedCloneProgress{copied_items:1,retained_capacity_bytes:bytes,..Default::default()};let action=native.commit_action();let local=driver.record_progress(progress);*performed=driver.progress();let receipt=native.submit_frame(grant,progress);let mut failure=action.err().map(super::NativeSnapshotFailure::work_post);
 if let Err(error)=local{failure=Some(match failure{Some(failure)=>failure.with_context_refusal(error),None=>super::NativeSnapshotFailure::context(error)})}
 if let Err(error)=receipt{failure=Some(match failure{Some(failure)=>failure.with_receipt_refusal(error),None=>super::NativeSnapshotFailure::receipt(error)})}
 match failure{Some(failure)=>Err(failure),None=>Ok(())}
}
fn release_empty_pending<N:SnapshotAdmission>(native:&mut N,pending:&mut Option<Box<dyn ErasedSnapshotRetirement>>,driver:&mut NativeSnapshotBodyWallet,performed:&mut RetainedCloneProgress,work:&mut u128)->Result<(),NativeSnapshotFailure>{
 let Some(owner)=pending.as_ref()else{return Ok(())};
 if !owner.terminal_is_empty(){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot parent retains a nonempty child").into())}
 let bytes=size_of_val(owner.as_ref());let local=driver.remaining_grant();let demand=semio_framework_value::RetirementDemand{release_bytes:bytes,depth:1,..Default::default()};
 if local.maximum_items==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(local,demand){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"empty snapshot child release exceeds original wallet").into())}
 let quote=native.quote_frame(demand)?.unwrap_or(local);if quote.maximum_items==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(quote,demand){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"empty snapshot child release exceeds recipient quote").into())}
 native.checkpoint()?;let next=work.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot child release work overflow"))?;if !native.prepare_action()?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot child release requires original work authority").into())}
 drop(pending.take());*work=next;let progress=RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()};let action=native.commit_action();let local=driver.record_progress(progress);*performed=driver.progress();let receipt=native.submit_frame(quote,progress);let mut failure=action.err().map(NativeSnapshotFailure::work_post);
 if let Err(error)=local{failure=Some(match failure{Some(failure)=>failure.with_context_refusal(error),None=>NativeSnapshotFailure::context(error)})}if let Err(error)=receipt{failure=Some(match failure{Some(failure)=>failure.with_receipt_refusal(error),None=>NativeSnapshotFailure::receipt(error)})}
 match failure{Some(failure)=>Err(failure),None=>Ok(())}
}
fn admission<T:RetireOwned,O:RetireOwned>(remaining:RetainedCloneGrant,parent:Option<&Option<Box<dyn ErasedSnapshotRetirement>>>)->Result<usize,super::NativeSnapshotFailure>{
 if !T::controlled_retirement_supported()||!O::controlled_retirement_supported(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"snapshot receiving fields require original retirement factories").into())}
 if remaining.maximum_items==0{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot receiving frame requires admitted item").into())}
 if remaining.maximum_depth<2{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"snapshot receiving frame requires parent and child depth").into())}
 let bytes=size_of::<NativeSnapshotReceiving<T,O>>();
 if bytes>remaining.maximum_capacity_bytes{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot receiving frame exceeds original capacity grant").into())}
 if bytes>remaining.maximum_release_bytes||size_of::<Option<T>>().max(size_of::<Option<O>>())>remaining.maximum_copy_bytes{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot receiving frame retirement exceeds original physical grant").into())}
 if parent.is_some_and(Option::is_some){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot parent retains its original refused child").into())}
 Ok(bytes)
}
fn retire_inputs<T:RetireOwned,O:RetireOwned,N:SnapshotAdmission>(frame:&mut NativeSnapshotReceiving<T,O>,native:&mut N,driver:&mut NativeSnapshotBodyWallet,performed:&mut RetainedCloneProgress,work:&mut u128,resumable:bool)->Result<(),super::NativeSnapshotFailure>{
 while frame.pending.is_some()||!frame.intermediate.terminal_is_empty(){
  let mut grant=driver.remaining_grant();grant.maximum_depth-=1;
  if grant.maximum_items==0{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot retirement exhausted original item grant").into())}
  let closing_child=frame.pending.is_some();let header=if !closing_child&&frame.intermediate.original_is_untouched(){size_of::<Option<T>>()}else{0};let limit=grant.maximum_copy_bytes.saturating_sub(header);
  let demand=if let Some(child)=frame.pending.as_ref(){semio_framework_value::factory_ticket_demands(child,grant.maximum_copy_bytes)?}else{{let next=frame.intermediate.next_demand(limit)?;semio_framework_value::RetirementDemand{copy_bytes:next.copy_bytes.checked_add(header).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot retirement copy overflow"))?,capacity_bytes:next.capacity_bytes,release_bytes:next.release_bytes,depth:next.depth}}};
  if demand.depth>grant.maximum_depth{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"snapshot retirement exceeds original depth grant").into())}
  if resumable&&!semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand)&&semio_framework_value::retained_clone::retained_clone_grant_admits(driver.grant,demand){return Err(super::NativeSnapshotFailure::suspended())}
  if demand.copy_bytes>grant.maximum_copy_bytes||demand.capacity_bytes>grant.maximum_capacity_bytes||demand.release_bytes>grant.maximum_release_bytes{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot retirement exceeds original physical grant").into())}
  native.checkpoint()?;native.charge(demand.capacity_bytes)?;
  let quote=match frame.pending.as_ref(){Some(child)=>if child.terminal_is_empty(){1}else{child.next_computational_work(grant.maximum_copy_bytes)?},None=>frame.intermediate.next_computational_work(limit)?};
  let pending=&mut frame.pending;let intermediate=&mut frame.intermediate;
  let (turn,progress)=native.retire_effect(driver,performed,demand,quote,&mut |effect|{let poll=if closing_child{close_factory_ticket(&mut *pending,grant.maximum_copy_bytes,effect)}else{intermediate.step(limit,effect)};let copied=if header>0&&!intermediate.original_is_untouched(){header}else{0};(poll,copied)});
  *work=work.checked_add(turn.work).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"native snapshot work report exceeds its original counter"))?;
  let step=turn.result?;
  semio_framework_value::retained_clone::admit_retained_clone_close(grant,step,if closing_child{frame.pending.is_none()}else{frame.intermediate.terminal_is_empty()},"snapshot receiving original")?;
  if progress==RetainedCloneProgress::default()&&turn.work==0&&(frame.pending.is_some()||!frame.intermediate.terminal_is_empty()){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot retirement requires a larger original grant").into())}
 }
 Ok(())
}
fn fold_encode_effect(mut out:NativeSnapshotFailure,effect:semio_framework_value::native_encoding::NativeEncodeEffectFailure)->NativeSnapshotFailure{
 if let Some(error)=effect.primary.or(effect.context).or(effect.invariant).or(effect.physical_invariant).or(effect.capacity_invariant).or(effect.marker_failure).or(effect.local){if out.context_refusal().is_none(){out=out.with_context_refusal(error)}}
 if let Some(error)=effect.physical{if out.receipt_refusal().is_none(){out=out.with_receipt_refusal(error)}}
 if let Some(error)=effect.work.or(effect.work_overrun){out=out.with_work_post(error).unwrap_or_else(|(failure,_)|failure)}
 if let Some(allocation)=effect.allocation{out=out.with_allocation(NativeSnapshotAllocationFailure::Encode(allocation)).unwrap_or_else(|(failure,_)|failure)}
 out
}
fn fold_receiving_effect(failure:semio_framework_value_native_owned::native_decoding::NativeReceivingEffectFailure<OriginalRetirementFailure>)->NativeSnapshotFailure{
 let mut out=match failure.child{Some(child)=>NativeSnapshotFailure::from(child),None=>NativeSnapshotFailure::from(failure.receiving)};
 if let Some(error)=failure.work_refusal{out=out.with_work_post(error).unwrap_or_else(|(failure,_)|failure)}
 if let Some(error)=failure.producer_refusal{out=out.with_settlement_refusal(error).unwrap_or_else(|(failure,_)|failure)}
 out
}
/// 🪝️ Runs one retirement turn as an original producer action so every close owner finds its invocation.
fn invoked(effect:&mut RetainedAllocationEffect<'_>,operation:&mut dyn FnMut(&mut RetainedAllocationEffect<'_>)->(OriginalRetirementPoll,usize))->(OriginalRetirementPoll,usize){
 let mut out=None;
 let driven=semio_framework_value_control_contract::with_original_invocation(None,effect,&mut |effect|{out=Some(operation(effect))});
 match(out,driven){(Some(out),_)=>out,(None,Err(error))=>(settled(Err(error.into())),0),(None,Ok(()))=>(settled(Err(ValueError::invariant("snapshot retirement call absent").into())),0)}
}
fn pending_retirement()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"snapshot retirement awaits an unfinished original reply")}
fn retire_encode(native:&mut NativeEncodeControl<'_>,driver:&mut NativeSnapshotBodyWallet,performed:&mut RetainedCloneProgress,demand:RetirementDemand,_maximum_work:u64,operation:&mut dyn FnMut(&mut RetainedAllocationEffect<'_>)->(OriginalRetirementPoll,usize))->(RetainedWorkOutcome<RetainedCloneStep,NativeSnapshotFailure>,RetainedCloneProgress){
 let remaining=driver.remaining_grant();let selected=RetainedCloneGrant{maximum_items:remaining.maximum_items,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
 let mut state=NativeEncodeEffectState::default();let mut failure=None;let mut child:Option<semio_framework_value::OriginalRetirementOutcome>=None;let mut posted=RetainedCloneProgress::default();
 let mut run=|physical:&mut RetainedCloneProgress,effect:&mut RetainedAllocationEffect<'_>|->Result<(),ValueError>{
  let(poll,extra)=invoked(effect,&mut *operation);
  match RetirementPollExit::settled(poll){
   Ok(turn)=>{let step=turn.result.as_ref().map(|step|step.progress()).unwrap_or_else(|error|error.retained_progress());*physical=RetainedCloneProgress{copied_bytes:step.copied_bytes.checked_add(extra).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot retirement header copy overflow"))?,..step};posted=*physical;child=Some(turn);Ok(())},
   Err(_)=>Err(pending_retirement()),
  }
 };
 let turn=native.effect_allocated(driver.grant,&mut driver.progress,selected,(demand.capacity_bytes!=0).then_some(demand.capacity_bytes),&mut state.view(),&mut failure,&mut run);*performed=driver.progress;
 let outcome=match(turn.result,child){
  (Ok(Some(())),Some(child))=>RetainedWorkOutcome{work:turn.work,result:child.result.map_err(NativeSnapshotFailure::from)},
  (Ok(_),_)=>RetainedWorkOutcome{work:turn.work,result:Err(pending_retirement().into())},
  (Err(effect),Some(child))=>RetainedWorkOutcome{work:turn.work,result:Err(match child.result{Err(error)=>fold_encode_effect(NativeSnapshotFailure::from(error),effect),Ok(_)=>NativeSnapshotFailure::from_encode_effect(effect,driver.progress)})},
  (Err(effect),None)=>RetainedWorkOutcome{work:turn.work,result:Err(NativeSnapshotFailure::from_encode_effect(effect,driver.progress))},
 };
 (outcome,posted)
}
fn retire_decode(native:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,driver:&mut NativeSnapshotBodyWallet,performed:&mut RetainedCloneProgress,demand:RetirementDemand,maximum_work:u64,operation:&mut dyn FnMut(&mut RetainedAllocationEffect<'_>)->(OriginalRetirementPoll,usize))->(RetainedWorkOutcome<RetainedCloneStep,NativeSnapshotFailure>,RetainedCloneProgress){
 use semio_framework_value_native_owned::native_decoding::{NativeReceivingEffect,NativeReceivingEffectPoll};
 let mut frame=NativeReceivingEffect::<OriginalRetirementFailure>::default();let mut extra=0usize;
 let poll=native.receive_effect(demand,maximum_work,&mut frame,|_,effect|{let(poll,copied)=invoked(effect,&mut *operation);extra=copied;match RetirementPollExit::settled(poll){Ok(turn)=>turn,Err(_)=>RetainedWorkOutcome{result:Err(OriginalRetirementFailure::from(pending_retirement())),work:0}}});
 match poll{
  Err(error)=>(RetainedWorkOutcome{work:0,result:Err(error.into())},RetainedCloneProgress::default()),
  Ok(NativeReceivingEffectPoll::Pending{work})=>{let progress=RetainedCloneProgress{copied_bytes:extra,..Default::default()};let result=post(Err(pending_retirement().into()),driver,performed,progress).and_then(|()|Err(pending_retirement().into()));(RetainedWorkOutcome{work,result},progress)},
  Ok(NativeReceivingEffectPoll::Complete(turn))=>{
   let step=turn.result.as_ref().map(|step|step.progress()).unwrap_or_else(|error|error.retained_progress());let progress=RetainedCloneProgress{copied_bytes:step.copied_bytes.saturating_add(extra),..step};
   let mut value=None;let result=turn.result.map(|step|{value=Some(step)}).map_err(fold_receiving_effect);
   let result=post(result,driver,performed,progress).and_then(|()|value.ok_or_else(||NativeSnapshotFailure::from(ValueError::invariant("completed snapshot retirement step absent"))));
   (RetainedWorkOutcome{work:turn.work,result},progress)
  }
 }
}
enum FrameExit{Output,Unwind(Box<dyn std::any::Any+Send>)}
pub(super) fn receive<T:RetireOwned,O:RetireOwned,N:SnapshotAdmission,E:Into<super::NativeSnapshotFailure>>(native:&mut N,original_grant:RetainedCloneGrant,performed:&mut RetainedCloneProgress,parent:Option<&mut Option<Box<dyn ErasedSnapshotRetirement>>>,output:&mut Option<O>,operation:&mut impl FnMut(&mut Option<T>,&mut Option<O>,&mut super::NativeSnapshotEffectProgress,&mut Option<NativeSnapshotFailure>,&mut N,&mut NativeSnapshotBodyWallet,&mut Option<Box<dyn ErasedSnapshotRetirement>>)->RetainedWorkOutcome<(),E>)->RetainedWorkOutcome<(),super::NativeSnapshotFailure>{receive_with(native,original_grant,performed,parent,false,output,operation)}
/// ⏸️ Runs the receiving frame over any number of turns: a suspended frame is parked beside the return slot with its partial slot, and the next call with the same owner resumes that very frame.
pub(super) fn receive_with<T:RetireOwned,O:RetireOwned,N:SnapshotAdmission,E:Into<super::NativeSnapshotFailure>>(native:&mut N,original_grant:RetainedCloneGrant,performed:&mut RetainedCloneProgress,mut parent:Option<&mut Option<Box<dyn ErasedSnapshotRetirement>>>,resumable:bool,output:&mut Option<O>,operation:&mut impl FnMut(&mut Option<T>,&mut Option<O>,&mut super::NativeSnapshotEffectProgress,&mut Option<NativeSnapshotFailure>,&mut N,&mut NativeSnapshotBodyWallet,&mut Option<Box<dyn ErasedSnapshotRetirement>>)->RetainedWorkOutcome<(),E>)->RetainedWorkOutcome<(),super::NativeSnapshotFailure>{
 let resumable=resumable&&parent.is_none();
 let mut work=0_u128;let mut driver=NativeSnapshotBodyWallet{grant:original_grant,progress:*performed};
 let result=(||{
  if output.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"snapshot caller output slot must be empty").into())}
  if resumable{if let Some(parked)=native.unpark_retirement_owner(){return resume_frame::<T,O,N,E>(native,parked,&mut driver,performed,&mut work,output,operation)}}
  if let Some(pending)=parent.as_deref_mut(){release_empty_pending(native,pending,&mut driver,performed,&mut work)?;}
  let frame_bytes=admission::<T,O>(driver.remaining_grant(),parent.as_deref())?;
  let local=driver.remaining_grant();let demand=semio_framework_value::RetirementDemand{capacity_bytes:frame_bytes,depth:1,..Default::default()};
  let frame_grant=match native.quote_frame(demand)?{Some(original)=>original,None=>local};
  if frame_grant.maximum_items==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(frame_grant,demand){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot frame exceeds original recipient quote").into())}
  native.checkpoint()?;if !native.prepare_action()?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot frame requires original work authority").into())}
  let mut born=false;
  let mut construct=|native:&mut N|{
   let mut frame=Box::new(NativeSnapshotReceiving{pending:std::mem::ManuallyDrop::new(None),intermediate:ControlledRetirement::new(None::<T>).ok().unwrap(),action_marker:Default::default(),action_failure:None,unwind_failure:None,output:ControlledRetirement::new(None::<O>).ok().unwrap()});
   born=true;work=work.saturating_add(1);
   let result:Result<FrameExit,super::NativeSnapshotFailure>=(||{
    post_frame_birth(native,&mut driver,performed,frame_grant,frame_bytes)?;
    run_frame(&mut frame,native,&mut driver,performed,&mut work,output,resumable,operation)
   })();
   match result{Ok(FrameExit::Output)=>(Ok(FrameExit::Output),Some(frame as Box<dyn ErasedSnapshotRetirement>)),Ok(FrameExit::Unwind(payload))=>(Ok(FrameExit::Unwind(payload)),Some(frame as Box<dyn ErasedSnapshotRetirement>)),Err(error)=>(Err(error),Some(frame as Box<dyn ErasedSnapshotRetirement>))}
  };
  let result:Result<FrameExit,super::NativeSnapshotFailure>=if let Some(parent)=parent{match native.checkpoint().and_then(|_|native.charge(frame_bytes)){Ok(())=>{let(result,pending)=construct(native);*parent=pending;result},Err(error)=>{drop(construct);Err(error.into())}}}else{native.with_retirement_owner(frame_bytes,construct)};
  if !born{if let Err(cancel)=native.cancel_action(){return match result{Ok(_)=>Err(cancel.into()),Err(error)=>Err(error.with_context_refusal(cancel))}}}
  park_if_suspended(native,result)
 })();
 let result=match result{Ok(FrameExit::Output)=>Ok(()),Ok(FrameExit::Unwind(payload))=>std::panic::resume_unwind(payload),Err(error)=>Err(error)};
 RetainedWorkOutcome{result:result.map_err(|error:super::NativeSnapshotFailure|error.with_retained_progress(*performed)),work}
}
/// 🚀️ Runs the caller's operation on one frame, then retires its inputs and publishes its output; a spent item grant suspends instead of failing when the owner resumes.
fn run_frame<T:RetireOwned,O:RetireOwned,N:SnapshotAdmission,E:Into<super::NativeSnapshotFailure>>(frame:&mut NativeSnapshotReceiving<T,O>,native:&mut N,driver:&mut NativeSnapshotBodyWallet,performed:&mut RetainedCloneProgress,work:&mut u128,output:&mut Option<O>,resumable:bool,operation:&mut impl FnMut(&mut Option<T>,&mut Option<O>,&mut super::NativeSnapshotEffectProgress,&mut Option<NativeSnapshotFailure>,&mut N,&mut NativeSnapshotBodyWallet,&mut Option<Box<dyn ErasedSnapshotRetirement>>)->RetainedWorkOutcome<(),E>)->Result<FrameExit,super::NativeSnapshotFailure>{
 if frame.intermediate.original_is_untouched(){
  let mut grant=driver.remaining_grant();grant.maximum_depth=grant.maximum_depth.saturating_sub(1);let mut body=NativeSnapshotBodyWallet::new(grant);
  let turn=match std::panic::catch_unwind(std::panic::AssertUnwindSafe(||operation(frame.intermediate.original_mut().unwrap(),frame.output.original_mut().unwrap(),&mut frame.action_marker,&mut frame.action_failure,native,&mut body,&mut frame.pending))){
   Ok(turn)=>turn,
   Err(payload)=>{if let Err(error)=post(Ok(()),driver,performed,body.progress()){frame.unwind_failure=Some(ControlledRetirement::retain(error));}return Ok(FrameExit::Unwind(payload))}
  };
  let result=turn.result.map_err(Into::into);
  let result=report_work(result,work,turn.work);post(result,driver,performed,body.progress())?;
 }
 let spent=|driver:&NativeSnapshotBodyWallet,error:super::NativeSnapshotFailure|if resumable&&driver.remaining_grant().maximum_items==0{super::NativeSnapshotFailure::suspended()}else{error};
 if let Err(error)=retire_inputs(frame,native,driver,performed,work,resumable){return Err(spent(driver,error))}
 if let Err(error)=publish_output(frame,output,native,driver,performed,work){return Err(spent(driver,error))}
 Ok(FrameExit::Output)
}
/// ▶️ Re-enters a parked suspended frame of this exact slot and output type; a foreign or blocked frame stays parked untouched.
fn resume_frame<T:RetireOwned,O:RetireOwned,N:SnapshotAdmission,E:Into<super::NativeSnapshotFailure>>(native:&mut N,parked:Box<dyn ErasedSnapshotRetirement>,driver:&mut NativeSnapshotBodyWallet,performed:&mut RetainedCloneProgress,work:&mut u128,output:&mut Option<O>,operation:&mut impl FnMut(&mut Option<T>,&mut Option<O>,&mut super::NativeSnapshotEffectProgress,&mut Option<NativeSnapshotFailure>,&mut N,&mut NativeSnapshotBodyWallet,&mut Option<Box<dyn ErasedSnapshotRetirement>>)->RetainedWorkOutcome<(),E>)->Result<FrameExit,super::NativeSnapshotFailure>{
 if !(&*parked as &dyn std::any::Any).is::<NativeSnapshotReceiving<T,O>>(){
  let _=native.park_retirement_owner(parked);
  return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"a different suspended snapshot frame is parked in this decoder").into())
 }
 let frame=(parked as Box<dyn std::any::Any>).downcast::<NativeSnapshotReceiving<T,O>>().ok().expect("parked frame type was checked");
 let mut slot=Some(frame);
 let result:Result<FrameExit,super::NativeSnapshotFailure>=native.with_retirement_owner(0,|native|{
  let mut frame=slot.take().expect("resumed frame is present");
  let result=run_frame(&mut frame,native,driver,performed,work,output,true,operation);
  (result,Some(frame as Box<dyn ErasedSnapshotRetirement>))
 });
 if let Some(frame)=slot.take(){
  let _=native.park_retirement_owner(frame);
  return Err(match result{Err(error)=>error,Ok(_)=>super::NativeSnapshotFailure::suspended()})
 }
 park_if_suspended(native,result)
}
/// ⏸️ Moves a just-suspended frame from the single return slot to the parking slot so other receivers keep the return slot.
fn park_if_suspended<N:SnapshotAdmission>(native:&mut N,result:Result<FrameExit,super::NativeSnapshotFailure>)->Result<FrameExit,super::NativeSnapshotFailure>{
 match result{
  Err(error) if error.is_suspended()=>{
   let Some(owner)=native.take_retirement_owner()else{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"suspended snapshot frame lost its owner").into())};
   match native.park_retirement_owner(owner){Ok(())=>Err(error),Err(owner)=>{native.restore_retirement_owner(Some(owner));Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"another suspended snapshot frame is already parked").into())}}
  }
  other=>other,
 }
}
/// 🧹️ Closes a parked suspended frame under the decoder's original control, as many items as the grant funds; `true` once no parked frame remains.
pub(super) fn abandon_parked<N:SnapshotAdmission>(native:&mut N,original_grant:RetainedCloneGrant,performed:&mut RetainedCloneProgress)->RetainedWorkOutcome<bool,super::NativeSnapshotFailure>{
 let mut work=0_u128;let mut driver=NativeSnapshotBodyWallet{grant:original_grant,progress:*performed};
 let result=(||{
  let Some(parked)=native.unpark_retirement_owner()else{return Ok(true)};
  let mut pending=Some(parked);
  let outcome=(||->Result<bool,super::NativeSnapshotFailure>{
   while pending.is_some(){
    let mut grant=driver.remaining_grant();if grant.maximum_items==0||grant.maximum_depth==0{return Ok(false)}grant.maximum_depth-=1;
    let demand=semio_framework_value::factory_ticket_demands(pending.as_ref().expect("parked frame is present"),grant.maximum_copy_bytes)?;
    if demand.depth>grant.maximum_depth||demand.copy_bytes>grant.maximum_copy_bytes||demand.capacity_bytes>grant.maximum_capacity_bytes||demand.release_bytes>grant.maximum_release_bytes{return Ok(false)}
    native.checkpoint()?;native.charge(demand.capacity_bytes)?;
    let quote={let child=pending.as_ref().expect("parked frame is present");if child.terminal_is_empty(){1}else{child.next_computational_work(grant.maximum_copy_bytes)?}};
    let slot=&mut pending;
    let (turn,progress)=native.retire_effect(&mut driver,performed,demand,quote,&mut |effect|(close_factory_ticket(&mut *slot,grant.maximum_copy_bytes,effect),0));
    work=work.checked_add(turn.work).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"native snapshot work report exceeds its original counter"))?;
    let step=turn.result?;
    semio_framework_value::retained_clone::admit_retained_clone_close(grant,step,pending.is_none(),"snapshot abandoned frame")?;
    if progress==RetainedCloneProgress::default()&&turn.work==0&&pending.is_some(){return Ok(false)}
   }
   Ok(true)
  })();
  if let Some(rest)=pending{if let Err(rest)=native.park_retirement_owner(rest){native.restore_retirement_owner(Some(rest))}}
  outcome
 })();
 RetainedWorkOutcome{result:result.map_err(|error:super::NativeSnapshotFailure|error.with_retained_progress(*performed)),work}
}
/// ♻️ Hands a completed receive's empty frame back so the owner may validate or receive again in a later turn.
pub(super) fn release_receiving_frame<N:SnapshotAdmission>(native:&mut N,original_grant:RetainedCloneGrant,performed:&mut RetainedCloneProgress)->RetainedWorkOutcome<(),super::NativeSnapshotFailure>{
 let mut work=0_u128;let mut driver=NativeSnapshotBodyWallet{grant:original_grant,progress:*performed};
 let mut owner=native.take_retirement_owner().filter(|owner|owner.terminal_is_empty());
 let result=release_empty_pending(native,&mut owner,&mut driver,performed,&mut work);native.restore_retirement_owner(owner);
 RetainedWorkOutcome{result:result.map_err(|error|error.with_retained_progress(*performed)),work}
}
/// 🖱️ Original body work is independent of physical items, and every refusal returns its exact original cause.
pub(super) fn drive_cursor<T:RetireOwned,O:RetireOwned,N:SnapshotAdmission,E:Into<super::NativeSnapshotFailure>>(native:&mut N,original_grant:RetainedCloneGrant,performed:&mut RetainedCloneProgress,mut parent:Option<&mut Option<Box<dyn ErasedSnapshotRetirement>>>,cursor:&mut Option<T>,output:&mut Option<O>,advance:&mut impl FnMut(&mut T,&mut Option<O>,&mut super::NativeSnapshotEffectProgress,&mut Option<super::NativeSnapshotFailure>,&mut N,&mut NativeSnapshotBodyWallet)->RetainedWorkOutcome<(),E>)->RetainedWorkOutcome<(),super::NativeSnapshotFailure>{
 let mut work=0_u128;let mut driver=NativeSnapshotBodyWallet{grant:original_grant,progress:*performed};
 let result=(||{
  if output.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"snapshot caller output slot must be empty").into())}
  if cursor.is_none(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"snapshot cursor original is absent").into())}
  if let Some(pending)=parent.as_deref_mut(){release_empty_pending(native,pending,&mut driver,performed,&mut work)?;}
  let frame_bytes=admission::<T,O>(driver.remaining_grant(),parent.as_deref())?;
  let local=driver.remaining_grant();let demand=semio_framework_value::RetirementDemand{capacity_bytes:frame_bytes,depth:1,..Default::default()};
  let frame_grant=match native.quote_frame(demand)?{Some(original)=>original,None=>local};
  if frame_grant.maximum_items==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(frame_grant,demand){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot frame exceeds original recipient quote").into())}
  native.checkpoint()?;if !native.prepare_action()?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot frame requires original work authority").into())}
  let mut born=false;
  let mut construct=|native:&mut N|{
   let mut frame=Box::new(NativeSnapshotReceiving{pending:std::mem::ManuallyDrop::new(None),intermediate:ControlledRetirement::new(None::<T>).ok().unwrap(),action_marker:Default::default(),action_failure:None,unwind_failure:None,output:ControlledRetirement::new(None::<O>).ok().unwrap()});
   born=true;work=work.saturating_add(1);
   let result:Result<FrameExit,super::NativeSnapshotFailure>=(||{
    post_frame_birth(native,&mut driver,performed,frame_grant,frame_bytes)?;
    let copy=size_of::<Option<T>>();let local=driver.remaining_grant();let demand=semio_framework_value::RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
    if local.maximum_items==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(local,demand){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot cursor handoff exceeds original wallet").into())}
    let quote=native.quote_frame(demand)?.unwrap_or(local);
    if quote.maximum_items==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(quote,demand){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot cursor handoff exceeds original recipient quote").into())}
    if frame.intermediate.original().is_none_or(Option::is_some)||cursor.is_none(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"snapshot cursor handoff requires its original and empty frame slot").into())}
    native.checkpoint()?;let next=work.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot cursor handoff work overflow"))?;
    if !native.prepare_action()?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot cursor handoff requires original work").into())}
    *frame.intermediate.original_mut().unwrap()=cursor.take();work=next;
    let physical=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};let action=native.commit_action();let local=driver.record_progress(physical);*performed=driver.progress();let receipt=native.submit_frame(quote,physical);
    let mut failure=action.err().map(super::NativeSnapshotFailure::work_post);
    if let Err(error)=local{failure=Some(match failure{Some(failure)=>failure.with_context_refusal(error),None=>super::NativeSnapshotFailure::context(error)})}
    if let Err(error)=receipt{failure=Some(match failure{Some(failure)=>failure.with_receipt_refusal(error),None=>super::NativeSnapshotFailure::receipt(error)})}
    if let Some(failure)=failure{return Err(failure)}
    loop{
     let mut child=driver.remaining_grant();child.maximum_depth-=1;
     if child.maximum_items==0{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot cursor exhausted original item grant").into())}
     native.checkpoint()?;let epoch=native.transitions();
     let mut body=NativeSnapshotBodyWallet::new(child);
     let turn=match std::panic::catch_unwind(std::panic::AssertUnwindSafe(||advance(frame.intermediate.original_mut().unwrap().as_mut().unwrap(),frame.output.original_mut().unwrap(),&mut frame.action_marker,&mut frame.action_failure,native,&mut body))){
      Ok(turn)=>turn,
      Err(payload)=>{if let Err(error)=post(Ok(()),&mut driver,performed,body.progress()){frame.unwind_failure=Some(ControlledRetirement::retain(error));}return Ok(FrameExit::Unwind(payload))}
     };
     let ready=frame.output.original().is_some_and(Option::is_some);let progress=body.progress();
     let result=report_work(turn.result.map_err(Into::into),&mut work,turn.work);post(result,&mut driver,performed,progress)?;frame.action_marker=Default::default();
     if ready{break}
     let moved=native.transitions()!=epoch;
     if progress==RetainedCloneProgress::default()&&turn.work==0&&!moved{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot cursor original grant cannot admit its frontier").into())}
    }
    retire_inputs(&mut frame,native,&mut driver,performed,&mut work,false)?;
    publish_output(&mut frame,output,native,&mut driver,performed,&mut work)?;
    Ok(FrameExit::Output)
   })();
   match result{Ok(FrameExit::Output)=>(Ok(FrameExit::Output),Some(frame as Box<dyn ErasedSnapshotRetirement>)),Ok(FrameExit::Unwind(payload))=>(Ok(FrameExit::Unwind(payload)),Some(frame as Box<dyn ErasedSnapshotRetirement>)),Err(error)=>(Err(error),Some(frame as Box<dyn ErasedSnapshotRetirement>))}
  };
  let result:Result<FrameExit,super::NativeSnapshotFailure>=if let Some(parent)=parent{match native.checkpoint().and_then(|_|native.charge(frame_bytes)){Ok(())=>{let(result,pending)=construct(native);*parent=pending;result},Err(error)=>{drop(construct);Err(error.into())}}}else{native.with_retirement_owner(frame_bytes,construct)};
  if !born{if let Err(cancel)=native.cancel_action(){return match result{Ok(_)=>Err(cancel.into()),Err(error)=>Err(error.with_context_refusal(cancel))}}}
  result
 })();
 let result=match result{Ok(FrameExit::Output)=>Ok(()),Ok(FrameExit::Unwind(payload))=>std::panic::resume_unwind(payload),Err(error)=>Err(error)};
 RetainedWorkOutcome{result:result.map_err(|error:super::NativeSnapshotFailure|error.with_retained_progress(*performed)),work}
}
