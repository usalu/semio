//! 🎟️ Explicit host-authored durable Source stock and per-request original receiving custody.

use directory::__value::{RetainedCloneGrant,RetainedCloneProgress,ValueError,ValueRefusalKind};
use semio_framework_job::{InteractiveStage,Operation,OriginalTurnFailure};
use semio_framework_job_headless::{HeadlessSite,ResidentNativeCaller};
use semio_framework_job_native_decode::{OriginalNativeDecodeIssued,OriginalNativeDecodeOutcome,OriginalNativeDecodePolicy,OriginalNativeDecodeSource};

pub const GIS_MAP_DURABLE_BUDGET_ENV: &str = "OS_HUB_INFERENCE_DURABLE_BUDGET";

/// 🧾️ Refuses a reported receipt that omits observed construction and retains each known physical extent.
pub(crate) fn producer_receipt(declared:Option<RetainedCloneProgress>,observed:RetainedCloneProgress)->Result<RetainedCloneProgress,ValueError>{
 let Some(declared)=declared else{return Ok(observed)};
 let known=RetainedCloneProgress{
  copied_items:declared.copied_items.max(observed.copied_items),
  copied_bytes:declared.copied_bytes.max(observed.copied_bytes),
  retained_capacity_bytes:declared.retained_capacity_bytes.max(observed.retained_capacity_bytes),
  released_bytes:declared.released_bytes.max(observed.released_bytes),
 };
 if known==declared{return Ok(declared)}
 Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Store receipt omits original construction progress").with_retained_progress(known))
}

/// 🏦️ Host policy bounds a resident request and the caller's reserved teardown.
#[derive(Clone,Copy)]
pub struct GisMapDurableSourcePolicyV1 {
 stock:RetainedCloneGrant,
 lifetime_work:u64,
 turn_work:u64,
 turn_us:u64,
 lifetime_us:u64,
 native_maximum:usize,
}
impl GisMapDurableSourcePolicyV1 {
 /// 🎚️ Reads all deployment currencies together so an incomplete budget cannot issue a permit.
 pub fn configured(value: Option<&str>) -> Result<Option<Self>, String> {
  let Some(value) = value else { return Ok(None) };
  use directory::__pack_json::{JsonMemberPolicy, Value, parse};
  let Value::Object(mut budget) = parse(value, JsonMemberPolicy::Reject)
   .map_err(|error| format!("{GIS_MAP_DURABLE_BUDGET_ENV} is not a budget object ({error})"))? else {
   return Err(format!("{GIS_MAP_DURABLE_BUDGET_ENV} must be a budget object"));
  };
  let mut number = |name| budget.remove(name).and_then(|value| value.as_u64())
   .ok_or_else(|| format!("{GIS_MAP_DURABLE_BUDGET_ENV} requires an unsigned integer for {name}"));
  let physical = |value, name| usize::try_from(value).map_err(|_| format!("{GIS_MAP_DURABLE_BUDGET_ENV} {name} exceeds this host's size limit"));
  let stock = RetainedCloneGrant {
   maximum_items: physical(number("maximumItems")?, "maximumItems")?,
   maximum_copy_bytes: physical(number("maximumCopyBytes")?, "maximumCopyBytes")?,
   maximum_capacity_bytes: physical(number("maximumCapacityBytes")?, "maximumCapacityBytes")?,
   maximum_release_bytes: physical(number("maximumReleaseBytes")?, "maximumReleaseBytes")?,
   maximum_depth: physical(number("maximumDepth")?, "maximumDepth")?,
  };
  let policy = Self::new(stock, number("lifetimeWork")?, number("turnWork")?, number("turnMicroseconds")?, number("lifetimeMicroseconds")?, physical(number("nativeMaximumBytes")?, "nativeMaximumBytes")?)
   .map_err(|error| format!("{GIS_MAP_DURABLE_BUDGET_ENV} {error}"))?;
  if let Some((key, _)) = budget.member_at(0) {
   return Err(format!("{GIS_MAP_DURABLE_BUDGET_ENV} includes unknown field {key}"));
  }
  Ok(Some(policy))
 }
 pub fn new(stock:RetainedCloneGrant,lifetime_work:u64,turn_work:u64,turn_us:u64,lifetime_us:u64,native_maximum:usize)->Result<Self,ValueError>{
  if stock.maximum_items<4||stock.maximum_copy_bytes==0||stock.maximum_release_bytes==0||stock.maximum_depth==0||lifetime_work<4||turn_work==0||turn_us==0||lifetime_us==0||native_maximum==0||native_maximum>stock.maximum_capacity_bytes{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"durable Source policy lacks finite stock"));}
  Ok(Self{stock,lifetime_work,turn_work,turn_us,lifetime_us,native_maximum})
 }
 /// ⏰️ Carries the initiating request's actual absolute deadline, never a later retry deadline.
 pub fn admit(self,request_deadline_ms:u64)->Result<GisMapDurableSourcePermitV1,ValueError>{
  let deadline_us=request_deadline_ms.checked_mul(1000).filter(|deadline|*deadline>0).ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"durable Source request deadline is invalid"))?;
  Ok(GisMapDurableSourcePermitV1{policy:self,deadline_us})
 }
}

