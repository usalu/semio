//! 🪪️ Identity-free per-operation caps authorize distinct authenticated requests, never renewal of an existing source.
#[path="🪙️guest/🦀️.rs"]
mod guest;
pub use guest::{GuestRelayGuestSubloan,GuestRelayGuestPurpose,GuestRelayGuestSettlement,GuestEscrowReconcile,GuestIssuedHistoryHome,GuestJournaledReceipt,FrozenCaptureProgress,SreValidationProgress,HeaderValidationProgress};
pub(super) use guest::GuestLedger;
use super::{GuestRelayDriverPolicy,GuestRelayWakeDriver,intersect};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,ValueError,ValueRefusalKind};
use semio_framework_value_derive::{FromValue,ToValue};

#[derive(Clone,Copy,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize,FromValue,ToValue)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
#[value(rename_all="camelCase",deny_unknown_fields)]
pub struct GuestRelayOperationCaps {
 pub cleanup:GuestRelayOperationReserve,pub transit:GuestRelayOperationTransit,pub infrastructure:GuestRelayOperationInfrastructure,
 pub turn_fuel:u64,pub operation_fuel:u64,pub turn_execution_fuel:u64,pub operation_execution_fuel:u64,pub maximum_turn_microseconds:u64,pub maximum_lifetime_microseconds:u64,
 pub max_effects:u32,pub max_patch_bytes:u32,pub max_frames:u32,
 pub admission:RetainedCloneGrant,pub drive:RetainedCloneGrant,pub wake:RetainedCloneGrant,pub operation:RetainedCloneGrant,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize,FromValue,ToValue)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
