//! 🪙️ Actual Source authority reserves guest logical stock separately from physical host receipts.
#[path="🌱️escrow.rs"]
mod escrow;
#[path="🌱️history.rs"]
mod history;
pub use history::{GuestIssuedHistoryHome,GuestJournaledReceipt,FrozenCaptureProgress,SreValidationProgress,HeaderValidationProgress};
/// 🧾️ Lends only this operation's actual Source-bound guest ledger for one synchronous callback.
pub struct GuestEscrowReconcile<'loan>{ledger:&'loan mut GuestLedger,source:usize,binding:semio_framework_job::OriginalSourceBinding}
impl GuestEscrowReconcile<'_>{
 /// 🌱️ Settles only the exact Source-qualified bootstrap header against this actual issuing ledger.
 pub fn apply_bootstrap(&mut self,history:semio_framework_job::OriginalNativeBorrowed<'_,GuestIssuedHistoryHome>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenBootstrapBorrow<'_>,descriptor:GuestRelayGuestSubloan,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.bootstrap_source(cx)?;GuestIssuedHistoryHome::apply_bootstrap_step(history,frozen,descriptor,self.ledger,cx)}
 /// 🌉️ Redeems a real final bootstrap handback before its inner genuine Source receipt is applied.
 pub fn apply_bootstrap_transition(&mut self,history:semio_framework_job::OriginalNativeBorrowed<'_,GuestIssuedHistoryHome>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.bootstrap_source(cx)?;GuestIssuedHistoryHome::apply_bootstrap_transition_step(history,frozen,self.ledger,cx)}
 fn bootstrap_source(&self,cx:&semio_framework_job::StepContext<'_>)->Result<(),OriginalTurnFailure>{let parent=cx.original_source_parent()?;parent.validate_borrowed_context(cx)?;if parent.source_identity()?!=self.source||!self.binding.matches(cx){return Err(invalid("bootstrap reconciliation changed its actual issuing Source").into())}Ok(())}

 /// 🪦️ Only an exact closed producer with every actual child Source returned may burn its remaining reservation.
 pub fn retire_closed_history_step(&mut self,home:&mut GuestIssuedHistoryHome,producer:OriginalNativeRecipientIdentity,witness:&semio_framework_job::OriginalNativeRetiredWitness,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,OriginalTurnFailure>{let parent=cx.original_source_parent()?;parent.validate_borrowed_context(cx)?;if parent.source_identity()?!=self.source||!self.binding.matches(cx){return Err(invalid("history retirement changed its actual issuer Source").into())}home.retire_closed_step(producer,witness,self.ledger,cx)}
 pub fn apply(&mut self,history:semio_framework_job::OriginalNativeBorrowed<'_,GuestIssuedHistoryHome>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{let parent=cx.original_source_parent()?;parent.validate_borrowed_context(cx)?;if parent.source_identity()?!=self.source||!self.binding.matches(cx){return Err(invalid("guest reconciliation changed its actual parent Source").into())}GuestIssuedHistoryHome::apply_ledger_step(history,frozen,self.ledger,cx)}
}
use super::{consumable_remaining,remaining_beside_reserve,intersect,invalid,spent,GuestRelayWakeDriver,GuestRelayAdmissionCall,GuestRelayAdmissionFailure};
use semio_framework_actor::{RetainedTurnInput,OriginalActorTurnWork,OriginalJobBudget};
use semio_framework_job::{OriginalNativeLease,OriginalNativeRetirement,OriginalNativeRecipientIdentity,OriginalTurnFailure};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,ValueError};

#[derive(Clone,Copy,Default,PartialEq,Eq)]
pub(super) struct GuestUsage{items:usize,copy:usize,capacity:usize,release:usize,work:u64}
impl GuestUsage{
 fn actual(progress:RetainedCloneProgress,work:u64)->Self{Self{items:progress.copied_items,copy:progress.copied_bytes,capacity:progress.retained_capacity_bytes,release:progress.released_bytes,work}}
 fn reservation(grant:RetainedCloneGrant,work:u64)->Self{Self{items:grant.maximum_items,copy:grant.maximum_copy_bytes,capacity:grant.maximum_capacity_bytes,release:grant.maximum_release_bytes,work}}
 fn add(self,other:Self)->Result<Self,ValueError>{let overflow=||invalid("guest logical reservation counter overflow");Ok(Self{items:self.items.checked_add(other.items).ok_or_else(overflow)?,copy:self.copy.checked_add(other.copy).ok_or_else(overflow)?,capacity:self.capacity.checked_add(other.capacity).ok_or_else(overflow)?,release:self.release.checked_add(other.release).ok_or_else(overflow)?,work:self.work.checked_add(other.work).ok_or_else(overflow)?})}
 fn sub(self,other:Self)->Result<Self,ValueError>{let underflow=||invalid("guest escrow stock underflow");Ok(Self{items:self.items.checked_sub(other.items).ok_or_else(underflow)?,copy:self.copy.checked_sub(other.copy).ok_or_else(underflow)?,capacity:self.capacity.checked_sub(other.capacity).ok_or_else(underflow)?,release:self.release.checked_sub(other.release).ok_or_else(underflow)?,work:self.work.checked_sub(other.work).ok_or_else(underflow)?})}
 fn policy(self)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:self.items,maximum_copy_bytes:self.copy,maximum_capacity_bytes:self.capacity,maximum_release_bytes:self.release,maximum_depth:0}}
}
/// 🎫️ This sealed descriptor selects an existing issuer-owned reservation; its data alone never funds a callback.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GuestRelayGuestPurpose{Semantic,Infrastructure}
impl GuestRelayGuestPurpose{fn index(self)->usize{match self{Self::Semantic=>0,Self::Infrastructure=>1}}}
#[derive(Clone,Copy)]
pub struct GuestRelayGuestSubloan{serial:u64,purpose:GuestRelayGuestPurpose,budget:OriginalJobBudget,producer:OriginalNativeRecipientIdentity}
impl GuestRelayGuestSubloan{pub fn budget(&self)->OriginalJobBudget{self.budget}pub fn purpose(&self)->GuestRelayGuestPurpose{self.purpose}pub fn producer_identity(&self)->OriginalNativeRecipientIdentity{self.producer}}
#[derive(Clone,Copy)]
struct GuestHold{descriptor:GuestRelayGuestSubloan,producer:OriginalNativeRecipientIdentity}
#[derive(Default)]
struct GuestAccount{observed:GuestUsage,forfeited:GuestUsage,escrow_held:GuestUsage}
impl GuestAccount{
 fn usage(&self)->Result<GuestUsage,ValueError>{self.observed.add(self.forfeited)?.add(self.escrow_held)}
 fn propose_escrow(&self,held:GuestUsage,redeemed:GuestUsage,released:GuestUsage)->Result<(GuestUsage,GuestUsage),ValueError>{
  let remaining=self.escrow_held.add(held)?.sub(redeemed)?.sub(released)?;
  let observed=self.observed.add(redeemed)?;
  Ok((remaining,observed))
 }
 fn propose_escrow_forfeiture(&self,pending:escrow::Currency)->Result<GuestUsage,ValueError>{
  let extent=|value|usize::try_from(value).map_err(|_|invalid("history held currency exceeds host extent"));
  let held=GuestUsage{items:extent(pending.items)?,copy:extent(pending.copy)?,capacity:extent(pending.capacity)?,release:extent(pending.release)?,work:pending.work};
  if self.escrow_held!=held{return Err(invalid("history retirement cannot forfeit another journal's held currency"))}
  self.forfeited.add(held)
 }
}
#[derive(Clone,Copy)]
struct GuestSettlement{descriptor:GuestRelayGuestSubloan,input:RetainedTurnInput,progress:RetainedCloneProgress,work:u64,fresh_work:u64,producer:OriginalNativeRecipientIdentity}
/// 🧾️ Only the issuing ledger returns this exact settled producer receipt.
#[derive(Clone,Copy)]
pub struct GuestRelayGuestSettlement{actual:GuestSettlement}
impl GuestRelayGuestSettlement{pub fn proves(&self,descriptor:GuestRelayGuestSubloan,input:RetainedTurnInput,progress:RetainedCloneProgress,work:u64,producer:OriginalNativeRecipientIdentity)->bool{let actual=self.actual;actual.descriptor.serial==descriptor.serial&&actual.descriptor.purpose==descriptor.purpose&&actual.descriptor.budget==descriptor.budget&&actual.descriptor.producer==descriptor.producer&&actual.input==input&&actual.progress==progress&&actual.work==work&&actual.producer==producer}}
#[derive(Clone,Copy,Default)]
struct GuestEscrowChange{held:GuestUsage,redeemed:GuestUsage,released:GuestUsage}
#[derive(Default)]
pub(crate) struct GuestLedger{accounts:[GuestAccount;2],hold:Option<GuestHold>,last:Option<GuestSettlement>,escrow_claims:usize,bootstrap_held:GuestUsage}
impl GuestLedger{
 fn propose_cross_loan(&self,changes:[GuestEscrowChange;2],fresh_purpose:GuestRelayGuestPurpose,fresh:GuestUsage)->Result<[(GuestUsage,GuestUsage);2],ValueError>{
  let mut proposal=[(GuestUsage::default(),GuestUsage::default());2];
  for (index,(account,change)) in self.accounts.iter().zip(changes).enumerate(){
   let(held,observed)=account.propose_escrow(change.held,change.redeemed,change.released)?;
   let observed=if index==fresh_purpose.index(){observed.add(fresh)?}else{observed};
   observed.add(account.forfeited)?.add(held)?;
   proposal[index]=(held,observed);
  }
  Ok(proposal)
 }
 pub(crate) fn pending(&self)->bool{self.hold.is_some()}
 /// 🫙️ What the guest still holds in escrow, as items, copy, work, release and capacity.
 pub(crate) fn held(&self)->[u64;5]{let mut held=[self.bootstrap_held.items as u64,self.bootstrap_held.copy as u64,self.bootstrap_held.work as u64,self.bootstrap_held.release as u64,self.bootstrap_held.capacity as u64];for account in &self.accounts{for(total,part)in held.iter_mut().zip([account.escrow_held.items as u64,account.escrow_held.copy as u64,account.escrow_held.work as u64,account.escrow_held.release as u64,account.escrow_held.capacity as u64]){*total=total.saturating_add(part);}}held}
 /// 🔁️ Forgets what earlier commands spent and released; escrow still held stays counted.
 pub(crate) fn renew(&mut self){for account in &mut self.accounts{account.observed=GuestUsage::default();account.forfeited=GuestUsage::default();}}
 pub(crate) fn escrow_pending(&self)->bool{self.bootstrap_held!=GuestUsage::default()||self.escrow_claims!=0||self.accounts.iter().any(|account|account.escrow_held!=GuestUsage::default())}
 fn usage(&self,held:bool)->Result<GuestUsage,ValueError>{let mut usage=self.accounts[0].usage()?.add(self.accounts[1].usage()?)?.add(self.bootstrap_held)?;if held{if let Some(hold)=self.hold{usage=usage.add(GuestUsage::reservation(hold.descriptor.budget.retained_policy,hold.descriptor.budget.fuel))?;}}Ok(usage)}
 pub(super) fn physical_remaining(&self,total:RetainedCloneGrant)->Result<RetainedCloneGrant,ValueError>{consumable_remaining(total,self.usage(true)?.policy())}
 pub(super) fn physical_fuel(&self,total:u64)->Result<u64,ValueError>{total.checked_sub(self.usage(true)?.work).ok_or_else(||spent("host work is held or debited by actual guest authority"))}
 fn logical_remaining(&self,purpose:GuestRelayGuestPurpose,total:RetainedCloneGrant)->Result<RetainedCloneGrant,ValueError>{consumable_remaining(total,self.accounts[purpose.index()].usage()?.add(if purpose==GuestRelayGuestPurpose::Infrastructure{self.bootstrap_held}else{GuestUsage::default()})?.policy())}
 fn logical_fuel(&self,purpose:GuestRelayGuestPurpose,total:u64)->Result<u64,ValueError>{total.checked_sub(self.accounts[purpose.index()].usage()?.add(if purpose==GuestRelayGuestPurpose::Infrastructure{self.bootstrap_held}else{GuestUsage::default()})?.work).ok_or_else(||spent("requested guest purpose work is exhausted"))}
}
fn check_core_wire_grant(grant:RetainedCloneGrant,fuel:u64,header:usize,purpose:GuestRelayGuestPurpose,scope:&str)->Result<(),ValueError>{
 use semio_framework_value::ValueRefusalKind::{OwnershipLimit,WorkLimit};
 use semio_plugin_guest_contract::original_actor_context::{original_core_first_response_reserve,OriginalActorBootstrapReceipt};
 for(items,demand,work)in std::iter::once(original_core_first_response_reserve(header)?).chain((header==200).then(OriginalActorBootstrapReceipt::first_bootstrap_response_reserve)){
  let refusal=if grant.maximum_items<items||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{
   Some((OwnershipLimit,"grant"))
  }else if fuel<work{Some((WorkLimit,"work"))}else{None};
  if let Some((kind,limit))=refusal{
   return Err(ValueError::new(kind,format!("guest Core wire reserve exceeds its actual {limit}: purpose={purpose:?}, scope={scope}, headerBytes={header}; required items={items}, copyBytes={}, capacityBytes={}, releaseBytes={}, depth={}, work={work}; available items={}, copyBytes={}, capacityBytes={}, releaseBytes={}, depth={}, work={fuel}",demand.copy_bytes,demand.capacity_bytes,demand.release_bytes,demand.depth,grant.maximum_items,grant.maximum_copy_bytes,grant.maximum_capacity_bytes,grant.maximum_release_bytes,grant.maximum_depth)));
  }
 }
 Ok(())
}
impl GuestRelayWakeDriver{
 /// 🤝️ Lends this Driver's actual ledger only within its paid original Source callback.
 pub fn dispatch_escrow_reconciliation_step(&self,cleanup:bool,produce:impl FnOnce(&mut semio_framework_job::StepContext<'_>,GuestEscrowReconcile<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>)->Result<bool,super::GuestRelayAdmissionFailure>{self.dispatch_guest_reconcile_step(cleanup,|cx,ledger|{let parent=cx.original_source_parent()?;parent.validate_borrowed_context(cx)?;let source=parent.source_identity()?;let binding=semio_framework_job::OriginalSourceBinding::borrow(cx);produce(cx,GuestEscrowReconcile{ledger,source,binding})})}

 /// 🎟️ Issues a fixed-Core crossing only if both actual scopes fund the shared wire reserve.
 pub fn admit_guest_subloan<T:OriginalNativeRetirement>(&self,producer:&mut OriginalNativeLease<T>,purpose:GuestRelayGuestPurpose,header_bytes:usize)->Result<Option<GuestRelayGuestSubloan>,GuestRelayAdmissionFailure>{self.admit_guest_subloan_inner(producer,purpose,false,Some(header_bytes))}
 /// 🧹️ Issues only funded Infrastructure wire work during original retirement.
 pub fn admit_cleanup_guest_subloan<T:OriginalNativeRetirement>(&self,producer:&mut OriginalNativeLease<T>,header_bytes:usize)->Result<Option<GuestRelayGuestSubloan>,GuestRelayAdmissionFailure>{self.admit_guest_subloan_inner(producer,GuestRelayGuestPurpose::Infrastructure,true,Some(header_bytes))}
 fn admit_guest_subloan_inner<T:OriginalNativeRetirement>(&self,producer:&mut OriginalNativeLease<T>,purpose:GuestRelayGuestPurpose,cleanup:bool,wire_header:Option<usize>)->Result<Option<GuestRelayGuestSubloan>,GuestRelayAdmissionFailure>{
  #[cfg(not(test))] if wire_header.is_none(){return Err(invalid("guest loan requires its fixed Core wire reserve").into())}
  let cancelled_crossing=||ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled,"a cancelled operation cannot start another guest crossing");
  if !cleanup&&self.original_cancelled_now()?{return Err(cancelled_crossing().into())}
  let identity=producer.recipient_identity();let mut verified=false;
  let verify=|_,cx:&mut semio_framework_job::StepContext<'_>|GuestRelayAdmissionCall{result:producer.with_native(cx,|_,cx|{let bytes=std::mem::size_of::<GuestHold>()+std::mem::size_of::<GuestSettlement>()+std::mem::size_of::<bool>();let grant=cx.retained_grant();if (if cleanup{cx.retirement_should_yield()}else{cx.should_yield()})||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(())}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);verified=true;Ok(())}).map(|_|()),execution:None};
  if !(if cleanup{self.dispatch_cleanup_admission_step(false,verify)}else{self.dispatch_admission_step(false,verify)})?||!verified{return Ok(None)}
  let mut original=self.original.try_lock().map_err(|_|invalid("guest reservation issuer is borrowed"))?;
  if original.checkout.is_some(){return Ok(None)}let cancelled=(original.cancelled)()||self.operation_abandoned();if cancelled&&!cleanup{return Err(cancelled_crossing().into())}
  let operation=original.operation.as_ref().ok_or_else(||invalid("guest reservation requires an actual per-operation Source"))?;
  if operation.closed||operation.cleanup&&!cleanup{return Err(invalid("guest semantic admission cannot follow Source cleanup").into())}if operation.guest.pending(){return Err(invalid("guest crossing still owes its exact fixed receipt").into())}
  let physical=operation.guest.physical_remaining(original.treasury.original_remaining())?;
  let beside_cleanup=remaining_beside_reserve(physical,operation.reserve.retained,"cleanup")?;
  let available=if cleanup{beside_cleanup}else{remaining_beside_reserve(beside_cleanup,operation.transit.retained,"transport")?};
  let mut semantic=operation.guest.logical_remaining(GuestRelayGuestPurpose::Semantic,operation.request.retained)?;if cleanup{semantic.maximum_items=0;semantic.maximum_copy_bytes=0;semantic.maximum_capacity_bytes=0;semantic.maximum_release_bytes=0;}let infrastructure=operation.guest.logical_remaining(GuestRelayGuestPurpose::Infrastructure,operation.infrastructure.retained)?;
  let total=GuestUsage::reservation(semantic,0).add(GuestUsage::reservation(infrastructure,0))?;let header_grant=intersect(available,RetainedCloneGrant{maximum_depth:semantic.maximum_depth.max(infrastructure.maximum_depth),..total.policy()});
  let grant=intersect(header_grant,match purpose{GuestRelayGuestPurpose::Semantic=>semantic,GuestRelayGuestPurpose::Infrastructure=>infrastructure});
  let transit_work=if cleanup{0}else{operation.transit.work_fuel};
  let physical_fuel=operation.guest.physical_fuel(original.root.fuel_remaining())?.checked_sub(operation.reserve.work_fuel).and_then(|fuel|fuel.checked_sub(transit_work)).ok_or_else(||spent("guest reservation cannot consume cleanup or transport work"))?;
  let semantic_fuel=if cleanup{0}else{operation.guest.logical_fuel(GuestRelayGuestPurpose::Semantic,operation.request.work_units)?};let infrastructure_fuel=operation.guest.logical_fuel(GuestRelayGuestPurpose::Infrastructure,operation.infrastructure.work_fuel)?;
  let header_fuel=semantic_fuel.checked_add(infrastructure_fuel).ok_or_else(||invalid("guest total work overflow"))?.min(physical_fuel);
  let header_fuel=match operation.guest.last.filter(|last|last.producer==identity){
   Some(last)=>actor_work_limit(last.input.work.fuel,last.fresh_work,last.work,header_fuel)?,
   None=>header_fuel,
  };
  let fuel=header_fuel.min(match purpose{GuestRelayGuestPurpose::Semantic=>semantic_fuel,GuestRelayGuestPurpose::Infrastructure=>infrastructure_fuel});if fuel==0||grant.maximum_items==0{return Err(spent("no guest purpose stock remains beside host cleanup and transport").into())}
  let root_work=original.root.remaining_work();let now=original.root.clock_source()().ok_or_else(||invalid("guest admission requires its original clock"))?;let deadline=if cleanup{let host_window=operation.reserve.maximum_microseconds.checked_sub(operation.infrastructure.maximum_cleanup_microseconds).ok_or_else(||invalid("guest cleanup exceeds its authored window"))?;let host_deadline=root_work.absolute_deadline_us.checked_sub(host_window).ok_or_else(||invalid("host cleanup window exceeds its deadline"))?;now.checked_add(operation.infrastructure.maximum_cleanup_microseconds).ok_or_else(||invalid("guest cleanup deadline overflow"))?.min(host_deadline)}else{root_work.absolute_deadline_us.checked_sub(operation.reserve.maximum_microseconds).ok_or_else(||invalid("guest deadline cannot remove its original cleanup window"))?};if now>=deadline{return Err(spent("guest admission reached its original deadline").into())}
  if let Some(header)=wire_header{check_core_wire_grant(grant,fuel,header,purpose,"purpose")?;check_core_wire_grant(header_grant,header_fuel,header,purpose,"enclosing")?;}let epoch=original.treasury.issue_guest_epoch()?;let input=RetainedTurnInput{operation:original.root.policy().operation,generation:original.root.policy().generation,epoch,work:OriginalActorTurnWork{fuel:header_fuel,..root_work},grant:header_grant};input.validate()?;
  let descriptor=GuestRelayGuestSubloan{serial:semio_framework_trace::allocate_operation_id().0,purpose,budget:OriginalJobBudget{input,retained_policy:grant,fuel,deadline_us:deadline,cancelled},producer:identity};
  let operation=original.operation.as_mut().unwrap();if cleanup{operation.cleanup=true}operation.guest.hold=Some(GuestHold{descriptor,producer:identity});Ok(Some(descriptor))
 }
 /// 🔎️ Reacquires only the exact still-held descriptor of this generation-qualified native producer.
 pub fn pending_guest_subloan<T:OriginalNativeRetirement>(&self,producer:&OriginalNativeLease<T>)->Result<Option<GuestRelayGuestSubloan>,ValueError>{
  let original=self.original.try_lock().map_err(|_|invalid("guest reservation issuer is borrowed"))?;if original.checkout.is_some(){return Ok(None)}let Some(operation)=original.operation.as_ref()else{return Err(invalid("guest reservation requires its original operation"))};let Some(hold)=operation.guest.hold else{return Ok(None)};if hold.producer!=producer.recipient_identity()||hold.descriptor.producer!=hold.producer{return Err(invalid("guest reservation belongs to another native producer"))}Ok(Some(hold.descriptor))
 }
 /// 🧾️ Charges only the actual returned guest receipt; host physical spending remains in its own original ledger.
 pub fn receive_guest_subloan(&self,descriptor:GuestRelayGuestSubloan,input:RetainedTurnInput,progress:RetainedCloneProgress,work:u64)->Result<(),ValueError>{self.receive_guest_subloan_witness(descriptor,input,progress,work).map(|_|())}
 /// 🪪️ Returns an opaque witness only after the issuer has accepted this exact receipt.
 pub fn receive_guest_subloan_witness(&self,descriptor:GuestRelayGuestSubloan,input:RetainedTurnInput,progress:RetainedCloneProgress,work:u64)->Result<GuestRelayGuestSettlement,ValueError>{
  let mut original=self.original.try_lock().map_err(|_|invalid("guest receipt issuer is borrowed"))?;if original.checkout.is_some(){return Err(invalid("guest receipt waits for its actual host callback handback"))}
  let operation=original.operation.as_mut().ok_or_else(||invalid("guest receipt requires its original operation"))?;if operation.closed{return Err(invalid("closed operation cannot receive guest receipts"))}let ledger=&mut operation.guest;let Some(hold)=ledger.hold else{if ledger.last.is_some_and(|last|last.descriptor.serial==descriptor.serial&&last.descriptor.purpose==descriptor.purpose&&last.descriptor.budget==descriptor.budget&&last.descriptor.producer==descriptor.producer&&last.input==input&&last.progress==progress&&last.work==work){return Ok(GuestRelayGuestSettlement{actual:ledger.last.unwrap()})}return Err(invalid("guest reservation was already returned with a different receipt"))};
  if hold.descriptor.serial!=descriptor.serial||hold.descriptor.purpose!=descriptor.purpose||hold.descriptor.budget!=descriptor.budget||descriptor.producer!=hold.producer||input!=hold.descriptor.budget.input||!progress.fits(hold.descriptor.budget.retained_policy)||work>hold.descriptor.budget.fuel{return Err(invalid("guest receipt changes its actual reservation or exceeds its held stock"))}
  let account=&mut ledger.accounts[descriptor.purpose.index()];let observed=account.observed.add(GuestUsage::actual(progress,work))?;account.observed=observed;let actual=GuestSettlement{descriptor,input,progress,work,fresh_work:work,producer:hold.producer};ledger.last=Some(actual);ledger.hold=None;Ok(GuestRelayGuestSettlement{actual})
 }
 /// 🏁️ A forfeited logical hold requires paid retirement of its actual generation-qualified producer and every child Source.
 pub(crate) fn forfeit_guest_subloan_step(&self)->Result<bool,GuestRelayAdmissionFailure>{
  let hold={let original=self.original.try_lock().map_err(|_|invalid("guest forfeit issuer is borrowed"))?;let Some(operation)=original.operation.as_ref()else{return Ok(true)};let Some(hold)=operation.guest.hold else{return Ok(true)};if original.root.native_sources_pending(){return Ok(false)}hold};
  let mut witnessed=false;if !self.dispatch_cleanup_admission_step(false,|_,cx|{let result=(||{if let Some(witness)=cx.original_native_retired_witness(hold.producer)?{if !witness.proves(hold.producer,cx){return Err(invalid("guest forfeit received another producer's closure witness").into())}witnessed=true;}Ok(())})();GuestRelayAdmissionCall{result,execution:None}})?||!witnessed{return Ok(false)}
  let mut original=self.original.try_lock().map_err(|_|invalid("guest forfeit issuer is borrowed"))?;let ledger=&mut original.operation.as_mut().ok_or_else(||invalid("guest forfeit lost its original operation"))?.guest;
  let actual=ledger.hold.ok_or_else(||invalid("guest hold changed during paid producer retirement"))?;if actual.descriptor.serial!=hold.descriptor.serial{return Err(invalid("guest forfeit belongs to another pending reservation").into())}
  let account=&mut ledger.accounts[hold.descriptor.purpose.index()];account.forfeited=account.forfeited.add(GuestUsage::reservation(hold.descriptor.budget.retained_policy,hold.descriptor.budget.fuel))?;ledger.hold=None;Ok(true)
 }
}
/// 🧮️ Bound the next actor header by the full wire receipt. Only fresh work debits the purpose ledger.
fn actor_work_limit(previous:u64,fresh:u64,aggregate:u64,available:u64)->Result<u64,ValueError>{
 if aggregate<fresh{return Err(invalid("guest aggregate work is smaller than its fresh work"))}
 previous.checked_sub(aggregate).map(|remaining|remaining.min(available)).ok_or_else(||invalid("settled guest work exceeds its enclosing input"))
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn released_escrow_does_not_renew_actor_work(){
  let cases:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/actor-work.json")).unwrap();
  for case in cases.as_array().unwrap(){
   let number=|key:&str|case[key].as_u64().unwrap();
   assert_eq!(actor_work_limit(number("previous"),number("fresh"),case["aggregate"].as_u64().unwrap_or(number("fresh")),number("available")).ok(),case["next"].as_u64());
  }
 }

 fn retire_fixture_producer(driver:&GuestRelayWakeDriver,producer:OriginalNativeRecipientIdentity)->semio_framework_job::OriginalNativeRetiredWitness{
  let mut closed=false;
  for _ in 0..256{
   driver.dispatch_cleanup_admission_step(false,|_,cx|GuestRelayAdmissionCall{
    result:cx.close_original_native_recipient_step(producer).map(|done|closed=done),execution:None,
   }).unwrap();
   if closed{break}
  }
  assert!(closed);
  for _ in 0..256{
   let mut witness=None;
   driver.dispatch_return_birth_close_step(|cx|{
    witness=cx.original_native_retired_witness(producer)?;
    Ok(())
   }).unwrap();
   if let Some(witness)=witness{return witness}
  }
  panic!("producer retirement did not return every child Source")
 }

 #[test]
 fn wire_grant_refuses_each_unfunded_scope(){
  use semio_framework_value::ValueRefusalKind::{OwnershipLimit,WorkLimit};
  for header in [144,152,184]{
   let(items,demand,work)=semio_plugin_guest_contract::original_actor_context::original_core_first_response_reserve(header).unwrap();
   let grant=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
   let purpose=GuestRelayGuestPurpose::Infrastructure;
   assert!(check_core_wire_grant(grant,work,header,purpose,"purpose").is_ok());
   for (denied,axis,required,available) in [
    (RetainedCloneGrant{maximum_items:items-1,..grant},"items",items,items-1),
    (RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant},"copyBytes",demand.copy_bytes,demand.copy_bytes-1),
    (RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes-1,..grant},"capacityBytes",demand.capacity_bytes,demand.capacity_bytes-1),
    (RetainedCloneGrant{maximum_release_bytes:demand.release_bytes-1,..grant},"releaseBytes",demand.release_bytes,demand.release_bytes-1),
    (RetainedCloneGrant{maximum_depth:0,..grant},"depth",demand.depth,0),
   ]{
    let error=check_core_wire_grant(denied,work,header,purpose,"purpose").unwrap_err();
    assert_eq!(error.kind,OwnershipLimit);
    let (required_stock,available_stock)=error.message.split_once("; available ").unwrap();
    assert!(required_stock.contains(&format!("purpose=Infrastructure, scope=purpose, headerBytes={header}")));
    assert!(required_stock.contains(&format!("{axis}={required}")));
    assert!(available_stock.contains(&format!("{axis}={available}")));
   }
   let error=check_core_wire_grant(grant,work-1,header,purpose,"enclosing").unwrap_err();
   assert_eq!(error.kind,WorkLimit);
   let (required_stock,available_stock)=error.message.split_once("; available ").unwrap();
   assert!(required_stock.contains("scope=enclosing"));
   assert!(required_stock.ends_with(&format!("work={work}")));
   assert!(available_stock.ends_with(&format!("work={}",work-1)));
   assert!(check_core_wire_grant(grant,work,136,purpose,"purpose").is_err());
  }
 }
 #[test]
 fn five_axis_escrow_conserves_purpose_stock(){
  let law:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/escrow-ledger.json")).unwrap();
  let words=|row:&serde_json::Value|serde_json::from_value::<[u64;5]>(row.clone()).unwrap();
  let parse=|row:&serde_json::Value|{
   let [items,copy,capacity,release,work]=words(row);
   let native=|value|usize::try_from(value).unwrap();
   GuestUsage{items:native(items),copy:native(copy),capacity:native(capacity),release:native(release),work}
  };
  for row in law["settlements"].as_array().unwrap(){
   let name=row["name"].as_str().unwrap();
   let mut ledger=GuestLedger::default();
   let held=parse(&row["held"]);
   let observed=parse(&row["observed"]);
   ledger.accounts[0]=GuestAccount{escrow_held:held,observed,forfeited:parse(&row["forfeited"])};
   let change=GuestEscrowChange{held:parse(&row["reserve"]),redeemed:parse(&row["redeem"]),released:parse(&row["release"])};
   let fresh=parse(&row["fresh"]);
   let result=ledger.propose_cross_loan([change,GuestEscrowChange::default()],GuestRelayGuestPurpose::Infrastructure,fresh);
   assert!(ledger.accounts[0].escrow_held==held&&ledger.accounts[0].observed==observed,"{name}");
   assert!(ledger.accounts[1].usage().unwrap()==GuestUsage::default(),"{name}");
   let expected=&row["expected"];
   if expected.is_null(){assert!(result.is_err(),"{name}");continue}
   let [(held,observed),(infrastructure_held,infrastructure_observed)]=result.unwrap();
   assert!(held==parse(&expected["held"])&&observed==parse(&expected["observed"]),"{name}");
   assert!(infrastructure_held==GuestUsage::default()&&infrastructure_observed==fresh,"{name}");
   ledger.accounts[0].escrow_held=held;
   ledger.accounts[0].observed=observed;
   ledger.accounts[1].observed=infrastructure_observed;
   assert!(ledger.usage(false).unwrap()==parse(&expected["total"]),"{name}");
  }
  for row in law["retirements"].as_array().unwrap(){
   let name=row["name"].as_str().unwrap();
   let held=parse(&row["held"]);
   let forfeited=parse(&row["forfeited"]);
   let account=GuestAccount{escrow_held:held,forfeited,..Default::default()};
   let [items,copy,capacity,release,work]=words(&row["journal"]);
   let result=account.propose_escrow_forfeiture(escrow::Currency{items,copy,capacity,release,work});
   let expected=&row["expected"];
   if expected.is_null(){assert!(result.is_err(),"{name}");continue}
   let retired=GuestAccount{forfeited:result.unwrap(),..Default::default()};
   assert!(retired.forfeited==parse(expected)&&retired.usage().unwrap()==account.usage().unwrap(),"{name}");
  }
 }
 #[test]
 fn five_axis_escrow_rejects_unrepresentable_balances(){
  let mut ledger=GuestLedger::default();
  ledger.accounts[0].escrow_held=GuestUsage{capacity:usize::MAX,release:1,..Default::default()};
  let one_capacity=GuestUsage{capacity:1,..Default::default()};
  let no_change=GuestEscrowChange::default();
  let reserve=GuestEscrowChange{held:one_capacity,..Default::default()};
  assert!(ledger.propose_cross_loan([reserve,no_change],GuestRelayGuestPurpose::Infrastructure,GuestUsage::default()).is_err());
  assert!(ledger.propose_cross_loan([no_change,no_change],GuestRelayGuestPurpose::Semantic,one_capacity).is_err());
  ledger.accounts[0].escrow_held.capacity=0;
  ledger.accounts[0].forfeited.release=usize::MAX;
  assert!(ledger.accounts[0].propose_escrow_forfeiture(escrow::Currency{release:1,..Default::default()}).is_err());
 }
 #[test]
 fn escrow_held_stock_stays_in_its_origin_purpose_and_physical_total(){
  let mut ledger=GuestLedger::default();ledger.accounts[0].escrow_held=GuestUsage{items:3,copy:17,work:5,..Default::default()};let total=RetainedCloneGrant{maximum_items:10,maximum_copy_bytes:100,maximum_capacity_bytes:200,maximum_release_bytes:200,maximum_depth:8};let physical=ledger.physical_remaining(total).unwrap();assert_eq!((physical.maximum_items,physical.maximum_copy_bytes),(7,83));let semantic=ledger.logical_remaining(GuestRelayGuestPurpose::Semantic,total).unwrap();let infrastructure=ledger.logical_remaining(GuestRelayGuestPurpose::Infrastructure,total).unwrap();assert_eq!((semantic.maximum_items,semantic.maximum_copy_bytes),(7,83));assert_eq!((infrastructure.maximum_items,infrastructure.maximum_copy_bytes),(10,100));assert_eq!(ledger.physical_fuel(20).unwrap(),15);assert_eq!(ledger.logical_fuel(GuestRelayGuestPurpose::Infrastructure,20).unwrap(),20);
 }
 #[test]
 fn guest_logical_holds_and_forfeits_never_become_physical_clone_receipts(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
  let usage=|row:&serde_json::Value|GuestUsage{items:row[0].as_u64().unwrap()as usize,copy:row[1].as_u64().unwrap()as usize,capacity:row[2].as_u64().unwrap()as usize,release:row[3].as_u64().unwrap()as usize,work:row[4].as_u64().unwrap()};
  let total=usage(&fixture["total"]);let base=usage(&fixture["cleanup"]).add(usage(&fixture["transit"])).unwrap();
  for row in fixture["cases"].as_array().unwrap(){let mut debit=base.add(usage(&row["observed"])).unwrap().add(usage(&row["forfeited"])).unwrap();if row["held"].as_bool().unwrap(){debit=debit.add(usage(&fixture["hold"])).unwrap()}let actual=consumable_remaining(total.policy(),debit.policy()).unwrap();assert_eq!([actual.maximum_items as u64,actual.maximum_copy_bytes as u64,actual.maximum_capacity_bytes as u64,actual.maximum_release_bytes as u64,total.work-debit.work],serde_json::from_value::<[u64;5]>(row["expected"].clone()).unwrap());}
 }
 #[test]
 fn purpose_headers_share_only_the_actual_remaining_total(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let fixture=&fixture["purposes"];
  let usage=|row:&serde_json::Value|GuestUsage{items:row[0].as_u64().unwrap()as usize,copy:row[1].as_u64().unwrap()as usize,capacity:row[2].as_u64().unwrap()as usize,release:row[3].as_u64().unwrap()as usize,work:row[4].as_u64().unwrap()};
  for row in fixture["cases"].as_array().unwrap(){let mut ledger=GuestLedger::default();ledger.accounts[0].observed=usage(&row["semanticSpent"]);ledger.accounts[1].observed=usage(&row["infrastructureSpent"]);let mut remaining=[GuestUsage::default();2];for(index,key)in ["semantic","infrastructure"].iter().enumerate(){let purpose=if index==0{GuestRelayGuestPurpose::Semantic}else{GuestRelayGuestPurpose::Infrastructure};let total=usage(&fixture[*key]);remaining[index]=GuestUsage::reservation(ledger.logical_remaining(purpose,total.policy()).unwrap(),ledger.logical_fuel(purpose,total.work).unwrap());}let header=remaining[0].add(remaining[1]).unwrap();let scope=remaining[if row["purpose"]=="semantic"{0}else{1}];let array=|u:GuestUsage|[u.items as u64,u.copy as u64,u.capacity as u64,u.release as u64,u.work];assert_eq!(array(header),serde_json::from_value::<[u64;5]>(row["expectedHeader"].clone()).unwrap());assert_eq!(array(scope),serde_json::from_value::<[u64;5]>(row["expectedScope"].clone()).unwrap());}
 }
 #[test]
 fn real_source_guest_hold_refuses_foreign_receipts_and_forfeits_only_after_paid_native_producer_retirement(){
  struct Producer(bool);
  impl OriginalNativeRetirement for Producer{
   fn close_on_source(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.0{return Ok(true)}if cx.retirement_should_yield()||cx.retained_grant().maximum_items==0||cx.retained_grant().maximum_copy_bytes<1{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})?;cx.consume_fuel(1);self.0=true;Ok(true)}
   fn terminal_is_empty(&self)->bool{self.0}
  }
  impl Drop for Producer{fn drop(&mut self){assert!(std::thread::panicking()||(self.0),"actual native producer requires paid close");}}
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let caps:super::super::GuestRelayOperationCaps=serde_json::from_value(fixture["caps"].clone()).unwrap();let request:super::super::GuestRelayOperationRequest=serde_json::from_value(fixture["cases"][0]["request"].clone()).unwrap();let driver=caps.issue(request,||Some(1000),Box::new(||false)).unwrap();let mut input=Some(Producer(false));let mut lease=None;
  for _ in 0..64{driver.dispatch_admission_step(false,|_,cx|GuestRelayAdmissionCall{result:cx.admit_original_native(&mut input,&mut lease).map(|_|()),execution:None}).unwrap();if lease.is_some(){break}}assert!(input.is_none());let mut lease=lease.unwrap();
  let rows:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/rebind.json")).unwrap();
  let producer=lease.recipient_identity();
  let mut book=super::escrow::GuestEscrowBook::default();
  let purpose=GuestRelayGuestPurpose::Semantic;
  let row=|name:&str|serde_json::from_value::<[u64;23]>(rows[name].clone()).unwrap();
  book.apply_claim(0,row("scope"),producer,purpose).unwrap();
  for next in [row("transferred"),row("settled")]{
   for check in 0..6{book.verify_slot_field(0,producer,purpose,&next,check).unwrap()}
   assert!(book.verify_slot_field(0,producer,GuestRelayGuestPurpose::Infrastructure,&next,0).is_err());
   let mut foreign=next;foreign[6]+=1;
   assert!(book.verify_slot_field(0,producer,purpose,&foreign,0).is_err());
   let mut regressed=next;regressed[13]=0;
   assert!(book.verify_slot_field(0,producer,purpose,&regressed,1).is_err());
   book.apply_claim(0,next,producer,purpose).unwrap();
  }
  let mut moved=row("settled");moved[3]+=1;
  assert!(book.verify_slot_field(0,producer,purpose,&moved,0).is_err());
  let mut actual_parent=false;for _ in 0..32{if driver.dispatch_operation_step(false,false,|cx|{lease.with_native(cx,|_,_|{actual_parent=true;Ok(())})?;Ok(())}).unwrap(){break}}assert!(actual_parent);
  let mut refused_wire=false;for _ in 0..32{match driver.admit_guest_subloan(&mut lease,GuestRelayGuestPurpose::Semantic,144){Ok(None)=>{},Err(_)=>{refused_wire=true;break},Ok(Some(_))=>panic!("underfunded wire loan was issued")}}assert!(refused_wire);assert!(driver.pending_guest_subloan(&lease).unwrap().is_none());
  driver.original.try_lock().unwrap().operation.as_mut().unwrap().guest.bootstrap_held.work=7;
  let mut infrastructure=None;for _ in 0..32{infrastructure=driver.admit_guest_subloan_inner(&mut lease,GuestRelayGuestPurpose::Infrastructure,false,None).unwrap();if infrastructure.is_some(){break}}let infrastructure=infrastructure.unwrap();let infrastructure_budget=infrastructure.budget();assert_eq!(driver.pending_guest_subloan(&lease).unwrap().unwrap().budget(),infrastructure_budget);assert!(infrastructure_budget.input.grant.maximum_capacity_bytes>request.retained.maximum_capacity_bytes);driver.receive_guest_subloan(infrastructure,infrastructure_budget.input,RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()},1).unwrap();
  driver.original.try_lock().unwrap().operation.as_mut().unwrap().guest.bootstrap_held.work=0;
  let mut first=None;for _ in 0..32{first=driver.admit_guest_subloan_inner(&mut lease,GuestRelayGuestPurpose::Semantic,false,None).unwrap();if first.is_some(){break}}let first=first.unwrap();let budget=first.budget();assert_eq!(budget.fuel,request.work_units);assert_eq!(budget.input.work.fuel+1,infrastructure_budget.input.work.fuel);assert_eq!(budget.retained_policy.maximum_capacity_bytes,request.retained.maximum_capacity_bytes);assert!(driver.receive_guest_subloan(first,RetainedTurnInput{epoch:budget.input.epoch+1,..budget.input},Default::default(),0).is_err());assert!(!driver.forfeit_guest_subloan_step().unwrap());
  let before=driver.original.try_lock().unwrap().treasury.original_remaining();let spent=RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()};let producer=lease.recipient_identity();let proof=driver.receive_guest_subloan_witness(first,budget.input,spent,1).unwrap();let law:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/settlement.json")).unwrap();assert_eq!(proof.proves(first,budget.input,spent,1,producer),law[0]["accepted"].as_bool().unwrap());assert_eq!(proof.proves(first,RetainedTurnInput{epoch:budget.input.epoch+1,..budget.input},spent,1,producer),law[1]["accepted"].as_bool().unwrap());assert_eq!(before,driver.original.try_lock().unwrap().treasury.original_remaining());assert!(driver.receive_guest_subloan(first,budget.input,RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()},1).is_ok());assert!(driver.receive_guest_subloan(first,budget.input,Default::default(),0).is_err());
  let mut pending=None;for _ in 0..32{pending=driver.admit_guest_subloan_inner(&mut lease,GuestRelayGuestPurpose::Semantic,false,None).unwrap();if pending.is_some(){break}}let pending=pending.unwrap();assert!(!driver.forfeit_guest_subloan_step().unwrap());drop(lease);
  retire_fixture_producer(&driver,producer);
  assert!(driver.forfeit_guest_subloan_step().unwrap());
  for _ in 0..256{if driver.close_root_step().unwrap(){break}}assert!(driver.operation_terminal_is_empty().unwrap());let original=driver.original.try_lock().unwrap();let ledger=&original.operation.as_ref().unwrap().guest;assert_eq!(ledger.accounts[0].observed.work,1);assert_eq!(ledger.accounts[0].forfeited.work,pending.budget().fuel);assert!(!ledger.pending());
 }

 #[test]
 fn reconciliation_lends_the_actual_ledger_inside_its_source_callback(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let caps:super::super::GuestRelayOperationCaps=serde_json::from_value(fixture["caps"].clone()).unwrap();let request:super::super::GuestRelayOperationRequest=serde_json::from_value(fixture["cases"][0]["request"].clone()).unwrap();let driver=caps.issue(request,||Some(1000),Box::new(||false)).unwrap();let mut seen=false;
  let mut admitted=false;for _ in 0..64{admitted=driver.admit_root_step().unwrap();if admitted{break}}assert!(admitted);
  for _ in 0..64{driver.dispatch_escrow_reconciliation_step(false,|cx,session|{assert!(driver.original.try_lock().is_err());assert!(!session.ledger.pending());let parent=cx.original_source_parent()?;parent.validate_borrowed_context(cx)?;assert_eq!(parent.source_identity()?,session.source);assert!(session.binding.matches(cx));seen=true;Ok(())}).unwrap();if seen{break}}assert!(seen);for _ in 0..256{if driver.close_root_step().unwrap(){break}}assert!(driver.operation_terminal_is_empty().unwrap());
 }
 #[test]
 fn a_long_lived_instance_has_its_whole_currencies_for_every_command(){
  let total=RetainedCloneGrant{maximum_items:100,maximum_copy_bytes:100,maximum_capacity_bytes:100,maximum_release_bytes:100,maximum_depth:8};
  let spent=GuestUsage{items:40,copy:40,work:40,release:90,capacity:40,..Default::default()};
  let held=GuestUsage{items:1,release:2,..Default::default()};
  let mut ledger=GuestLedger::default();ledger.accounts[1].escrow_held=held;
  for command in 0..1_000{
   let remaining=ledger.logical_remaining(GuestRelayGuestPurpose::Infrastructure,total).unwrap();
   assert_eq!((remaining.maximum_items,remaining.maximum_release_bytes),(99,98),"command {command}");
   ledger.accounts[1].observed=spent;ledger.accounts[1].forfeited=held;
   ledger.renew();
  }
 }
 #[test]
 fn cross_loan_proposal_is_atomic_across_purposes(){let mut ledger=GuestLedger::default();ledger.accounts[0].escrow_held=GuestUsage{copy:17,..Default::default()};let semantic=GuestEscrowChange{redeemed:GuestUsage{copy:7,..Default::default()},released:GuestUsage{copy:4,..Default::default()},..Default::default()};let fresh=GuestUsage{copy:2,..Default::default()};let proposal=ledger.propose_cross_loan([semantic,GuestEscrowChange::default()],GuestRelayGuestPurpose::Infrastructure,fresh).unwrap();assert_eq!(proposal[0].0.copy,6);assert_eq!(proposal[0].1.copy,7);assert_eq!(proposal[1].1.copy,2);assert_eq!(ledger.accounts[0].escrow_held.copy,17);let invalid=GuestEscrowChange{released:GuestUsage{copy:1,..Default::default()},..Default::default()};assert!(ledger.propose_cross_loan([semantic,invalid],GuestRelayGuestPurpose::Infrastructure,fresh).is_err());assert_eq!(ledger.accounts[0].escrow_held.copy,17);assert_eq!(ledger.accounts[1].observed.copy,0);}

 #[test]
 fn durable_escrow_fences_close_without_blocking_the_next_receipt(){let mut ledger=GuestLedger::default();assert!(!ledger.pending());assert!(!ledger.escrow_pending());ledger.accounts[0].escrow_held=GuestUsage{copy:1,..Default::default()};assert!(!ledger.pending());assert!(ledger.escrow_pending());ledger.accounts[0].escrow_held=GuestUsage::default();ledger.escrow_claims=1;assert!(ledger.escrow_pending());ledger.escrow_claims=0;assert!(!ledger.escrow_pending());}

 #[test]
 fn cancelled_guest_cleanup_uses_only_infrastructure_and_preserves_the_host_window(){
  use std::sync::atomic::{AtomicU64,Ordering};static NOW:AtomicU64=AtomicU64::new(0);fn clock()->Option<u64>{Some(NOW.load(Ordering::SeqCst))}
  struct Producer(bool);impl OriginalNativeRetirement for Producer{fn close_on_source(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.0{return Ok(true)}if cx.retirement_should_yield()||cx.retained_grant().maximum_items==0{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);self.0=true;Ok(true)}fn terminal_is_empty(&self)->bool{self.0}}impl Drop for Producer{fn drop(&mut self){assert!(std::thread::panicking()||(self.0))}}
  let base:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let law:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/cleanup.json")).unwrap();let mut caps:super::super::GuestRelayOperationCaps=serde_json::from_value(base["caps"].clone()).unwrap();caps.cleanup.maximum_microseconds=law["hostReserve"].as_u64().unwrap();caps.infrastructure.maximum_cleanup_microseconds=law["guestWindow"].as_u64().unwrap();let mut request:super::super::GuestRelayOperationRequest=serde_json::from_value(base["cases"][0]["request"].clone()).unwrap();request.maximum_elapsed_microseconds=law["lifetime"].as_u64().unwrap();
  for row in law["cases"].as_array().unwrap(){NOW.store(law["birth"].as_u64().unwrap(),Ordering::SeqCst);let driver=caps.issue(request,clock,Box::new(||false)).unwrap();let mut input=Some(Producer(false));let mut lease=None;for _ in 0..64{driver.dispatch_admission_step(false,|_,cx|GuestRelayAdmissionCall{result:cx.admit_original_native(&mut input,&mut lease).map(|_|()),execution:None}).unwrap();if lease.is_some(){break}}let mut lease=lease.unwrap();driver.abandon_operation();NOW.store(row["now"].as_u64().unwrap(),Ordering::SeqCst);let mut loan=None;let mut refused=false;for _ in 0..64{match driver.admit_guest_subloan_inner(&mut lease,GuestRelayGuestPurpose::Infrastructure,true,None){Ok(Some(value))=>{loan=Some(value);break},Ok(None)=>{},Err(_)=>{refused=true;break}}}assert_eq!(loan.is_some(),row["allowed"].as_bool().unwrap());if let Some(loan)=loan{let budget=loan.budget();assert_eq!(budget.deadline_us,row["deadline"].as_u64().unwrap());assert_eq!(budget.cancelled,law["cancelled"].as_bool().unwrap());assert!(budget.input.work.fuel<=caps.infrastructure.work_fuel);assert!(budget.input.grant.maximum_items<=caps.infrastructure.retained.maximum_items);assert!(driver.admit_guest_subloan_inner(&mut lease,GuestRelayGuestPurpose::Semantic,false,None).is_err());driver.receive_guest_subloan(loan,budget.input,RetainedCloneProgress{copied_items:1,..Default::default()},1).unwrap();}else{assert!(refused)}drop(lease);for _ in 0..512{if driver.close_root_step().unwrap(){break}}assert!(driver.operation_terminal_is_empty().unwrap());}
 }


 #[test]
 fn closed_producer_forfeit_retires_the_actual_unloaned_history_before_source_close(){
  struct Producer(bool);impl OriginalNativeRetirement for Producer{fn close_on_source(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.0{return Ok(true)}if cx.retirement_should_yield()||cx.retained_grant().maximum_items==0||cx.retained_grant().maximum_copy_bytes<1{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})?;cx.consume_fuel(1);self.0=true;Ok(true)}fn terminal_is_empty(&self)->bool{self.0}}impl Drop for Producer{fn drop(&mut self){assert!(std::thread::panicking()||(self.0))}}
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let mut caps:super::super::GuestRelayOperationCaps=serde_json::from_value(fixture["caps"].clone()).unwrap();caps.cleanup.retained.maximum_copy_bytes=caps.admission.maximum_copy_bytes;assert!(GuestIssuedHistoryHome::closed_retirement_minimum().1<caps.cleanup.retained.maximum_copy_bytes);let request:super::super::GuestRelayOperationRequest=serde_json::from_value(fixture["cases"][0]["request"].clone()).unwrap();let driver=caps.issue(request,||Some(1000),Box::new(||false)).unwrap();
  let mut producer=Some(Producer(false));let mut history=Some(GuestIssuedHistoryHome::empty());let mut producer_lease=None;let mut history_lease=None;
  for _ in 0..128{driver.dispatch_admission_step(false,|_,cx|{let result=(||{if producer_lease.is_none(){cx.admit_original_native(&mut producer,&mut producer_lease)?;}if history_lease.is_none(){cx.admit_original_native(&mut history,&mut history_lease)?;}Ok(())})();GuestRelayAdmissionCall{result,execution:None}}).unwrap();if producer_lease.is_some()&&history_lease.is_some(){break}}assert!(producer.is_none()&&history.is_none());let mut producer_lease=producer_lease.unwrap();let history_lease=history_lease.unwrap();let producer_id=producer_lease.recipient_identity();let history_id=history_lease.recipient_identity();
  let mut loan=None;for _ in 0..64{loan=driver.admit_guest_subloan_inner(&mut producer_lease,GuestRelayGuestPurpose::Semantic,false,None).unwrap();if loan.is_some(){break}}let loan=loan.unwrap();drop(producer_lease);drop(history_lease);driver.abandon_operation();
  let witness=retire_fixture_producer(&driver,producer_id);
  let mut retired=false;for _ in 0..256{driver.dispatch_escrow_reconciliation_step(true,|cx,mut issuer|{cx.with_original_native_root_step::<GuestIssuedHistoryHome>(history_id,|home,cx|{retired=issuer.retire_closed_history_step(home,producer_id,&witness,cx)?;Ok(())})?;Ok(())}).unwrap();if retired{break}}assert!(retired);
  {let original=driver.original.try_lock().unwrap();let ledger=&original.operation.as_ref().unwrap().guest;assert_eq!(ledger.accounts[0].observed.work,0);assert_eq!(ledger.accounts[0].forfeited.work,loan.budget().fuel);assert!(!ledger.pending()&&!ledger.escrow_pending());}
  let mut history_closed=false;
  for _ in 0..256{
   driver.dispatch_cleanup_admission_step(false,|_,cx|GuestRelayAdmissionCall{
    result:cx.close_original_native_recipient_step(history_id).map(|done|history_closed=done),execution:None,
   }).unwrap();
   if history_closed{break}
  }
  assert!(history_closed);
  for _ in 0..256{if driver.close_root_step().unwrap(){break}}assert!(driver.operation_terminal_is_empty().unwrap());
 }
}