/// 🎫️ One host policy and one actual request deadline authorize one retained Source.
pub struct GisMapDurableSourcePermitV1 {policy:GisMapDurableSourcePolicyV1,deadline_us:u64}

/// 🧳️ An explicit handoff retains the original lower value and both independent refusals.
pub(crate) struct GisMapRejectedSourceTurnV1<T,E> {
 value:Option<Result<T,E>>,
 outcome:Option<OriginalNativeDecodeOutcome<(),ValueError>>,
 source_refusal:Option<OriginalTurnFailure>,
 turn_failure:Option<OriginalTurnFailure>,
}
impl<T,E> GisMapRejectedSourceTurnV1<T,E>{
 /// 👓️ Borrows the exact producer result while refusal custody remains resident.
 pub fn value(&self)->Option<&Result<T,E>>{self.value.as_ref()}
 pub fn take_value(&mut self)->Option<Result<T,E>>{self.value.take()}
 pub fn take_outcome(&mut self)->Option<OriginalNativeDecodeOutcome<(),ValueError>>{self.outcome.take()}
 pub fn take_source_refusal(&mut self)->Option<OriginalTurnFailure>{self.source_refusal.take()}
 pub fn take_turn_failure(&mut self)->Option<OriginalTurnFailure>{self.turn_failure.take()}
 /// ♻️ Returns a refused turn only when the producer never received its loan.
 pub fn take_uninvoked_turn_failure(&mut self)->Option<OriginalTurnFailure>{
  if self.value.is_some()||self.outcome.is_some()||self.source_refusal.is_some(){return None}
  self.turn_failure.take()
 }
}
impl<T,E> Drop for GisMapRejectedSourceTurnV1<T,E>{
 fn drop(&mut self){assert!(std::thread::panicking()||self.value.is_none()&&self.outcome.is_none()&&self.source_refusal.is_none()&&self.turn_failure.is_none(),"rejected durable turn retains original handoff owners");}
}