#[value(rename_all="camelCase",deny_unknown_fields)]
pub struct GuestRelayOperationRequest {pub work_units:u64,pub maximum_elapsed_microseconds:u64,pub retained:RetainedCloneGrant}
impl GuestRelayOperationCaps {
 /// 📤️ Projects a driver policy into explicit per-operation caps without treating a configured lifetime identity as request funding.
 pub fn from_policy(policy:GuestRelayDriverPolicy,cleanup:GuestRelayOperationReserve,transit:GuestRelayOperationTransit,infrastructure:GuestRelayOperationInfrastructure)->GuestRelayOperationCaps {
  let root=policy.root;GuestRelayOperationCaps{cleanup,transit,infrastructure,turn_fuel:root.turn_fuel,operation_fuel:root.operation_fuel,turn_execution_fuel:root.turn_execution_fuel,operation_execution_fuel:root.operation_execution_fuel,maximum_turn_microseconds:root.maximum_turn_microseconds,maximum_lifetime_microseconds:root.maximum_lifetime_microseconds,max_effects:root.max_effects,max_patch_bytes:root.max_patch_bytes,max_frames:root.max_frames,admission:policy.admission,drive:policy.drive,wake:policy.wake,operation:policy.operation}
 }
 /// 📤️ Projects explicit per-operation caps without treating a configured lifetime identity as request funding.
 pub fn project(policy:GuestRelayDriverPolicy,cleanup:GuestRelayOperationReserve,transit:GuestRelayOperationTransit,infrastructure:GuestRelayOperationInfrastructure)->Self {
  Self::from_policy(policy,cleanup,transit,infrastructure)
 }
 /// 🧮️ The first currency in which the declared reserves leave a request of `elapsed_microseconds` nothing to work with, as
 /// the driver policy field that is too small, what the operation policy reserves of it and what there is.
 pub fn reserve_shortfall(&self,elapsed_microseconds:u64)->Option<(&'static str,u64,u64)>{
  let reserves=[self.cleanup.retained,self.transit.retained,self.infrastructure.retained];
  let sum=|axis:fn(&RetainedCloneGrant)->usize|reserves.iter().fold(0u64,|total,grant|total.saturating_add(axis(grant)as u64));
  let depth=reserves.iter().map(|grant|grant.maximum_depth as u64).max().unwrap_or(0);
  let fuel=self.cleanup.work_fuel.saturating_add(self.transit.work_fuel).saturating_add(self.infrastructure.work_fuel);
  let exhausted=[
   ("operation.maximumItems",sum(|grant|grant.maximum_items),self.operation.maximum_items as u64),
   ("operation.maximumCopyBytes",sum(|grant|grant.maximum_copy_bytes),self.operation.maximum_copy_bytes as u64),
   ("operation.maximumCapacityBytes",sum(|grant|grant.maximum_capacity_bytes),self.operation.maximum_capacity_bytes as u64),
   ("operation.maximumReleaseBytes",sum(|grant|grant.maximum_release_bytes),self.operation.maximum_release_bytes as u64),
   ("root.operationFuel",fuel,self.operation_fuel),
   ("root.operationExecutionFuel",self.cleanup.execution_fuel,self.operation_execution_fuel),
   ("root.maximumLifetimeMicroseconds",self.cleanup.maximum_microseconds,elapsed_microseconds),
   ("cleanup.maximumMicroseconds",self.infrastructure.maximum_cleanup_microseconds,self.cleanup.maximum_microseconds),
  ];
  exhausted.into_iter().find(|(_,reserved,available)|reserved>=available).or_else(||(depth>self.operation.maximum_depth as u64).then_some(("operation.maximumDepth",depth,self.operation.maximum_depth as u64)))
 }
 /// 📏️ The request bounds guest logical work and elapsed time; the host keeps its independently declared finite physical stock.
 pub fn bind_request(self,request:GuestRelayOperationRequest)->Result<Self,ValueError>{
  if request.work_units==0||request.maximum_elapsed_microseconds==0{return Err(invalid("positive requested operation work and elapsed duration required"))}
  self.cleanup.validate()?;self.transit.validate()?;self.infrastructure.validate()?;if self.infrastructure.maximum_cleanup_microseconds>=self.cleanup.maximum_microseconds{return Err(invalid("guest infrastructure cleanup must leave host cleanup time"))}
  consumable_remaining(consumable_remaining(consumable_remaining(self.operation,self.cleanup.retained)?,self.transit.retained)?,self.infrastructure.retained)?;let elapsed=self.maximum_lifetime_microseconds.min(request.maximum_elapsed_microseconds);
  if self.reserve_shortfall(elapsed).is_some(){return Err(invalid("cleanup reserve leaves no requested semantic authority"))}
  Ok(Self{maximum_turn_microseconds:self.maximum_turn_microseconds.min(elapsed),maximum_lifetime_microseconds:elapsed,..self})
 }
 /// 🧮️ Publishes the effective semantic ceilings without exposing or spending cleanup currency.
 pub fn admitted_request(self,request:GuestRelayOperationRequest)->Result<GuestRelayOperationRequest,ValueError>{
  self.bind_request(request)?.admitted_bound_request(request)
 }
 fn admitted_bound_request(self,request:GuestRelayOperationRequest)->Result<GuestRelayOperationRequest,ValueError>{
  let host_semantic=consumable_remaining(consumable_remaining(consumable_remaining(self.operation,self.cleanup.retained)?,self.transit.retained)?,self.infrastructure.retained)?;
  let core_semantic=consumable_remaining(CORE_GUEST_RETAINED_LIMIT,self.infrastructure.retained)?;
  Ok(GuestRelayOperationRequest{
   work_units:request.work_units.min(self.operation_fuel-self.cleanup.work_fuel-self.transit.work_fuel-self.infrastructure.work_fuel),
   maximum_elapsed_microseconds:self.maximum_lifetime_microseconds,
   retained:intersect(intersect(host_semantic,core_semantic),request.retained),
  })
 }
 /// 🌱️ Births one finite source at authenticated request admission using the real native clock and cancellation.
 pub fn issue(self,request:GuestRelayOperationRequest,clock:fn()->Option<u64>,cancelled:Box<dyn Fn()->bool+Send+Sync>)->Result<GuestRelayWakeDriver,ValueError>{
  let caps=self.bind_request(request)?;let effective=caps.admitted_bound_request(request)?;
  let root=semio_plugin_host_wake_policy::GuestRelayRootPolicy{operation:semio_framework_trace::allocate_operation_id().0,generation:semio_framework_trace::allocate_operation_id().0,turn_fuel:caps.turn_fuel,operation_fuel:caps.operation_fuel,turn_execution_fuel:caps.turn_execution_fuel,operation_execution_fuel:caps.operation_execution_fuel,maximum_turn_microseconds:caps.maximum_turn_microseconds,maximum_lifetime_microseconds:caps.maximum_lifetime_microseconds,max_effects:caps.max_effects,max_patch_bytes:caps.max_patch_bytes,max_frames:caps.max_frames};
  GuestRelayWakeDriver::new(GuestRelayDriverPolicy{root,admission:caps.admission,drive:caps.drive,wake:caps.wake,operation:caps.operation},clock,cancelled).map(|driver|{driver.original.try_lock().expect("new operation is unique").operation=Some(OperationBudget{request:effective,reserve:caps.cleanup,transit:caps.transit,infrastructure:caps.infrastructure,guest:guest::GuestLedger::default(),cleanup:false,closed:false});driver})
 }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize,FromValue,ToValue)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
#[value(rename_all="camelCase",deny_unknown_fields)]
pub struct GuestRelayOperationReserve {pub retained:RetainedCloneGrant,pub work_fuel:u64,pub execution_fuel:u64,pub maximum_microseconds:u64}
impl GuestRelayOperationReserve {
 /// 🧾️ Cleanup is independently declared before any semantic work receives authority.
 pub fn validate(self)->Result<(),ValueError>{if self.work_fuel==0||self.execution_fuel==0||self.maximum_microseconds==0||self.retained.maximum_items==0||self.retained.maximum_depth==0{return Err(invalid("explicit positive operation cleanup reserve required"))}Ok(())}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize,FromValue,ToValue)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
