//! 🪨️ Neutral, immutable original source custody across mounted work turns.
use semio_framework_job::{admit_original_construction_settled,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,retirement::{RetireOwned,controlled::ControlledRetirement}};
use std::mem::size_of;

/// 🪪️ A paid exclusive lease bound to one original source owner and operation.
#[derive(semio_framework_value::RetireOwned)]
pub struct SourceExclusive { binding: OriginalSourceBinding, owner: usize }
impl SourceExclusive {
 /// 🔒️ Requires the same original operation and source authority for close.
 pub fn belongs_to(&self,cx:&StepContext<'_>)->bool{self.binding.matches(cx)}
}

/// 🧺️ Owns one admitted source and only lends immutable references to its original bytes.
pub struct StableSource<T:RetireOwned>{pub(super) admission:OriginalConstructionAdmission,pub(super) owner:ControlledRetirement<T>,pub(super) binding:Option<OriginalSourceBinding>,pub(super) ready:bool,pub(super) closing:bool,pub(super) exclusive:bool}
impl<T:RetireOwned> Default for StableSource<T>{fn default()->Self{Self{admission:Default::default(),owner:ControlledRetirement::empty(),binding:None,ready:false,closing:false,exclusive:false}}}
impl<T:RetireOwned> StableSource<T>{
 pub fn ready(&self)->bool{self.ready&&!self.closing}
 /// 📥️ Moves an already admitted original owner, exposing nothing until settlement.
 pub fn admit(&mut self,source:&mut Option<T>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.closing{return Err(ValueError::invariant("stable source is closing").into())}if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("stable source caller changed").into())}if self.ready{return Ok(true)}
  if self.binding.is_none(){let grant=cx.retained_grant();let copy=size_of::<OriginalSourceBinding>();if cx.is_cancelled()||cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(false)}cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;self.binding=Some(OriginalSourceBinding::borrow(cx))}
  if self.owner.original().is_none()&&source.is_none(){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"stable original source is absent").into())}let slot=self.owner.original_slot_mut().ok_or_else(||ValueError::invariant("stable original source is closing"))?;let copy=size_of::<T>()+size_of::<Option<T>>();
  let ready=admit_original_construction_settled(cx,&mut self.admission,slot,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{let value=source.take().ok_or_else(||ValueError::invariant("stable original source vanished"));RetainedWorkOutcome{result:value.map(|value|(value,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;self.ready=ready;Ok(ready)
 }
 pub fn owns(&self,cx:&StepContext<'_>)->bool{self.binding.is_some_and(|binding|binding.matches(cx))}
 /// 📖️ Reborrows the same immutable owner for this turn; no reference is retained by the adapter.
 pub fn source<'a>(&'a self,cx:&mut StepContext<'_>)->Result<Option<&'a T>,OriginalTurnFailure>{
  if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("stable source caller changed").into())}if !self.ready()||self.exclusive||cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0{return Ok(None)}cx.consume_fuel(1);Ok(self.owner.original())
 }
 /// 🔐️ Mints one paid exclusive permit after the caller has validated its source-specific release proof.
 pub fn begin_exclusive(&mut self,permit:&mut Option<SourceExclusive>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?.validate_borrowed_context(cx)?;
  if !self.owns(cx)||!self.ready(){return Err(ValueError::invariant("exclusive source owner changed").into())}
  let owner=self as *const Self as usize;
  if let Some(known)=permit.as_ref(){if self.exclusive&&known.owner==owner&&known.belongs_to(cx){return Ok(true)}return Err(ValueError::invariant("exclusive permit changed").into())}
  if self.exclusive{return Err(ValueError::invariant("exclusive source already leased").into())}
  let copy=size_of::<bool>()+size_of::<SourceExclusive>()+size_of::<Option<SourceExclusive>>();let grant=cx.retained_grant();
  if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(false)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;cx.consume_fuel(1);
  self.exclusive=true;*permit=Some(SourceExclusive{binding:OriginalSourceBinding::borrow(cx),owner});Ok(true)
 }
 /// 🫴️ Lends the owner mutably only to its exact exclusive permit.
 pub fn exclusive_mut<'a>(&'a mut self,permit:&SourceExclusive,cx:&mut StepContext<'_>)->Result<Option<&'a mut T>,OriginalTurnFailure>{
  cx.original_source_parent()?.validate_borrowed_context(cx)?;
  if !self.owns(cx)||!self.ready()||!self.exclusive||permit.owner!=self as *const Self as usize||!permit.belongs_to(cx){return Err(ValueError::invariant("exclusive source permit changed").into())}
  if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0{return Ok(None)}cx.consume_fuel(1);Ok(self.owner.original_mut())
 }
 /// 📏️ Quotes the actual retained admission or original owner close.
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.admission.terminal_is_empty(){return Ok(self.admission.close_demand())}if !self.owner.terminal_is_empty(){return self.owner.selected_demand(body)}Ok(Default::default())}
 /// ♻️ Stops new borrows and retires the original owner through the same mounted source.
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("stable source caller changed").into())}self.closing=true;if !self.admission.terminal_is_empty(){self.admission.close_step(cx)?;return Ok(false)}retirement_step(&mut self.owner,cx)
 }
 pub fn empty(&self)->bool{self.admission.terminal_is_empty()&&self.owner.terminal_is_empty()}
}

use semio_framework_job::{close_original_effect_step,receive_original_retained_work};
use semio_framework_value::{ErasedSnapshotRetirement,RetainedCloneStep,RetainedWorkPoll};

/// 🎟️ Advances one original controlled owner without substituting a cold retirement.
pub fn retirement_step<T:RetireOwned>(owner:&mut ControlledRetirement<T>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 if owner.terminal_is_empty(){return Ok(true)}let body=cx.retained_grant().maximum_copy_bytes;let demand=owner.selected_demand(body)?;let birth=owner.requires_original_birth();let controlled=ErasedSnapshotRetirement::requires_original_control(owner);
 if !birth&&!controlled{close_original_effect_step(cx,demand,|effect|owner.step(body,effect))?;return Ok(owner.terminal_is_empty())}
 if cx.retirement_should_yield()||!cx.retained_work_can_enter(demand){return Ok(false)}let loan=cx.retained_grant();let Some((polled,_))=cx.with_original_source_effect(loan,|cx,effect|cx.with_native_retirement(|native|native.with_original_close(|original|Ok::<_,ValueError>(if birth{owner.step_original_birth(original,loan)}else{ErasedSnapshotRetirement::close_original_step(owner,original,body,effect)}))))? else{return Ok(false)};
 let turn=match polled?{RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work},RetainedWorkPoll::Complete(turn)=>turn};receive_original_retained_work(cx,turn)?;Ok(owner.terminal_is_empty())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