/// 🪢️ One request keeps its original lower result before the Source attempts to post it.
pub(crate) struct GisMapDurableSourceTurnV1<T,E> {
 caller:ResidentNativeCaller,
 native:Option<OriginalNativeDecodeSource>,
 native_maximum:usize,
 value:Option<Result<T,E>>,
 outcome:Option<OriginalNativeDecodeOutcome<(),ValueError>>,
 failure:Option<OriginalTurnFailure>,
 admission_refusal:Option<directory::__value::retirement::controlled::ControlledRetirement<OriginalTurnFailure>>,
 producer_started:bool,
 phase:SourcePhase,
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum SourcePhase { Business, Retiring, Returning }

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum GisMapDurableSourceAdmissionV1 { Pending, Ready, Refused }

impl<T,E> GisMapDurableSourceTurnV1<T,E> {
 pub fn new(permit:GisMapDurableSourcePermitV1,operation:Operation,now_us:fn()->Option<u64>)->Result<Self,String>{
  let policy=permit.policy;
  let site=HeadlessSite{site:"hub.inference.durable-source",label:"hub-inference-durable-source",stage:InteractiveStage::InteractiveStep,fuel_per_step:policy.turn_work,step_budget_us:policy.turn_us,retained_stock:policy.stock,lifetime_fuel:policy.lifetime_work,lifetime_budget_us:policy.lifetime_us};
  let caller=ResidentNativeCaller::new_before(operation,now_us,site,permit.deadline_us)?;
  Ok(Self{caller,native:None,native_maximum:policy.native_maximum,value:None,outcome:None,failure:None,admission_refusal:None,producer_started:false,phase:SourcePhase::Business})
 }
 pub fn advance(&mut self,operation:impl FnOnce(&mut directory::__value::NativeDecodeControl<'_>,RetainedCloneGrant)->OriginalNativeDecodeIssued<T,E>)->Result<bool,OriginalTurnFailure>{
  if self.phase!=SourcePhase::Business||self.has_handoff(){return Ok(false)}
  match self.admit_step() {
   GisMapDurableSourceAdmissionV1::Ready => self.receive(false,operation),
   GisMapDurableSourceAdmissionV1::Pending => Ok(false),
   GisMapDurableSourceAdmissionV1::Refused => Ok(true),
  }
 }
 /// 🎟️ Admits retirement custody before any Store owner can be transferred into the producer.
 pub fn admit_step(&mut self)->GisMapDurableSourceAdmissionV1{
  use GisMapDurableSourceAdmissionV1::{Pending, Ready, Refused};
  if self.failure.is_some(){return Refused}
  if self.phase!=SourcePhase::Business||self.has_handoff(){return Pending}
  let admission = if self.native.as_ref().and_then(OriginalNativeDecodeSource::owned_bytes).is_some() {
   Ok(true)
  } else if self.caller.is_ready() {
   let native=self.native.get_or_insert_with(||OriginalNativeDecodeSource::empty(OriginalNativeDecodePolicy{maximum_owned_bytes:self.native_maximum}));
   self.caller.turn(|cx|native.admit_step(cx))
  } else {
   self.caller.admit_step().map(|_|false).map_err(OriginalTurnFailure::from)
  };
  match admission.and_then(|ready|if ready{self.caller.admit_step().map_err(OriginalTurnFailure::from)}else{Ok(false)}) {
   Ok(true) => Ready,
   Ok(false) => Pending,
   Err(failure) => { self.failure=Some(failure); Refused }
  }
 }
 /// ♻️ Lends the admitted original decoder to a retained producer during cancellation and teardown.
 pub fn advance_retirement(&mut self,operation:impl FnOnce(&mut directory::__value::NativeDecodeControl<'_>,RetainedCloneGrant)->OriginalNativeDecodeIssued<T,E>)->Result<bool,OriginalTurnFailure>{
  if self.phase!=SourcePhase::Retiring||self.has_handoff(){return Ok(false)}
  if self.native.as_ref().and_then(OriginalNativeDecodeSource::owned_bytes).is_none(){
   return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"durable producer retirement requires its admitted original decoder").into());
  }
  self.receive(true,operation)
 }
 fn has_handoff(&self)->bool{self.value.is_some()||self.outcome.is_some()||self.failure.is_some()}
 fn receive(&mut self,retiring:bool,operation:impl FnOnce(&mut directory::__value::NativeDecodeControl<'_>,RetainedCloneGrant)->OriginalNativeDecodeIssued<T,E>)->Result<bool,OriginalTurnFailure>{
  self.producer_started=true;
  let (native,value,outcome)=(self.native.as_mut().expect("native Source exists"),&mut self.value,&mut self.outcome);
  let mut operation=Some(operation);
  let run=|cx:&mut semio_framework_job::StepContext<'_>|{
   let invoke=|control:&mut directory::__value::NativeDecodeControl<'_>,grant|{
    let issued=operation.take().expect("one original native turn")(control,grant);
    *value=Some(issued.value);
    OriginalNativeDecodeIssued::<(),ValueError>{value:Ok(()),grant:issued.grant,progress:issued.progress,work:issued.work}
   };
   *outcome=if retiring{native.close_producer_step(cx,invoke)?}else{native.receive_step(cx,invoke)?};
   Ok(())
  };
  let result=if retiring{self.caller.native_retirement_turn(run)}else{self.caller.turn(run)};
  if let Err(failure)=result{self.failure=Some(failure);}
  Ok(self.outcome.is_some()||self.failure.is_some())
 }
 /// ✅️ Releases the lower value only after the Source accepted its own outcome.
 pub fn take_accepted(&mut self)->Option<Result<T,E>>{
  if self.failure.is_some()||self.value.is_none()||!self.outcome.as_ref().is_some_and(|outcome|outcome.receiving_refusal.is_none()&&outcome.value.is_ok()){return None}
  self.outcome.take();self.value.take()
 }
 /// 🧯️ Moves the exact refused lower value, native outcome and original Source failure together.
 pub fn take_refused(&mut self)->Option<GisMapRejectedSourceTurnV1<T,E>>{
  let refused=self.failure.is_some()||self.outcome.as_ref().is_some_and(|outcome|outcome.receiving_refusal.is_some()||outcome.value.is_err());
  if !refused{return None}
  self.begin_retirement();
  let mut outcome=self.outcome.take();
  let ticket=outcome.as_mut().and_then(|outcome|outcome.receiving_refusal.take());
  let source_refusal=ticket.map(|ticket|self.native.as_mut().expect("refusal has its original native Source").take_receiving_refusal(ticket));
  Some(GisMapRejectedSourceTurnV1{value:self.value.take(),outcome,source_refusal,turn_failure:self.failure.take()})
 }
 /// 📓️ After durable acknowledgement, publication and teardown may finish under the retirement reserve.
 pub fn begin_retirement(&mut self){
  if self.phase==SourcePhase::Business{self.phase=SourcePhase::Retiring;}
 }
 pub fn cancel(&mut self)->Result<(),ValueError>{
  self.begin_retirement();
  self.caller.cancel()
 }
 /// ♻️ Returns a handed-off original refusal through the same bounded Source.
 pub fn retire_refusal_step<F:directory::__value::retirement::RetireOwned>(&mut self,owner:&mut directory::__value::retirement::controlled::ControlledRetirement<F>)->Result<bool,OriginalTurnFailure>{
  self.begin_retirement();
  if !self.caller.is_ready(){return self.caller.retire_before_source_step(owner)}
  self.caller.native_retirement_turn(|cx|{
   let body=cx.retained_grant().maximum_copy_bytes;
   let demand=owner.next_demand(body)?;
   semio_framework_job::close_original_source_effect_step(cx,demand,|effect|owner.step(body,effect))?;
   Ok(owner.terminal_is_empty())
  })
 }
 /// ♻️ Returns a preflight Source and its resident admission refusal before any producer uses it.
 pub fn close_admission_step(&mut self)->Result<bool,OriginalTurnFailure>{
  if self.producer_started{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"durable producer requires its exact outcome handoff").into())}
  self.begin_retirement();
  let refusal=self.admission_refusal.take().or_else(||self.failure.take().map(directory::__value::retirement::controlled::ControlledRetirement::retain));
  if let Some(mut owner)=refusal{
   let retired=self.retire_refusal_step(&mut owner);
   if !owner.terminal_is_empty(){self.admission_refusal=Some(owner);}
   retired?;
   return Ok(false)
  }
  self.close_step()
 }
 /// ♻️ Returns the native Source before its original caller; pending handoffs block closure.
 pub fn close_step(&mut self)->Result<bool,OriginalTurnFailure>{
  if self.has_handoff()||self.admission_refusal.is_some(){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"durable Source turn retains an unhanded outcome").into())}
  self.phase=SourcePhase::Returning;
  if let Some(native)=self.native.as_mut(){
   self.caller.native_retirement_turn(|cx|native.close_step(cx).map(|_|()))?;
   if native.terminal_is_empty(){self.native.take();}
   return Ok(false)
  }
  self.caller.close_step()
 }
}
impl<T,E> Drop for GisMapDurableSourceTurnV1<T,E>{
 fn drop(&mut self){assert!(std::thread::panicking()||!self.has_handoff()&&self.admission_refusal.is_none()&&self.native.is_none()&&self.caller.terminal_is_empty(),"durable Source turn retains original custody");}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