#[value(rename_all="camelCase",deny_unknown_fields)]
pub struct GuestRelayOperationTransit{pub retained:RetainedCloneGrant,pub work_fuel:u64}
impl GuestRelayOperationTransit{
 /// 🛣️ Keeps a separately declared host transport minimum beside guest and cleanup authority.
 pub fn validate(self)->Result<(),ValueError>{if self.work_fuel==0||self.retained.maximum_items==0||self.retained.maximum_depth==0{return Err(invalid("explicit positive host transport minimum required"))}Ok(())}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize,FromValue,ToValue)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
#[value(rename_all="camelCase",deny_unknown_fields)]
pub struct GuestRelayOperationInfrastructure{pub retained:RetainedCloneGrant,pub work_fuel:u64,pub maximum_cleanup_microseconds:u64}
impl GuestRelayOperationInfrastructure{
 /// 🏗️ Guest bootstrap and close receive explicit authority distinct from transport and client work.
 pub fn validate(self)->Result<(),ValueError>{
  if self.work_fuel==0||self.maximum_cleanup_microseconds==0||self.retained.maximum_items==0||self.retained.maximum_depth==0{return Err(invalid("explicit positive guest infrastructure scope required"))}
  if intersect(self.retained,CORE_GUEST_RETAINED_LIMIT)!=self.retained{return Err(invalid("guest infrastructure exceeds the fixed Core wasm32 extent"))}
  Ok(())
 }
}
/// 📐️ Each fixed Core retained field must fit the Wasm32 guest, including the shared header before any receipts.
const CORE_GUEST_RETAINED_LIMIT:RetainedCloneGrant=RetainedCloneGrant{
 maximum_items:u32::MAX as usize,
 maximum_copy_bytes:u32::MAX as usize,
 maximum_capacity_bytes:u32::MAX as usize,
 maximum_release_bytes:u32::MAX as usize,
 maximum_depth:u32::MAX as usize,
};
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn consumable_remaining(total:RetainedCloneGrant,reserve:RetainedCloneGrant)->Result<RetainedCloneGrant,ValueError>{
 checked_retained_remaining(total,reserve,None)
}
fn remaining_beside_reserve(total:RetainedCloneGrant,reserve:RetainedCloneGrant,purpose:&'static str)->Result<RetainedCloneGrant,ValueError>{
 checked_retained_remaining(total,reserve,Some(purpose))
}
fn checked_retained_remaining(total:RetainedCloneGrant,reserve:RetainedCloneGrant,live_reserve:Option<&'static str>)->Result<RetainedCloneGrant,ValueError>{
 if reserve.maximum_depth>total.maximum_depth{return Err(invalid("cleanup depth exceeds the operation ceiling"))}
 let remaining=|available:usize,required:usize,axis:&str,invalid_message:&'static str|available.checked_sub(required).ok_or_else(||match live_reserve{
  Some(purpose)=>ValueError::new(ValueRefusalKind::WorkLimit,format!("operation currency exhausted beside the {purpose} reserve: dimension={axis}, available={available}, reserved={required}")),
  None=>invalid(invalid_message),
 });
 Ok(RetainedCloneGrant{
  maximum_items:remaining(total.maximum_items,reserve.maximum_items,"retained items","cleanup items exceed operation currency")?,
  maximum_copy_bytes:remaining(total.maximum_copy_bytes,reserve.maximum_copy_bytes,"copy bytes","cleanup copy exceeds operation currency")?,
  maximum_capacity_bytes:remaining(total.maximum_capacity_bytes,reserve.maximum_capacity_bytes,"capacity bytes","cleanup capacity exceeds operation currency")?,
  maximum_release_bytes:remaining(total.maximum_release_bytes,reserve.maximum_release_bytes,"release bytes","cleanup release exceeds operation currency")?,
  maximum_depth:total.maximum_depth,
 })
}

#[cfg(test)]
include!("🧪️tests/🦀️.rs");

pub(super) struct OperationBudget {pub request:GuestRelayOperationRequest,pub reserve:GuestRelayOperationReserve,pub transit:GuestRelayOperationTransit,pub infrastructure:GuestRelayOperationInfrastructure,pub guest:guest::GuestLedger,pub cleanup:bool,pub closed:bool}
impl GuestRelayWakeDriver{
 /// 🫙️ The guest escrow this operation still holds; a finished, failed or cancelled command leaves it where it started.
 pub fn held_escrow(&self)->Option<[u64;5]>{self.original.try_lock().ok()?.operation.as_ref().map(|operation|operation.guest.held())}
 /// ⚖️ Items, copy bytes and release bytes taken from the operation stock since it was last whole.
 pub fn spent_currencies(&self)->Option<[usize;3]>{let original=self.original.try_lock().ok()?;let(whole,left)=(original.treasury.policy().operation,original.treasury.original_remaining());Some([whole.maximum_items-left.maximum_items,whole.maximum_copy_bytes-left.maximum_copy_bytes,whole.maximum_release_bytes-left.maximum_release_bytes])}
 /// 🔁️ Gives the next command of a long-lived operation its whole currencies back. Answers `false` while a turn or a guest crossing is still out.
 pub fn renew_command_currencies(&self)->Result<bool,ValueError>{
  let Ok(mut original)=self.original.try_lock()else{return Ok(false)};if original.checkout.is_some(){return Ok(false)}
  let super::WakeDriverState{treasury,operation,..}=&mut *original;let Some(operation)=operation.as_mut()else{return Ok(false)};
  if operation.closed||operation.cleanup||operation.guest.pending(){return Ok(false)}
  treasury.renew()?;operation.guest.renew();Ok(true)
 }
}
pub struct GuestRelayAdmissionCall {pub result:Result<(),semio_framework_job::OriginalTurnFailure>,pub execution:Option<semio_framework_actor::OriginalGuestExecutionReceipt>}
pub use semio_plugin_host_wake_root::GuestRelayAdmissionFailure;
fn spent(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::WorkLimit,message)}
pub(super) fn physical_policy(original:&super::WakeDriverState,policy:RetainedCloneGrant,retirement:bool)->Result<RetainedCloneGrant,ValueError>{
 let Some(operation)=&original.operation else{return Ok(policy)};
 if operation.closed{return Err(invalid("operation source is already closed"))};
 let remaining=original.treasury.original_remaining();
 let available=operation.guest.physical_remaining(remaining)?;if retirement||operation.cleanup{return Ok(intersect(policy,available))}
 let deadline=original.root.remaining_work().absolute_deadline_us.saturating_sub(operation.reserve.maximum_microseconds);
 if original.root.clock_source()().is_none_or(|now|now>=deadline){return Err(spent("semantic deadline exhausted with original cleanup window retained"))}
 let grant=policy.maximum_items;let policy=physical_drive_balance(operation,policy,available)?;
 if policy.maximum_items==0{
  return Err(items_exhausted(ItemsLedger{issued:original.treasury.policy().operation.maximum_items,remaining:remaining.maximum_items,guest_held:remaining.maximum_items.saturating_sub(available.maximum_items),reserve:operation.reserve.retained.maximum_items,grant},Some(guest_report(original)).as_deref()))
 }
 Ok(policy)
}
fn physical_drive_balance(operation:&OperationBudget,policy:RetainedCloneGrant,available:RetainedCloneGrant)->Result<RetainedCloneGrant,ValueError>{
 if operation.cleanup{return Ok(intersect(policy,available))}
 remaining_beside_reserve(available,operation.reserve.retained,"cleanup").map(|after_reserve|intersect(policy,after_reserve))
}
/// 📒️ The interpreter ledger and the copy the operation spent outside it, by poll stage.
fn guest_report(original:&super::WakeDriverState)->String{
 let spent=original.treasury.policy().operation.maximum_copy_bytes.saturating_sub(original.treasury.original_remaining().maximum_copy_bytes);
 let mut text=original.guest_ledger.as_ref().map_or(String::from("no interpreter ledger"),|(snapshot,format)|format(snapshot));
 text.push_str(&format!("; operation copy spent={spent}"));
 for (stage,(items,copy)) in original.outside.iter().enumerate(){if *items!=0||*copy!=0{text.push_str(&format!("; outside interpreter, poll stage {stage}={items}/{copy}"));}}
 text
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct ItemsLedger{pub issued:usize,pub remaining:usize,pub guest_held:usize,pub reserve:usize,pub grant:usize}
/// 🔢️ Names the exhausted retained-item dimension with issued, spent, held and reserved amounts so a client can size its request.
pub(super) fn items_exhausted(ledger:ItemsLedger,guest:Option<&str>)->ValueError{
 let ItemsLedger{issued,remaining,guest_held,reserve,grant}=ledger;
 ValueError::new(ValueRefusalKind::WorkLimit,format!("semantic operation currency exhausted with cleanup reserve retained: dimension=retained items, issued={issued}, spent={}, remaining={remaining}, held by guest={guest_held}, cleanup reserve={reserve}, turn grant={grant}, spendable={}{}",issued.saturating_sub(remaining),remaining.saturating_sub(guest_held).saturating_sub(reserve),guest.map_or(String::new(),|ledger|format!("; {ledger}"))))
}
pub(super) fn scope_budget(original:&super::WakeDriverState,mut budget:semio_framework_job::StepBudget,retirement:bool)->Result<semio_framework_job::StepBudget,ValueError>{
 let Some(operation)=&original.operation else{return Ok(budget)};
 let available=operation.guest.physical_fuel(original.root.fuel_remaining())?;budget.fuel=budget.fuel.min(available);if retirement||operation.cleanup{return Ok(budget)}
 let fuel=available.checked_sub(operation.reserve.work_fuel).ok_or_else(||spent("semantic work exhausted with cleanup fuel retained"))?;
 if fuel==0{return Err(spent("semantic work exhausted with cleanup fuel retained"))}
 budget.fuel=budget.fuel.min(fuel);budget.deadline_us=budget.deadline_us.checked_sub(operation.reserve.maximum_microseconds).ok_or_else(||invalid("cleanup duration exceeds the original deadline"))?;Ok(budget)
}
impl GuestRelayWakeDriver {
 /// 🎚️ Request ceilings and the actual semantic deadline are DATA, never a minted Source callback.
 pub fn operation_request_limits(&self)->Result<(GuestRelayOperationRequest,u64),ValueError>{let original=self.original.try_lock().map_err(|_|invalid("request limits Source is borrowed"))?;let operation=original.operation.as_ref().ok_or_else(||invalid("request limits require their actual operation"))?;Ok((operation.request,original.root.remaining_work().absolute_deadline_us.saturating_sub(operation.reserve.maximum_microseconds)))}
 /// 📒️ Keeps one guest instance's retained ledger so this driver's refusals can name its contributors.
 pub fn note_original_guest_ledger(&self,snapshot:[u64;20],formatter:fn(&[u64;20])->String){if let Ok(mut original)=self.original.try_lock(){original.guest_ledger=Some((snapshot,formatter));}}
 /// 📒️ Books what a poll stage posted to the operation treasury outside the interpreter ledger.
 pub fn note_original_outside_post(&self,stage:usize,items:u64,copy_bytes:u64){if let Ok(mut original)=self.original.try_lock(){let slot=&mut original.outside[stage.min(15)];slot.0+=items;slot.1+=copy_bytes;}}
 /// 📒️ Reads the retained ledger last noted for this driver's guest instance.
 pub fn original_guest_ledger(&self)->Option<String>{let original=self.original.try_lock().ok()?;Some(guest_report(&original))}
 /// 🔎️ Reads the next ordinary operation drive grant from the same physical policy used at checkout.
 pub fn original_operation_drive_grant(&self)->Result<Option<RetainedCloneGrant>,ValueError>{
  let Ok(original)=self.original.try_lock() else { return Ok(None) };
  if original.checkout.is_some(){return Ok(None)}
  physical_policy(&original,original.treasury.policy().drive,false).map(Some)
 }
 /// 📊️ Observes committed balances without borrowing a turn or reading its clock.
 pub fn original_operation_budget_diagnostic(&self)->Option<String>{
  let original=self.original.try_lock().ok()?;
  let operation=original.operation.as_ref()?;
  let policy=original.root.policy();
  let treasury=original.treasury.original_remaining();
  let drive=operation.guest.physical_remaining(treasury).and_then(|available|physical_drive_balance(operation,original.treasury.policy().drive,available));
  let work=original.root.fuel_remaining();
  let ordinary_work=operation.guest.physical_fuel(work).map(|remaining|remaining.saturating_sub(operation.reserve.work_fuel));
  let execution=original.root.execution_fuel_remaining();
  let ordinary_execution=execution_fuel(&original,false);
  Some(format!("treasury={treasury:?} drive={drive:?} work_remaining={work} ordinary_work={ordinary_work:?} turn_work={} execution_spent={} execution_remaining={execution} ordinary_execution={ordinary_execution:?} turn_execution={}",policy.turn_fuel,policy.operation_execution_fuel.saturating_sub(execution),policy.turn_execution_fuel))
 }
 /// 🌱️ Runs one synchronous original admission slice and returns every actual receipt before yielding.
 pub fn dispatch_admission_step(&self,requires_execution:bool,produce:impl FnOnce(Option<semio_framework_actor::OriginalGuestExecutionBudget>,&mut semio_framework_job::StepContext<'_>)->GuestRelayAdmissionCall)->Result<bool,GuestRelayAdmissionFailure>{self.dispatch_original_admission_step(requires_execution,false,false,produce)}
 /// 🧹️ Uses the same Source cleanup reserve and retirement context without admitting another source.
 pub fn dispatch_cleanup_admission_step(&self,requires_execution:bool,produce:impl FnOnce(Option<semio_framework_actor::OriginalGuestExecutionBudget>,&mut semio_framework_job::StepContext<'_>)->GuestRelayAdmissionCall)->Result<bool,GuestRelayAdmissionFailure>{self.dispatch_original_admission_step(requires_execution,true,false,produce)}
 /// 📥️ Returns the Host's receiving aliases before attesting the retired guest producer.
 pub fn dispatch_return_birth_close_step(&self,produce:impl FnOnce(&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>)->Result<bool,GuestRelayAdmissionFailure>{self.dispatch_original_admission_step(false,true,true,|_,cx|GuestRelayAdmissionCall{result:produce(cx),execution:None})}
 fn dispatch_original_admission_step(&self,requires_execution:bool,cleanup:bool,close_return_birth:bool,produce:impl FnOnce(Option<semio_framework_actor::OriginalGuestExecutionBudget>,&mut semio_framework_job::StepContext<'_>)->GuestRelayAdmissionCall)->Result<bool,GuestRelayAdmissionFailure>{
  if cleanup{let original=self.original.try_lock().map_err(|_|GuestRelayAdmissionFailure::from(invalid("cleanup original source is borrowed")))?;if !original.root.ready(){return Err(GuestRelayAdmissionFailure::from(invalid("cleanup requires an already admitted original source")))}}else if !self.admit_root_step().map_err(GuestRelayAdmissionFailure::from)?{return Ok(false)}
  let Some(input)=(if cleanup{self.begin_actor_cleanup_turn()}else{self.begin_actor_turn(None)}).map_err(|error|GuestRelayAdmissionFailure::from(semio_framework_job::OriginalTurnFailure::from(error)))?else{return Ok(false)};
  let execution=if requires_execution{match if cleanup{self.checkout_actor_cleanup_execution_budget(input)}else{self.checkout_actor_execution_budget(input)}{Ok(execution)=>Some(execution),Err(error)=>return Err(GuestRelayAdmissionFailure{closure:None,primary:Some(error.into()),settlement:self.finish_actor_step(input).err()})}}else{None};
  let callback=|cx:&mut semio_framework_job::StepContext<'_>|Ok(produce(execution,cx));let call=match if close_return_birth{self.dispatch_actor_return_birth_close_step(input,|cx,closed|if closed{callback(cx)}else{Ok(GuestRelayAdmissionCall{result:Ok(()),execution:None})})}else if cleanup{self.dispatch_actor_cleanup_step(input,callback)}else{self.dispatch_actor_step(input,callback)}{Ok(Some(call))=>call,Ok(None)=>return Err(GuestRelayAdmissionFailure{closure:None,primary:Some(invalid("issued admission context became unavailable").into()),settlement:self.finish_actor_step(input).err()}),Err(error)=>return Err(GuestRelayAdmissionFailure{closure:None,primary:Some(error),settlement:self.finish_actor_step(input).err()})};
  if requires_execution&&call.execution.is_none(){return Err(GuestRelayAdmissionFailure{closure:None,primary:call.result.err(),settlement:Some(invalid("admission retains its missing original execution receipt").into())})}
  if let Some(receipt)=call.execution{if let Err(error)=self.receive_narrowed_actor_execution_receipt(input,receipt){return Err(GuestRelayAdmissionFailure{closure:None,primary:call.result.err(),settlement:Some(error.into())})}}
  let settled=self.finish_actor_step(input);
  match(call.result,settled){(Ok(()),Ok(_))=>Ok(true),(result,settlement)=>Err(GuestRelayAdmissionFailure{closure:None,primary:result.err(),settlement:settlement.err()})}
 }
 /// 🔁️ Settles one unit-return slice of the actual operation before control can yield or lose a produced owner.
 pub fn dispatch_operation_step(&self,execution:bool,cleanup:bool,produce:impl FnOnce(&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>)->Result<bool,GuestRelayAdmissionFailure>{
  if !cleanup&&!self.admit_root_step()?{return Ok(false)}
  let generation={let original=self.original.try_lock().map_err(|_|invalid("operation dispatch source is borrowed"))?;let operation=original.operation.as_ref().ok_or_else(||invalid("actual per-operation Source required"))?;if operation.closed||operation.cleanup&&!cleanup||cleanup&&!original.root.ready(){return Err(invalid("operation dispatch cannot restart semantics or birth a cleanup Source").into())}original.root.policy().generation};
  let result=match(execution,cleanup){(true,true)=>self.dispatch_execution_cleanup_step(0,generation,produce),(true,false)=>self.dispatch_execution_step(0,generation,produce),(false,true)=>self.dispatch_cleanup_step(0,generation,produce),(false,false)=>self.dispatch_step(0,generation,produce)};
  let held=match self.original.try_lock(){Ok(original)=>matches!(original.checkout.as_ref(),Some(super::DriverCheckout::Context{slot:0,generation:actual,..})if*actual==generation),Err(_)=>return Err(GuestRelayAdmissionFailure{closure:None,primary:result.err(),settlement:Some(invalid("operation handback source is borrowed").into())})};
  let settlement=if held{self.finish_turn(0,generation).map(|_|()).map_err(Into::into)}else{Ok(())};match(result,settlement){(Ok(ready),Ok(()))=>Ok(ready.is_some()),(result,settlement)=>Err(GuestRelayAdmissionFailure{closure:None,primary:result.err(),settlement:settlement.err()})}
 }
 fn dispatch_guest_reconcile_step(&self,cleanup:bool,produce:impl FnOnce(&mut semio_framework_job::StepContext<'_>,&mut GuestLedger)->Result<(),semio_framework_job::OriginalTurnFailure>)->Result<bool,GuestRelayAdmissionFailure>{
  let generation={let original=self.original.try_lock().map_err(|_|invalid("guest reconciliation source is borrowed"))?;let operation=original.operation.as_ref().ok_or_else(||invalid("guest reconciliation requires its operation"))?;if operation.closed||operation.cleanup&&!cleanup||cleanup&&!original.root.ready(){return Err(invalid("guest reconciliation cannot restart its Source").into())}let(items,bytes,work)=GuestIssuedHistoryHome::ledger_commit_minimum();let(close_items,close_bytes,_)=GuestIssuedHistoryHome::closed_retirement_minimum();let items=items.max(close_items);let drive=original.treasury.policy().drive;let copy=bytes.max(GuestIssuedHistoryHome::journal_claim_minimum_bytes()).max(GuestIssuedHistoryHome::journal_snapshot_minimum_bytes()).max(GuestIssuedHistoryHome::frozen_identity_minimum_bytes()).max(GuestIssuedHistoryHome::header_handback_transfer_minimum_bytes()).max(GuestIssuedHistoryHome::issued_loan_minimum_bytes()).max(GuestIssuedHistoryHome::frozen_retirement_minimum_bytes()).max(close_bytes);if drive.maximum_items<items||drive.maximum_copy_bytes<copy||drive.maximum_depth==0||original.root.policy().turn_fuel<work{return Err(invalid("operation policy cannot fund escrow reconciliation minimum").into())}original.root.policy().generation};
  let result=self.dispatch_original_with_guest_step(0,generation,cleanup,false,|cx,ledger|produce(cx,ledger.ok_or_else(||invalid("guest reconciliation lost its actual ledger"))?));
  let held=match self.original.try_lock(){Ok(original)=>matches!(original.checkout.as_ref(),Some(super::DriverCheckout::Context{slot:0,generation:actual,..})if*actual==generation),Err(_)=>return Err(GuestRelayAdmissionFailure{closure:None,primary:result.err(),settlement:Some(invalid("guest reconciliation handback source is borrowed").into())})};
  let settlement=if held{self.finish_turn(0,generation).map(|_|()).map_err(Into::into)}else{Ok(())};match(result,settlement){(Ok(ready),Ok(()))=>Ok(ready.is_some()),(result,settlement)=>Err(GuestRelayAdmissionFailure{closure:None,primary:result.err(),settlement:settlement.err()})}
 }
 /// ♻️ Closes the same finite operation source; lack of funded progress remains an owned refusal.
 pub async fn close_operation(&self)->Result<(),GuestRelayAdmissionFailure>{
  {let mut original=self.original.try_lock().map_err(|_|invalid("operation close source is borrowed"))?;let Some(operation)=original.operation.as_mut()else{return Err(invalid("per-operation source required for operation close").into())};operation.cleanup=true;}
  loop{
   let before={let mut original=self.original.try_lock().map_err(|_|invalid("operation close source is borrowed"))?;if original.root.terminal_is_empty(){if original.operation.as_ref().is_some_and(|operation|operation.guest.escrow_pending()){return Err(invalid("operation Source cannot close while guest escrow remains").into())}if let Some(operation)=original.operation.as_mut(){operation.closed=true;}return Ok(())}(original.treasury.original_remaining(),original.root.fuel_remaining(),original.checkout.is_some(),original.root.remaining_work().absolute_deadline_us,original.root.clock_source())};
   if self.close_root_step()?{let mut original=self.original.try_lock().map_err(|_|invalid("operation close source is borrowed"))?;if let Some(operation)=original.operation.as_mut(){operation.closed=true;}return Ok(())}
   let after={let original=self.original.try_lock().map_err(|_|invalid("operation close source is borrowed"))?;(original.treasury.original_remaining(),original.root.fuel_remaining(),original.checkout.is_some())};
   if !before.2&&!after.2&&before.0==after.0&&before.1==after.1{return Err(spent("operation cleanup made no funded progress; source remains retained").into())}
   if after.2&&(before.4)().is_none_or(|now|now>=before.3){return Err(spent("operation cleanup still owns an outstanding receipt at its original deadline").into())}
   semio_framework_async::yield_once().await;
  }
 }
}

pub(super) struct ExecutionCredit {pub budget:semio_framework_actor::OriginalGuestExecutionBudget,pub claimed:bool,pub receipt:Option<semio_framework_actor::OriginalGuestExecutionReceipt>}
pub(super) fn execution_fuel(original:&super::WakeDriverState,retirement:bool)->Result<u64,ValueError>{
 Ok(match &original.operation{Some(operation)if!retirement&&!operation.cleanup=>original.root.execution_fuel_remaining().saturating_sub(operation.reserve.execution_fuel),_=>u64::MAX})
}
fn refine_execution_work(issued:u64,observed:u64,performed:u128,redeemed:u64)->Result<u64,ValueError>{
 let fresh=performed.checked_sub(u128::from(redeemed)).and_then(|work|u64::try_from(work).ok()).ok_or_else(||invalid("original VM fresh work receipt is inconsistent"))?;
 let remaining=issued.checked_sub(fresh).ok_or_else(||spent("original VM callback work exceeds its issued Source work"))?;
 Ok(observed.min(remaining))
}
impl GuestRelayWakeDriver {
 /// 🎟️ Lends one sealed VM authorization of this exact live callback and retains its actual receipt.
 fn execute_original(&self,cx:&mut semio_framework_job::StepContext<'_>,produce:impl FnOnce(semio_framework_actor::OriginalGuestExecutionBudget,&mut semio_framework_job::StepContext<'_>)->Option<semio_framework_actor::OriginalGuestExecutionReceipt>)->Result<(),semio_framework_job::OriginalTurnFailure>{
   let mut input=semio_framework_actor::RetainedTurnInput::borrow_original(cx)?;
  let mut state=self.execution.try_lock().map_err(|_|invalid("original VM crossing is exclusively borrowed"))?;
  let credit=state.as_mut().ok_or_else(||invalid("original callback has no issued VM credit"))?;
  if credit.claimed{return Err(invalid("original VM credit was already claimed by its callback").into())}
   input.work.fuel=refine_execution_work(credit.budget.input.work.fuel,input.work.fuel,cx.original_work_units_spent(),cx.reserved_return_work())?;
  let budget=semio_framework_actor::OriginalGuestExecutionBudget{input,fuel:credit.budget.fuel,deadline_us:cx.deadline_us()};budget.validate_narrowing(credit.budget)?;credit.claimed=true;let receipt=produce(budget,cx);credit.receipt=receipt;let receipt=receipt.ok_or_else(||invalid("submitted VM crossing retains its missing actual receipt"))?;receipt.budget.validate_narrowing(budget)?;receipt.validate_for(receipt.budget)?;Ok(())
 }
 /// 🔎️ The request owner removes refusal custody only after the actual source is empty.
 pub fn operation_terminal_is_empty(&self)->Result<bool,ValueError>{let original=self.original.try_lock().map_err(|_|invalid("operation source is borrowed"))?;Ok(original.root.terminal_is_empty()&&original.checkout.is_none()&&!original.operation.as_ref().is_some_and(|operation|operation.guest.escrow_pending())&&self.execution.try_lock().map_err(|_|invalid("original VM credit is borrowed"))?.is_none())}
}

thread_local!{static CURRENT_EXECUTION_DRIVER:std::cell::Cell<(*const GuestRelayWakeDriver,usize)>=const{std::cell::Cell::new((std::ptr::null(),0))};}
struct ExecutionScope{previous:(*const GuestRelayWakeDriver,usize)}
impl Drop for ExecutionScope{fn drop(&mut self){CURRENT_EXECUTION_DRIVER.with(|current|current.set(self.previous));}}
fn current_execution_driver()->*const GuestRelayWakeDriver{CURRENT_EXECUTION_DRIVER.with(|current|current.get().0)}
pub(super) fn with_execution_scope<R>(driver:&GuestRelayWakeDriver,context:usize,produce:impl FnOnce()->R)->R{
 let scope=ExecutionScope{previous:CURRENT_EXECUTION_DRIVER.with(|current|current.replace((driver as*const _,context)))};
 let result=produce();drop(scope);result
}
impl GuestRelayWakeDriver{
 /// 🔌️ Borrows the VM port lent only to this synchronous original callback on this thread.
 pub fn execute_current_original(cx:&mut semio_framework_job::StepContext<'_>,produce:impl FnOnce(semio_framework_actor::OriginalGuestExecutionBudget,&mut semio_framework_job::StepContext<'_>)->Option<semio_framework_actor::OriginalGuestExecutionReceipt>)->Result<(),semio_framework_job::OriginalTurnFailure>{
  let driver=current_execution_driver();
  if driver.is_null()||CURRENT_EXECUTION_DRIVER.with(|current|current.get().1)!=cx as*mut _ as usize{return Err(invalid("original callback has no scoped VM execution port").into())}
  unsafe{(&*driver).execute_original(cx,produce)}
 }
}
