//! 🎟️ Original actor input and paid authorities remain in place across admitted turns.
use semio_framework_actor_retained_turn::{RetainedTurnInput,OriginalActorSuccession,OriginalActorTurnWork};
use semio_framework_async::{CancelToken,CancelTokenRetirement,CancelTokenRetirementError};
use semio_framework_job::{OriginalRetirementPump, Generation, OperationId, OriginalCallerSourceAdmission, OriginalCallerSourceParent, OriginalJobDecodeOwner, OriginalSourceTurn, OriginalTurnFailure, StepBudget, StepContext, StepContextReturnOrigin};
use semio_framework_job_payload::{JobPayloadAuthority};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,ValueRefusalKind};
use std::mem::ManuallyDrop;

pub type OriginalActorAdmissionFailure=OriginalTurnFailure;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct OriginalActorAdmission{pub ready:bool,pub progress:RetainedCloneProgress}
#[derive(Debug,semio_framework_value::RetireOwned)]
pub enum OriginalActorContextError{Refused(ValueError),Cancellation(CancelTokenRetirementError),CancellationReceipt{blocked:semio_framework_async::CancelTokenRetirementBlocked,receipt:OriginalTurnFailure},Original(OriginalTurnFailure)}
impl OriginalActorContextError{
 /// 🧾️ The complete failed child keeps its original physical effects even when receipt validation also refuses.
 pub fn retained_progress(&self)->RetainedCloneProgress{match self{Self::Refused(error)|Self::Cancellation(CancelTokenRetirementError::Refused(error))=>error.retained_progress(),Self::Original(failure)=>failure.retained_progress(),Self::CancellationReceipt{receipt,..}=>receipt.retained_progress(),Self::Cancellation(CancelTokenRetirementError::Blocked(_))=>Default::default()}}
}
/// 🧳️ Owns the same input until dispatch and borrows the same admitted root and payload ledger.
#[derive(Clone,Copy,PartialEq,Eq)]
enum ActorBorrow{Ordinary,CoreWire,CloseReturnBirth}
pub struct OriginalActorContext<T>{birth:semio_framework_job_native_turn::OriginalJobReturnBirth,input:ManuallyDrop<Option<T>>,identity:Option<(OperationId,Generation)>,tenure:u64,epoch:u64,work:OriginalActorTurnWork,work_units_spent:u128,initial_grant:RetainedCloneGrant,issued_grant:RetainedCloneGrant,fresh_spent:RetainedCloneProgress,epoch_fresh_start:RetainedCloneProgress,reserved_spent:RetainedCloneProgress,reserved_work:u128,clock:Option<fn()->Option<u64>>,cancel:ManuallyDrop<Option<CancelToken>>,payload:ManuallyDrop<Option<JobPayloadAuthority>>,cancel_close:ManuallyDrop<Option<CancelTokenRetirement>>,source:ManuallyDrop<Option<OriginalCallerSourceParent>>,dispatch:Option<OriginalSourceTurn>,source_admission:OriginalCallerSourceAdmission,decoder:ManuallyDrop<OriginalJobDecodeOwner>,sequence:u64,ready:bool,closing:bool,return_birth_closed:bool}
/// Keeps the return origin resident while each call still authenticates its own input epoch.
fn retained_dispatch<'a>(
 source: &OriginalCallerSourceParent,
 dispatch: &'a mut Option<OriginalSourceTurn>,
 pending: bool,
) -> Result<&'a OriginalSourceTurn, ValueError> {
 if dispatch.is_none() {
  if pending {
   return Err(refusal("pending decoder lacks its original Source dispatch"));
  }
  *dispatch = Some(source.issue_dispatch()?);
 }
 Ok(dispatch.as_ref().expect("admitted actor dispatch"))
}
#[cfg(test)]
fn fresh_progress(total:RetainedCloneProgress,reserved:RetainedCloneProgress)->Result<RetainedCloneProgress,ValueError>{let e=||refusal("reserved actor effects exceed their actual aggregate");Ok(RetainedCloneProgress{copied_items:total.copied_items.checked_sub(reserved.copied_items).ok_or_else(e)?,copied_bytes:total.copied_bytes.checked_sub(reserved.copied_bytes).ok_or_else(e)?,retained_capacity_bytes:total.retained_capacity_bytes.checked_sub(reserved.retained_capacity_bytes).ok_or_else(e)?,released_bytes:total.released_bytes.checked_sub(reserved.released_bytes).ok_or_else(e)?})}
impl<T> OriginalActorContext<T>{
 pub fn new(input:T,retained:RetainedTurnInput)->Result<Self,(ValueError,T)>{if let Err(error)=retained.validate(){return Err((error,input))}Ok(Self{birth:Default::default(),input:ManuallyDrop::new(Some(input)),identity:Some((OperationId(retained.operation),Generation(retained.generation))),tenure:retained.operation,epoch:0,work:retained.work,work_units_spent:0,initial_grant:retained.grant,issued_grant:retained.grant,fresh_spent:Default::default(),epoch_fresh_start:Default::default(),reserved_spent:Default::default(),reserved_work:0,clock:None,cancel:ManuallyDrop::new(None),payload:ManuallyDrop::new(None),cancel_close:ManuallyDrop::new(None),source:ManuallyDrop::new(None),dispatch:None,source_admission:OriginalCallerSourceAdmission::new(),decoder:ManuallyDrop::new(OriginalJobDecodeOwner::empty()),sequence:0,ready:false,closing:false,return_birth_closed:false})}
 pub fn input(&self)->Option<&T>{self.input.as_ref()}
 pub fn original_work_units_spent(&self)->u128{self.work_units_spent}
 pub fn remaining_work(&self)->Result<OriginalActorTurnWork,ValueError>{let spent=u64::try_from(self.fresh_work()?).map_err(|_|refusal("original actor actual work exceeds u64 source fuel"))?;let fuel=self.work.fuel.checked_sub(spent).ok_or_else(||refusal("original actor actual work exceeds declared total source fuel"))?;Ok(OriginalActorTurnWork{fuel,..self.work})}
 pub fn remaining_grant(&self)->Result<RetainedCloneGrant,ValueError>{let fresh=self.fresh_spent;if !fresh.fits(self.initial_grant){return Err(refusal("original physical receipt exceeds its initial source authority"))}Ok(RetainedCloneGrant{maximum_items:self.initial_grant.maximum_items-fresh.copied_items,maximum_copy_bytes:self.initial_grant.maximum_copy_bytes-fresh.copied_bytes,maximum_capacity_bytes:self.initial_grant.maximum_capacity_bytes-fresh.retained_capacity_bytes,maximum_release_bytes:self.initial_grant.maximum_release_bytes-fresh.released_bytes,maximum_depth:self.initial_grant.maximum_depth})}
 fn fresh_work(&self)->Result<u128,ValueError>{self.work_units_spent.checked_sub(self.reserved_work).ok_or_else(||refusal("reserved actor work exceeds its actual aggregate"))}
 fn record_physical(&mut self,progress:RetainedCloneProgress)->Result<(),ValueError>{self.fresh_spent=self.fresh_spent.checked_add(progress)?;self.remaining_grant()?;Ok(())}
 fn validate_policy(input:RetainedTurnInput,policy:RetainedCloneGrant)->Result<(),ValueError>{if !subset(policy,input.grant){return Err(refusal("original call policy exceeds supplied total authority"))}Ok(())}
 fn permits(grant:semio_framework_value::RetainedCloneGrant,demand:RetirementDemand)->bool{grant.maximum_items!=0&&grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes&&grant.maximum_depth>=demand.depth}
 fn validate_currency(&self,retained:RetainedTurnInput)->Result<(),ValueError>{retained.validate()?;if (retained.epoch==self.epoch&&retained.grant!=self.issued_grant)||(retained.epoch!=self.epoch&&!subset(retained.grant,self.remaining_grant()?)){return Err(refusal("original actor context renewed its physical source authority"))}
  if retained.work.clock_binding!=self.work.clock_binding{return Err(refusal("original actor context changed its issuer clock"))}
  if retained.work.absolute_deadline_us!=self.work.absolute_deadline_us{return Err(refusal("original actor context changed its issuer deadline"))}
  if retained.epoch==self.epoch{
   if retained.work.fuel!=self.work.fuel{return Err(refusal("original actor context changed work within an epoch"))}
  }else if retained.work.fuel>self.remaining_work()?.fuel{
   if cfg!(debug_assertions){return Err(ValueError::new(ValueRefusalKind::InvariantViolated,format!("original actor context renewed work, epochs {} to {}, fuel {} to {}, spent {}, reserved {}",self.epoch,retained.epoch,self.work.fuel,retained.work.fuel,self.work_units_spent,self.reserved_work)))}
   return Err(refusal("original actor context renewed work"))
  }
  Ok(())
 }
 fn validate(&self,retained:RetainedTurnInput)->Result<(),ValueError>{self.validate_currency(retained)?;if self.identity!=Some((OperationId(retained.operation),Generation(retained.generation))){return Err(refusal("original actor context identity differs from supplied input"))}Ok(())}
 fn begin(&mut self,retained:RetainedTurnInput)->Result<(),ValueError>{self.validate(retained)?;if retained.epoch<=self.epoch{return Err(refusal("original actor context turn epoch was already used"))}self.epoch=retained.epoch;self.work=retained.work;self.issued_grant=retained.grant;self.epoch_fresh_start=self.fresh_spent;self.work_units_spent=0;self.reserved_work=0;Ok(())}
 /// 🌱️ One caller-funded root or ledger birth yields before any semantic producer.
 pub fn admit_step(&mut self,retained:RetainedTurnInput,budget:StepBudget,clock:fn()->Option<u64>)->Result<OriginalActorAdmission,OriginalActorAdmissionFailure>{
  Self::validate_policy(retained,budget.retained)?;if budget.fuel>retained.work.fuel||budget.deadline_us>retained.work.absolute_deadline_us{return Err(refusal("admission scope exceeds its original work").into())}
  let mut result=self.admit_inner(retained,budget,clock);let p=match &result{Ok(v)=>v.progress,Err(e)=>e.retained_progress()};
  let posted=self.record_physical(p);if let Err(error)=posted{let mut failure=match result{Err(e)=>{let mut f=OriginalTurnFailure::from(e);f.receipt_refusal=Some(error);f},Ok(_)=>OriginalTurnFailure::from(error)};failure.effects=p;return Err(failure)}
  match result.as_mut(){Ok(v)=>v.progress=p,Err(e)=>{let original=std::mem::replace(e,refusal("admission error moved into its original failure"));*e=original.with_retained_progress(p)}}result.map_err(Into::into)
 }
 fn admit_inner(&mut self,retained:RetainedTurnInput,budget:StepBudget,clock:fn()->Option<u64>)->Result<OriginalActorAdmission,ValueError>{
  let policy=budget.retained;if self.closing{return Err(refusal("original actor context is closing"))}if budget.fuel==0||clock().is_none_or(|now|now>=budget.deadline_us){return Ok(OriginalActorAdmission{ready:false,progress:Default::default()})}if self.clock.is_some_and(|original|!std::ptr::fn_addr_eq(original,clock)){return Err(refusal("original actor admission substituted its issuer clock callback"))}
  let source_birth=self.source.is_none()&&(!self.source_admission.terminal_is_empty()||(self.cancel.is_some()&&self.payload.is_some()));let demand=if self.source.is_some(){RetirementDemand{depth:1,..Default::default()}}else if self.source_admission.terminal_is_empty()&&self.cancel.is_none(){CancelToken::root_admission_demands()}else if self.source_admission.terminal_is_empty()&&self.payload.is_none(){JobPayloadAuthority::admission_demand()}else{Self::source_stage_demand(&self.source_admission)?};let required=if source_birth{Self::source_stage_work(&self.source_admission)}else{1};if required>budget.fuel||!Self::permits(policy,demand){return Ok(OriginalActorAdmission{ready:false,progress:Default::default()})}
  self.begin(retained)?;self.work_units_spent=0;self.clock=Some(clock);
  if self.source.is_none(){if self.source_admission.terminal_is_empty()&&self.cancel.is_none(){let turn=CancelToken::admit_root(policy);self.work_units_spent=u128::from(turn.work);let Some((original,progress))=turn.result?else{return Ok(OriginalActorAdmission{ready:false,progress:Default::default()})};*self.cancel=Some(original);return Ok(OriginalActorAdmission{ready:false,progress})}
   if self.source_admission.terminal_is_empty()&&self.payload.is_none(){let(operation,generation)=self.identity.ok_or_else(||refusal("identity absent"))?;let mut actual=None;let turn=JobPayloadAuthority::admit(operation,generation,policy,&mut actual);self.work_units_spent=u128::from(turn.work);let Some((original,progress))=turn.result?else{return Ok(OriginalActorAdmission{ready:false,progress:Default::default()})};*self.payload=Some(original);return Ok(OriginalActorAdmission{ready:false,progress})}
   let clock=self.clock.ok_or_else(||refusal("original Source birth requires its admitted clock"))?;
   let stage=Self::source_stage(&self.source_admission);let grant=RetainedCloneGrant{maximum_items:policy.maximum_items.min(1),..policy};
   let ran=OriginalRetirementPump::new().turn(budget.fuel,budget.deadline_us,clock,grant).and_then(|mut turn|turn.with_effect(|effect|match stage{
    0=>{let(authority,cancel)=(&mut *self.payload,&mut *self.cancel);self.source_admission.prepare(authority,cancel,effect)},
    1=>self.source_admission.admit_backing(effect),
    _=>self.source_admission.publish(&mut self.source,effect)}))?;
   let Some((turn,work))=ran else{return Ok(OriginalActorAdmission{ready:false,progress:Default::default()})};self.work_units_spent=work;
   return turn.result.map(|step|OriginalActorAdmission{ready:false,progress:step.progress()})
  }self.ready=true;self.work_units_spent=1;Ok(OriginalActorAdmission{ready:true,progress:RetainedCloneProgress{copied_items:1,..Default::default()}})
 }
 /// 🔁️ One paid predecessor turn replaces only this Source's funds; its identity, clock, deadline, ledger and resident owners continue.
 pub fn succeed_step(&mut self,retained:RetainedTurnInput,budget:StepBudget,clock:fn()->Option<u64>,succession:OriginalActorSuccession)->Result<OriginalActorAdmission,OriginalActorAdmissionFailure>{
  Self::validate_policy(retained,budget.retained)?;if budget.fuel>retained.work.fuel||budget.deadline_us>retained.work.absolute_deadline_us{return Err(refusal("succession scope exceeds its original work").into())}
  self.succession_admissible(retained,clock,succession)?;
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<OriginalActorSuccession>(),..Default::default()};
  if budget.fuel==0||clock().is_none_or(|now|now>=budget.deadline_us)||budget.retained.maximum_depth==0||!progress.fits(budget.retained){return Ok(OriginalActorAdmission{ready:false,progress:Default::default()})}
  self.validate(retained)?;if retained.epoch<=self.epoch{return Err(refusal("actor succession repeats a used epoch").into())}
  if let Some(source)=self.source.as_ref(){source.succeed_return_stock(succession.grant,succession.fuel)?}
  self.begin(retained)?;self.work_units_spent=1;self.record_physical(progress)?;
  self.assume_successor_funds(succession);
  Ok(OriginalActorAdmission{ready:true,progress})
 }
 /// ⚖️ Answers whether this turn may hand its admitted Source over to the offered successor.
 pub fn succession_admissible(&self,retained:RetainedTurnInput,clock:fn()->Option<u64>,succession:OriginalActorSuccession)->Result<(),ValueError>{
  if !self.ready||self.closing||self.source.is_none(){return Err(refusal("actor succession requires its admitted context"))}
  if self.clock.is_some_and(|original|!std::ptr::fn_addr_eq(original,clock)){return Err(refusal("actor succession substituted its issuer clock callback"))}
  succession.validate_for(retained,self.tenure)?;
  if self.decoder.has_pending_receiving(){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"actor succession requires a quiescent decoder"))}
  Ok(())
 }
 /// 🔁️ Replaces only this Source's funds once the turn that paid for the succession has returned.
 pub fn adopt_succession(&mut self,succession:OriginalActorSuccession)->Result<(),ValueError>{
  if let Some(source)=self.source.as_ref(){source.succeed_return_stock(succession.grant,succession.fuel)?}
  self.assume_successor_funds(succession);Ok(())
 }
 fn assume_successor_funds(&mut self,succession:OriginalActorSuccession){
  self.tenure=succession.successor;self.initial_grant=succession.grant;self.issued_grant=succession.grant;self.fresh_spent=Default::default();self.epoch_fresh_start=Default::default();self.work=OriginalActorTurnWork{fuel:succession.fuel,..self.work};self.work_units_spent=0;self.reserved_work=0;
 }
 /// 🪪️ The kernel operation whose stock funds this Source now.
 pub fn tenure(&self)->u64{self.tenure}
 /// 🤝️ Lends the persistent original receipt and returns only the actual call delta externally.
 pub fn borrow_context<'a>(&'a mut self,retained:RetainedTurnInput,budget:StepBudget,recipient:&'a mut RetainedCloneProgress,clock:fn()->Option<u64>)->Result<StepContext<'a>,OriginalActorBorrowError>{
  self.borrow_context_with_delivery(retained,budget,recipient,clock,ActorBorrow::Ordinary).map(|(cx,_)|cx)
 }
 fn borrow_context_with_delivery<'a>(&'a mut self,retained:RetainedTurnInput,budget:StepBudget,recipient:&'a mut RetainedCloneProgress,clock:fn()->Option<u64>,mode:ActorBorrow)->Result<(StepContext<'a>,bool),OriginalActorBorrowError>{self.borrow_context_with_delivery_and_failure(retained,budget,recipient,clock,mode,&mut |_|{})}
 fn borrow_context_with_delivery_and_failure<'a>(&'a mut self,retained:RetainedTurnInput,budget:StepBudget,recipient:&'a mut RetainedCloneProgress,clock:fn()->Option<u64>,mode:ActorBorrow,on_failure:&mut impl FnMut(&mut StepContext<'_>))->Result<(StepContext<'a>,bool),OriginalActorBorrowError>{self.validate(retained)?;if !self.ready||self.closing||retained.epoch!=self.epoch||!subset(budget.retained,retained.grant)||u128::from(budget.fuel)>u128::from(retained.work.fuel).checked_sub(self.fresh_work()?).ok_or_else(||refusal("original borrowed work exceeds its original total"))?||budget.deadline_us>retained.work.absolute_deadline_us||self.clock.is_some_and(|original|!std::ptr::fn_addr_eq(original,clock)){return Err(refusal("original actor context loan differs from admitted turn").into())}let source=self.source.as_ref().ok_or_else(||refusal("original actor parent source has not been admitted"))?;let total=self.remaining_work()?;let epoch_spent=RetainedCloneProgress{copied_items:self.fresh_spent.copied_items-self.epoch_fresh_start.copied_items,copied_bytes:self.fresh_spent.copied_bytes-self.epoch_fresh_start.copied_bytes,retained_capacity_bytes:self.fresh_spent.retained_capacity_bytes-self.epoch_fresh_start.retained_capacity_bytes,released_bytes:self.fresh_spent.released_bytes-self.epoch_fresh_start.released_bytes};let remaining=retained.return_original(epoch_spent,u64::try_from(self.fresh_work()?).map_err(|_|refusal("original epoch work exceeds u64"))?)?.remaining;let dispatch=retained_dispatch(source,&mut self.dispatch,self.decoder.has_pending_receiving())?;let mut cx=source.borrow_context_for_turn(dispatch,StepBudget::new(total.fuel,total.absolute_deadline_us,self.initial_grant),clock,&mut self.sequence,&mut self.fresh_spent)?.with_original_decoder(&mut self.decoder);cx.bind_original_source_epoch(retained.epoch)?;cx.bind_original_clock_binding(retained.work.clock_binding)?;cx.bind_original_retained_total(remaining)?;let budget=StepBudget::new(budget.fuel,budget.deadline_us,meet(budget.retained,cx.retained_grant()));cx.narrow_original_work_budget(budget)?;cx.bind_original_physical_recipient(recipient)?;cx.bind_original_work_recipient(&mut self.work_units_spent)?;cx.bind_original_reserved_recipient(&mut self.reserved_spent,&mut self.reserved_work)?;if mode==ActorBorrow::CoreWire{if let Err(error)=cx.with_retained_loan(budget.retained,|cx|->Result<(),OriginalTurnFailure>{if cx.admit_original_core_wire_delivery()?{cx.admit_original_escrow_publisher()?;}Ok(())}){return Err(OriginalActorBorrowError::from_original_context(error,&cx))}}if mode==ActorBorrow::CloseReturnBirth{let retired=&mut self.return_birth_closed;let birth=&mut self.birth;if let Err(error)=cx.with_original_retirement(|cx|{if !*retired&&birth.close_step(cx)?{let progress=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default()};if !cx.retirement_should_yield()&&cx.fuel_remaining()!=0&&progress.fits(cx.retained_grant()){cx.consume_retained(progress)?;cx.consume_fuel(1);*retired=true;}}Ok::<(),OriginalTurnFailure>(())}){return Err(OriginalActorBorrowError::from_original_context(error,&cx))}}else if !self.return_birth_closed&&cx.return_birth_requested(){let birth=&mut self.birth;if let Err(error)=cx.with_retained_loan(budget.retained,|cx|birth.service(cx)){on_failure(&mut cx);return Err(OriginalActorBorrowError::from_original_context(error,&cx))}}Ok((cx,self.return_birth_closed))}
 /// ▶️ A dispatched turn borrows already admitted authorities under its next original epoch.
 pub fn begin_dispatch(&mut self,retained:RetainedTurnInput)->Result<(),ValueError>{if !self.ready||self.closing{return Err(refusal("original actor context has not reached paid readiness"))}self.begin(retained)}
 /// 📬️ Moves the original input once into its semantic consumer after both births yielded.
 pub fn take_input(&mut self)->Result<Option<T>,ValueError>{if !self.ready||self.closing||self.source.is_none(){return Err(refusal("original actor input cannot dispatch before paid authorities"))}Ok(self.input.take())}
 pub fn terminal_is_empty(&self)->bool{self.input.is_none()&&self.identity.is_none()&&self.cancel.is_none()&&self.payload.is_none()&&self.cancel_close.is_none()&&self.source.is_none()&&self.dispatch.is_none()&&self.source_admission.terminal_is_empty()&&self.decoder.terminal_is_empty()&&self.birth.terminal_is_empty()}
 pub fn original_loans_are_returned(&self)->bool{self.source.as_ref().is_none_or(OriginalCallerSourceParent::original_loans_are_returned)}
 pub fn native_sources_pending(&self)->bool{self.source.as_ref().is_some_and(OriginalCallerSourceParent::native_sources_pending)}
 /// 📌️ True while only an external return can unpin this Source, so a closing owner waits for the return wake instead of polling.
 pub fn original_return_pinned(&self)->bool{self.source.as_ref().is_some_and(|source|source.retirement_is_pinned()&&!source.native_sources_pending())}
 pub fn native_close_requires_execution(&self)->Option<bool>{self.source.as_ref().map_or(Some(false),OriginalCallerSourceParent::native_close_requires_execution)}
 /// 📏️ Quotes one original physical frontier or one separate enclosing metadata removal.
 pub fn retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.input.is_some(){return Err(refusal("original actor input still requires its semantic owner"))}if !self.decoder.terminal_is_empty(){return self.decoder.retirement_demands(body)}if !self.birth.terminal_is_empty(){return Ok(RetirementDemand{depth:1,..Default::default()})}if let Some(source)=self.source.as_ref(){if !source.terminal_is_empty(){return source.retirement_demands()}return Ok(RetirementDemand{depth:1,..Default::default()})}if let Some(payload)=self.payload.as_ref(){if !payload.terminal_is_empty(){return Ok(payload.retirement_demands())}return Ok(RetirementDemand{depth:1,..Default::default()})}if self.cancel.is_some(){return Ok(RetirementDemand{depth:1,..Default::default()})}if let Some(cancel)=self.cancel_close.as_ref(){if !cancel.terminal_is_empty(){return cancel.retirement_demands()}return Ok(RetirementDemand{depth:1,..Default::default()})}Ok(RetirementDemand{depth:usize::from(self.identity.is_some()),..Default::default()})}
 pub fn retirement_work_demand(&self,body:usize)->Result<u64,ValueError>{self.retirement_demands(body)?;if self.terminal_is_empty(){return Ok(0)}if !self.decoder.terminal_is_empty(){return Err(refusal("decoder retirement work requires its live original context"))}if !self.birth.terminal_is_empty(){return Err(refusal("birth retirement work requires its live original context"))}if let Some(source)=self.source.as_ref(){return if source.terminal_is_empty(){Ok(1)}else{source.retirement_work_demand()}}if let Some(payload)=self.payload.as_ref(){return if payload.terminal_is_empty(){Ok(1)}else{payload.retirement_work_demand()}}if self.cancel.is_some(){return Ok(1)}if let Some(cancel)=self.cancel_close.as_ref(){return if cancel.terminal_is_empty(){Ok(1)}else{Ok(cancel.retirement_work_demand())}}Ok(1)}
 /// ♻️ Each original authority closes before its separate inline removal turn.
 pub fn close_step(&mut self,retained:RetainedTurnInput,budget:StepBudget)->Result<RetainedCloneStep,OriginalActorContextError>{Self::validate_policy(retained,budget.retained).map_err(OriginalActorContextError::Refused)?;if budget.fuel>retained.work.fuel||budget.deadline_us>retained.work.absolute_deadline_us{return Err(OriginalActorContextError::Refused(refusal("actor retirement scope exceeds its original work")))}if !self.decoder.terminal_is_empty(){return self.close_owned(retained,budget,false)}if !self.birth.terminal_is_empty(){return self.close_owned(retained,budget,true)}let result=self.close_inner(retained,budget);let progress=match &result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};let debit=self.record_physical(progress);match(result,debit){(result,Ok(()))=>result,(Ok(_),Err(error))=>Err(OriginalActorContextError::Refused(error.with_retained_progress(progress))),(Err(OriginalActorContextError::Refused(primary)|OriginalActorContextError::Cancellation(CancelTokenRetirementError::Refused(primary))),Err(receipt))=>{let mut failure=OriginalTurnFailure::from(primary);failure.receipt_refusal=Some(receipt);Err(OriginalActorContextError::Original(failure))},(Err(OriginalActorContextError::Original(mut failure)),Err(receipt))=>{failure.context_refusal=Some(receipt);Err(OriginalActorContextError::Original(failure))},(Err(OriginalActorContextError::Cancellation(CancelTokenRetirementError::Blocked(blocked))),Err(receipt))=>{let mut receipt=OriginalTurnFailure::from(receipt);receipt.effects=progress;Err(OriginalActorContextError::CancellationReceipt{blocked,receipt})},(Err(OriginalActorContextError::CancellationReceipt{blocked,mut receipt}),Err(posting))=>{receipt.context_refusal=Some(posting);Err(OriginalActorContextError::CancellationReceipt{blocked,receipt})}}}
 /// ♻️ Closes the decoder or the birth driver under the same Source context bindings, never re-servicing the birth.
 fn close_owned(&mut self,input:RetainedTurnInput,budget:StepBudget,birth:bool)->Result<RetainedCloneStep,OriginalActorContextError>{
  let policy=budget.retained;
  self.validate(input).map_err(OriginalActorContextError::Refused)?;let demand=self.retirement_demands(policy.maximum_copy_bytes).map_err(OriginalActorContextError::Refused)?;if budget.fuel==0||!Self::permits(policy,demand){return Ok(RetainedCloneStep::Progress(Default::default()))}
  let mut physical=RetainedCloneProgress::default();
  let result=(||->Result<(),OriginalTurnFailure>{self.validate(input)?;if self.input.is_some(){return Err(refusal("original actor input still requires its semantic owner").into())}self.begin(input)?;let remaining=self.remaining_grant()?;let work=self.remaining_work()?;let clock=self.clock.ok_or_else(||refusal("original decoder close requires its admitted clock"))?;let source=self.source.as_ref().ok_or_else(||refusal("original decoder close requires its admitted Source"))?;let budget=StepBudget::new(budget.fuel,budget.deadline_us,policy);let dispatch=retained_dispatch(source,&mut self.dispatch,self.decoder.has_pending_receiving())?;let mut cx=source.borrow_context_for_turn(dispatch,StepBudget::new(work.fuel,work.absolute_deadline_us,self.initial_grant),clock,&mut self.sequence,&mut self.fresh_spent)?;cx.bind_original_source_epoch(input.epoch)?;cx.bind_original_clock_binding(input.work.clock_binding)?;cx.bind_original_retained_total(remaining)?;let budget=StepBudget::new(budget.fuel,budget.deadline_us,meet(budget.retained,cx.retained_grant()));cx.narrow_original_work_budget(budget)?;cx.bind_original_physical_recipient(&mut physical)?;cx.bind_original_work_recipient(&mut self.work_units_spent)?;cx.bind_original_reserved_recipient(&mut self.reserved_spent,&mut self.reserved_work)?;cx.with_original_retirement(|cx|if birth{self.birth.close_step(cx).map(|_|())}else{self.decoder.close_on_source(cx).map(|_|())})})();
  if self.work_units_spent!=0{self.closing=true}result.map(|()|RetainedCloneStep::Progress(physical)).map_err(OriginalActorContextError::Original)
 }
 fn close_inner(&mut self,retained:RetainedTurnInput,budget:StepBudget)->Result<RetainedCloneStep,OriginalActorContextError>{let policy=budget.retained;
  if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}
  self.validate(retained).map_err(OriginalActorContextError::Refused)?;
  let demand=self.retirement_demands(policy.maximum_copy_bytes).map_err(OriginalActorContextError::Refused)?;
  let grant=RetainedCloneGrant{maximum_items:policy.maximum_items.min(1),..policy};let required=self.retirement_work_demand(policy.maximum_copy_bytes).map_err(OriginalActorContextError::Refused)?;
  if budget.fuel==0||required>budget.fuel||!Self::permits(grant,demand){return Ok(RetainedCloneStep::Progress(Default::default()))}
  self.begin(retained).map_err(OriginalActorContextError::Refused)?;
  if let Some(source)=self.source.as_mut(){
   if !source.terminal_is_empty(){let clock=self.clock.ok_or_else(||OriginalActorContextError::Refused(refusal("original Source close requires its admitted clock")))?;let Some((poll,work))=OriginalRetirementPump::new().turn(budget.fuel,budget.deadline_us,clock,grant).and_then(|mut turn|turn.with_effect(|effect|source.close_step(effect))).map_err(OriginalActorContextError::Refused)? else{return Ok(RetainedCloneStep::Progress(Default::default()))};self.record_close_work(work);return match poll{semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(|failure|OriginalActorContextError::Original(failure.into())),semio_framework_value::RetainedWorkPoll::Pending{..}=>Ok(RetainedCloneStep::Progress(Default::default()))}}
   self.record_close_work(1);self.dispatch=None;drop(self.source.take());return Ok(metadata(false))
  }
  if let Some(payload)=self.payload.as_mut(){
   if !payload.terminal_is_empty(){let clock=self.clock.ok_or_else(||OriginalActorContextError::Refused(refusal("original payload close requires its admitted clock")))?;let Some((turn,work))=OriginalRetirementPump::new().turn(budget.fuel,budget.deadline_us,clock,grant).and_then(|mut turn|turn.with_effect(|effect|payload.close_step(effect))).map_err(OriginalActorContextError::Refused)? else{return Ok(RetainedCloneStep::Progress(Default::default()))};self.record_close_work(work);return turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(OriginalActorContextError::Refused)}
   self.record_close_work(1);drop(self.payload.take());return Ok(metadata(false))
  }
  if let Some(cancel)=self.cancel.take(){self.record_close_work(1);*self.cancel_close=Some(CancelTokenRetirement::from_token(cancel));return Ok(metadata(false))}
  if let Some(cancel)=self.cancel_close.as_mut(){
   if !cancel.terminal_is_empty(){let clock=self.clock.ok_or_else(||OriginalActorContextError::Refused(refusal("original cancellation close requires its admitted clock")))?;let Some((turn,work))=OriginalRetirementPump::new().turn(budget.fuel,budget.deadline_us,clock,grant).and_then(|mut turn|turn.with_effect(|effect|cancel.close_step(effect))).map_err(OriginalActorContextError::Refused)? else{return Ok(RetainedCloneStep::Progress(Default::default()))};self.record_close_work(work);return turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(OriginalActorContextError::Cancellation)}
   self.record_close_work(1);drop(self.cancel_close.take());return Ok(metadata(false))
  }
  self.record_close_work(1);self.identity=None;Ok(metadata(true))
 }
 fn source_stage(admission:&OriginalCallerSourceAdmission)->u8{if admission.has_backing(){2}else if admission.has_roots(){1}else{0}}
 fn source_stage_demand(admission:&OriginalCallerSourceAdmission)->Result<RetirementDemand,ValueError>{match Self::source_stage(admission){0=>Ok(OriginalCallerSourceAdmission::prepare_demand()),1=>OriginalCallerSourceAdmission::backing_demand(),_=>Ok(OriginalCallerSourceAdmission::publish_demand())}}
 fn source_stage_work(admission:&OriginalCallerSourceAdmission)->u64{match Self::source_stage(admission){1=>OriginalCallerSourceAdmission::backing_work_demand(),_=>1}}
 fn record_close_work(&mut self,work:u128){self.work_units_spent=work;if work!=0{self.closing=true}}

}
fn meet(a:RetainedCloneGrant,b:RetainedCloneGrant)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:a.maximum_items.min(b.maximum_items),maximum_copy_bytes:a.maximum_copy_bytes.min(b.maximum_copy_bytes),maximum_capacity_bytes:a.maximum_capacity_bytes.min(b.maximum_capacity_bytes),maximum_release_bytes:a.maximum_release_bytes.min(b.maximum_release_bytes),maximum_depth:a.maximum_depth.min(b.maximum_depth)}}
fn subset(a:RetainedCloneGrant,b:RetainedCloneGrant)->bool{a.maximum_items<=b.maximum_items&&a.maximum_copy_bytes<=b.maximum_copy_bytes&&a.maximum_capacity_bytes<=b.maximum_capacity_bytes&&a.maximum_release_bytes<=b.maximum_release_bytes&&a.maximum_depth<=b.maximum_depth}
fn metadata(complete:bool)->RetainedCloneStep{let progress=RetainedCloneProgress{copied_items:1,..Default::default()};if complete{RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)}}
fn refusal(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
impl<T> Drop for OriginalActorContext<T>{fn drop(&mut self){assert!(std::thread::panicking()||(self.terminal_is_empty()),"original actor context reached Drop before paid authority retirement");}}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path="🧪️tests/🔁️succession/🦀️.rs"]
mod succession_tests;

/// 📞️ Physical effects remain attached to the original input on semantic success or failure.
pub struct OriginalActorCall<T,E>{pub input:RetainedTurnInput,pub receipt_spent:RetainedCloneProgress,pub work_units_spent:u64,pub result:Result<T,E>}
impl<T,E> OriginalActorCall<T,E>{pub fn receipt(&self)->Result<semio_framework_actor_retained_turn::RetainedTurnReceipt,ValueError>{self.input.return_original(self.receipt_spent,self.work_units_spent)}}
#[derive(Debug)]
pub enum OriginalActorCallError<E>{Authority(ValueError),Original(OriginalTurnFailure),Semantic(E)}
#[derive(Debug)]
pub enum OriginalActorBorrowError{Authority(ValueError),Original{failure:OriginalTurnFailure,remaining:StepBudget,work:u128}}
impl OriginalActorBorrowError{fn from_original_context(failure:OriginalTurnFailure,cx:&StepContext<'_>)->Self{Self::Original{failure,remaining:StepBudget::new(cx.fuel_remaining(),cx.deadline_us(),cx.retained_grant()),work:cx.original_work_units_spent()}}}
impl From<ValueError> for OriginalActorBorrowError{fn from(error:ValueError)->Self{Self::Authority(error)}}
impl From<OriginalActorBorrowError> for OriginalTurnFailure{fn from(error:OriginalActorBorrowError)->Self{match error{OriginalActorBorrowError::Authority(error)=>error.into(),OriginalActorBorrowError::Original{failure,..}=>failure}}}
impl<E> From<OriginalActorBorrowError> for OriginalActorCallError<E>{fn from(error:OriginalActorBorrowError)->Self{match error{OriginalActorBorrowError::Authority(error)=>Self::Authority(error),OriginalActorBorrowError::Original{failure,..}=>Self::Original(failure)}}}
/// 🏛️ Holds one persistent guest context until its original authorities and binding have paid closure.
pub struct OriginalActorContextSlot{context:ManuallyDrop<Option<OriginalActorContext<()>>>,binding:Option<(u64,u64,u64)>}
impl OriginalActorContextSlot{
 /// 📏️ The inline copy the first admission of an actor context must be funded with: the physical size of its resident context.
 pub const fn admission_copy_bytes()->usize{std::mem::size_of::<Option<OriginalActorContext<()>>>()}
 pub const fn empty()->Self{Self{context:ManuallyDrop::new(None),binding:None}}
 /// 🟢️ Reads actual admitted readiness without admitting another epoch or manufacturing work.
 pub fn is_ready(&self)->bool{self.context.as_ref().is_some_and(|context|context.ready&&!context.closing)}

 pub fn observe_bootstrap_return_before_begin(&mut self,input:RetainedTurnInput)->Result<(),ValueError>{self.validate_next_input(input)?;let Some(c)=self.context.as_mut()else{return Ok(())};c.validate(input)?;let actual=RetainedCloneProgress{copied_items:1,copied_bytes:2,..Default::default()};let next=c.fresh_spent.checked_add(actual)?;if !next.fits(c.initial_grant){return Err(refusal("bootstrap return exceeds its original treasury"))}let remaining=RetainedCloneGrant{maximum_items:c.initial_grant.maximum_items-next.copied_items,maximum_copy_bytes:c.initial_grant.maximum_copy_bytes-next.copied_bytes,maximum_capacity_bytes:c.initial_grant.maximum_capacity_bytes-next.retained_capacity_bytes,maximum_release_bytes:c.initial_grant.maximum_release_bytes-next.released_bytes,maximum_depth:c.initial_grant.maximum_depth};if !subset(input.grant,remaining){return Err(refusal("next bootstrap total did not withhold its actual prior return"))}let work=c.work_units_spent.checked_add(1).ok_or_else(||refusal("bootstrap return work overflow"))?;let reserved=c.reserved_work.checked_add(1).ok_or_else(||refusal("bootstrap reserved work overflow"))?;c.fresh_spent=next;c.work_units_spent=work;c.reserved_work=reserved;Ok(())}
 pub fn bootstrap_phase(&self)->u8{match self.context.as_ref(){None=>0,Some(c)if c.source.is_some()=>4,Some(c)if c.payload.is_some()=>3,Some(c)if c.cancel.is_some()=>2,Some(_)=>1}}
 pub fn record_bootstrap_effects(&mut self,input:RetainedTurnInput,progress:RetainedCloneProgress,work:u64)->(Result<(),ValueError>,Result<(),ValueError>){if self.context.is_none(){return (Ok(()),Ok(()))}let prepare=(||{if self.binding!=Some((input.operation,input.generation,input.epoch)){self.validate_next_input(input)?;self.context.as_mut().unwrap().begin(input)?;self.binding=Some((input.operation,input.generation,input.epoch));}Ok(())})();if let Err(error)=prepare{return (Err(error),Ok(()))}let physical=self.record_pending_physical(input,progress);let work=self.record_pending_work(input,work);(physical,work)}

 pub fn dispatch_pending_step<T,E>(&mut self,input:RetainedTurnInput,budget:StepBudget,recipient:&mut RetainedCloneProgress,clock:fn()->Option<u64>,produce:impl FnOnce(&mut StepContext<'_>)->Result<T,E>)->OriginalActorCall<T,OriginalActorCallError<E>>{let mut work_units_spent=0;let result=(||{let mut cx=self.borrow_pending_context(input,budget,recipient,clock).map_err(OriginalActorCallError::from)?;let result=produce(&mut cx);work_units_spent=u64::try_from(cx.original_work_units_spent()).map_err(|_|OriginalActorCallError::Authority(refusal("pending bootstrap work exceeds its physical receipt")))?;drop(cx);result.map_err(OriginalActorCallError::Semantic)})();if result.is_err(){if let Some(original)=self.context.as_ref().filter(|original|original.epoch==input.epoch){work_units_spent=u64::try_from(original.work_units_spent).unwrap_or(u64::MAX)}}OriginalActorCall{input,receipt_spent:*recipient,work_units_spent,result}}

 /// 🕰️ Borrows only the original clock function retained by this actual context admission.
 /// 🛡️ Consumes only the genuine Source-issued return guard for its exact header address.
 pub fn check_header_guard(&self,permit:&mut Option<semio_framework_job::OriginalReturnGuardPermit>,pointer:usize)->Result<bool,ValueError>{match self.context.as_ref().and_then(|c|c.source.as_ref()){Some(source)=>semio_framework_job::check_original_header_guard(source,permit,pointer),None=>Err(refusal("header guard requires its original actor Source"))}}
 /// 📤️ Commits only the exact exposure permit and cell issued by this actor's actual Source.
 pub fn expose_original_header(&self,permit:&semio_framework_job::OriginalHeaderExposurePermit,cell:&mut semio_framework_job::OriginalEscrowHeaderLoanCell)->Result<u64,ValueError>{semio_framework_job::expose_original_header(self.context.as_ref().and_then(|c|c.source.as_ref()).ok_or_else(||refusal("header exposure requires its original actor Source"))?,permit,cell)}
 pub fn original_clock_source(&self)->Option<fn()->Option<u64>>{self.context.as_ref().and_then(|context|context.clock)}
 pub fn validate_next_input(&self,input:RetainedTurnInput)->Result<(),ValueError>{input.validate()?;if let Some((operation,generation,epoch))=self.binding{if input.operation!=operation||input.generation!=generation||input.epoch<=epoch{return Err(refusal("original guest binding differs from original identity or repeats an issued epoch"))}}Ok(())}
 pub fn admit_step(&mut self,input:RetainedTurnInput,budget:StepBudget,clock:fn()->Option<u64>)->OriginalActorCall<OriginalActorAdmission,OriginalActorAdmissionFailure>{let mut work_units_spent=0;let result=(||->Result<OriginalActorAdmission,OriginalActorAdmissionFailure>{self.validate_next_input(input)?;OriginalActorContext::<()>::validate_policy(input,budget.retained)?;if budget.fuel>input.work.fuel||budget.deadline_us>input.work.absolute_deadline_us{return Err(refusal("actor slot admission changed its original work scope").into())}let copy=Self::admission_copy_bytes();if budget.fuel==0||clock().is_none_or(|now|now>=budget.deadline_us)||budget.retained.maximum_items==0||budget.retained.maximum_depth==0{return Ok(OriginalActorAdmission{ready:false,progress:Default::default()})}if self.context.is_none(){if budget.retained.maximum_copy_bytes<copy{return Ok(OriginalActorAdmission{ready:false,progress:Default::default()})}let mut original=OriginalActorContext::new((),input).map_err(|(error,())|error)?;original.begin(input)?;original.clock=Some(clock);work_units_spent=1;original.work_units_spent=1;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};original.record_physical(progress)?;*self.context=Some(original);self.binding=Some((input.operation,input.generation,input.epoch));return Ok(OriginalActorAdmission{ready:false,progress})}let result=self.context.as_mut().unwrap().admit_step(input,budget,clock);if self.context.as_ref().unwrap().epoch==input.epoch{self.binding=Some((input.operation,input.generation,input.epoch));work_units_spent=u64::try_from(self.context.as_ref().unwrap().work_units_spent).map_err(|_|refusal("admission actual work exceeds its fixed receipt"))?;}result})();let receipt_spent=match &result{Ok(admission)=>admission.progress,Err(error)=>error.retained_progress()};OriginalActorCall{input,receipt_spent,work_units_spent,result}}
 /// 🔁️ Admits one verified successor under the exact next epoch; the predecessor's reply is the last receipt of its funds.
 pub fn succeed_step(&mut self,input:RetainedTurnInput,budget:StepBudget,clock:fn()->Option<u64>,succession:OriginalActorSuccession)->OriginalActorCall<OriginalActorAdmission,OriginalActorAdmissionFailure>{
  let result=self.validate_next_input(input).map_err(Into::into).and_then(|()|self.context.as_mut().ok_or_else(||refusal("actor succession has no admitted context"))?.succeed_step(input,budget,clock,succession));
  let admitted=result.as_ref().is_ok_and(|admission|admission.ready);if admitted{self.binding=Some((input.operation,input.generation,input.epoch));}
  OriginalActorCall{input,receipt_spent:match &result{Ok(admission)=>admission.progress,Err(error)=>error.retained_progress()},work_units_spent:u64::from(admitted),result}
 }
 /// ⚖️ The admitted context's own answer to an offered successor.
 pub fn succession_admissible(&self,input:RetainedTurnInput,clock:fn()->Option<u64>,succession:OriginalActorSuccession)->Result<(),ValueError>{self.context.as_ref().ok_or_else(||refusal("actor succession has no admitted context"))?.succession_admissible(input,clock,succession)}
 /// 🔁️ Applies a successor whose predecessor turn has returned.
 pub fn adopt_succession(&mut self,succession:OriginalActorSuccession)->Result<(),ValueError>{self.context.as_mut().ok_or_else(||refusal("actor succession has no admitted context"))?.adopt_succession(succession)}
 /// 🪪️ The kernel operation whose stock funds the admitted Source now.
 pub fn tenure(&self)->Option<u64>{self.context.as_ref().map(OriginalActorContext::tenure)}
 pub fn bootstrap_birth_reserve()->(RetirementDemand,u64){let mut demand=CancelToken::root_admission_demands();let payload=JobPayloadAuthority::admission_demand();let source=OriginalCallerSourceAdmission::prepare_demand();let backing=OriginalCallerSourceAdmission::backing_demand().unwrap_or_default();let publish=OriginalCallerSourceAdmission::publish_demand();let source=RetirementDemand{copy_bytes:source.copy_bytes.max(backing.copy_bytes).max(publish.copy_bytes),capacity_bytes:source.capacity_bytes.max(backing.capacity_bytes).max(publish.capacity_bytes),depth:source.depth.max(backing.depth).max(publish.depth),..source};demand.capacity_bytes=demand.capacity_bytes.max(payload.capacity_bytes).max(source.capacity_bytes);demand.copy_bytes=demand.copy_bytes.max(payload.copy_bytes).max(source.copy_bytes+std::mem::size_of::<Option<usize>>()).max(std::mem::size_of::<Option<OriginalActorContext<()>>>());demand.depth=demand.depth.max(payload.depth).max(source.depth);(demand,2+OriginalCallerSourceAdmission::backing_work_demand()+1)}
 pub fn dispatch_step<T,E>(&mut self,input:RetainedTurnInput,budget:StepBudget,recipient:&mut RetainedCloneProgress,clock:fn()->Option<u64>,produce:impl FnOnce(&mut StepContext<'_>)->Result<T,E>)->OriginalActorCall<T,OriginalActorCallError<E>>{self.dispatch_step_with_failure(input,budget,recipient,clock,|_|{},produce)}
 /// 🧯️ Captures a return-birth refusal while its original receiving context is still borrowed.
 pub fn dispatch_step_with_failure<T,E>(&mut self,input:RetainedTurnInput,budget:StepBudget,recipient:&mut RetainedCloneProgress,clock:fn()->Option<u64>,mut on_failure:impl FnMut(&mut StepContext<'_>),produce:impl FnOnce(&mut StepContext<'_>)->Result<T,E>)->OriginalActorCall<T,OriginalActorCallError<E>>{let mut work_units_spent=0;let result=(||{self.validate_next_input(input).map_err(OriginalActorCallError::Authority)?;let original=self.context.as_mut().ok_or_else(||OriginalActorCallError::Authority(refusal("original guest context has not been admitted")))?;if !subset(budget.retained,input.grant)||budget.fuel>input.work.fuel||budget.deadline_us>input.work.absolute_deadline_us{return Err(OriginalActorCallError::Authority(refusal("original guest body budget differs from supplied input")))}original.begin_dispatch(input).map_err(OriginalActorCallError::Authority)?;self.binding=Some((input.operation,input.generation,input.epoch));let mut cx=original.borrow_context_with_delivery_and_failure(input,budget,recipient,clock,ActorBorrow::Ordinary,&mut on_failure).map_err(OriginalActorCallError::from)?.0;let outcome=produce(&mut cx);work_units_spent=u64::try_from(cx.original_work_units_spent()).unwrap_or(u64::MAX);drop(cx);outcome.map_err(OriginalActorCallError::Semantic)})();if result.is_err(){if let Some(original)=self.context.as_ref().filter(|original|original.epoch==input.epoch){work_units_spent=u64::try_from(original.work_units_spent).unwrap_or(u64::MAX)}}OriginalActorCall{input,receipt_spent:*recipient,work_units_spent,result}}
 /// 🧾️ Prepares Core-wire publication within the actual issued input and its first paid callback.
 pub fn dispatch_core_wire_step<T,E>(&mut self,input:RetainedTurnInput,budget:StepBudget,recipient:&mut RetainedCloneProgress,clock:fn()->Option<u64>,pending:bool,produce:impl FnOnce(&mut StepContext<'_>)->Result<T,E>)->OriginalActorCall<T,OriginalActorCallError<E>>{
  let mut work_units_spent=0;
  let result=(||{
   if !pending{self.begin_pending_context(input).map_err(OriginalActorCallError::Authority)?;}
   if self.binding!=Some((input.operation,input.generation,input.epoch)){return Err(OriginalActorCallError::Authority(refusal("original Core-wire context differs from its issued scope")))}
   let original=self.context.as_mut().ok_or_else(||OriginalActorCallError::Authority(refusal("original Core-wire context has no admitted Source")))?;
   let (mut cx,_)=original.borrow_context_with_delivery(input,budget,recipient,clock,ActorBorrow::CoreWire).map_err(OriginalActorCallError::from)?;
   let result=produce(&mut cx);
   work_units_spent=u64::try_from(cx.original_work_units_spent()).map_err(|_|OriginalActorCallError::Authority(refusal("original Core-wire work exceeds its physical receipt")))?;
   drop(cx);
   result.map_err(OriginalActorCallError::Semantic)
  })();
  if result.is_err(){if let Some(original)=self.context.as_ref().filter(|original|original.epoch==input.epoch){work_units_spent=u64::try_from(original.work_units_spent).unwrap_or(u64::MAX)}}
  OriginalActorCall{input,receipt_spent:*recipient,work_units_spent,result}
 }
 /// 📥️ Closes the original receiving authorities before the final native retirement witness.
 pub fn borrow_pending_closing_return_birth<'a>(&'a mut self,input:RetainedTurnInput,budget:StepBudget,recipient:&'a mut RetainedCloneProgress,clock:fn()->Option<u64>)->Result<(StepContext<'a>,bool),OriginalActorBorrowError>{
  if self.binding!=Some((input.operation,input.generation,input.epoch)){return Err(refusal("original return birth closure differs from its issued scope").into())}
  self.context.as_mut().ok_or_else(||refusal("original return birth closure has no admitted Source"))?.borrow_context_with_delivery(input,budget,recipient,clock,ActorBorrow::CloseReturnBirth)
 }
 /// ⏳️ Begins one retained callback scope before any asynchronous guest loan leaves it.
 pub fn begin_pending_context(&mut self,input:RetainedTurnInput)->Result<(),ValueError>{self.validate_next_input(input)?;let original=self.context.as_mut().ok_or_else(||refusal("original guest context has not been admitted"))?;original.begin_dispatch(input)?;self.binding=Some((input.operation,input.generation,input.epoch));Ok(())}
 /// 🚧️ Receipt callbacks borrow the same paid source and issued epoch without admitting a replacement turn.
 pub fn borrow_pending_context<'a>(&'a mut self,input:RetainedTurnInput,budget:StepBudget,recipient:&'a mut RetainedCloneProgress,clock:fn()->Option<u64>)->Result<StepContext<'a>,OriginalActorBorrowError>{if self.binding!=Some((input.operation,input.generation,input.epoch)){return Err(refusal("original pending context differs from its retained issued scope").into())}self.context.as_mut().ok_or_else(||refusal("original pending context has no admitted source"))?.borrow_context(input,budget,recipient,clock)}
 /// 📥️ Accepts one verified epoch for the same pending retirement owner.
 pub fn begin_retirement_input(&mut self,input:RetainedTurnInput)->Result<(),ValueError>{if self.context.is_none(){return Err(refusal("original retirement binding has no admitted context"))}self.validate_next_input(input)?;self.context.as_mut().unwrap().begin(input)?;self.binding=Some((input.operation,input.generation,input.epoch));Ok(())}
 pub fn validate_call_policy(&self,input:RetainedTurnInput,policy:RetainedCloneGrant)->Result<(),ValueError>{OriginalActorContext::<()>::validate_policy(input,policy)}
 pub fn record_pending_physical(&mut self,input:RetainedTurnInput,progress:RetainedCloneProgress)->Result<(),ValueError>{if self.binding!=Some((input.operation,input.generation,input.epoch)){return Err(refusal("original pending physical return differs from its held epoch"))}self.context.as_mut().ok_or_else(||refusal("original pending physical return has no source"))?.record_physical(progress)}
 pub fn record_pending_work(&mut self,input:RetainedTurnInput,work:u64)->Result<(),ValueError>{if self.binding!=Some((input.operation,input.generation,input.epoch)){return Err(refusal("original pending work return differs from its exact held epoch"))}let context=self.context.as_mut().ok_or_else(||refusal("original pending work has no paid source"))?;if context.work!=input.work{return Err(refusal("original pending work return substituted its original work input"))}context.work_units_spent=context.work_units_spent.checked_add(u128::from(work)).ok_or_else(||refusal("original pending work counter overflow"))?;Ok(())}
 /// 🔎️ Observes the admitted original cancellation without copying its root.
 pub fn cancellation_is_cancelled(&self)->Option<bool>{self.context.as_ref().and_then(|context|context.source.as_ref()).and_then(|source|source.cancellation().ok()).map(|cancel|cancel.is_cancelled_now())}
 /// 🧮️ Quotes the actual original context frontier independently of semantic body-copy policy.
 pub fn retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{match self.context.as_ref(){Some(original)if original.input().is_none()&&!original.terminal_is_empty()=>original.retirement_demands(body),_=>Ok(RetirementDemand{depth:usize::from(!self.terminal_is_empty()),..Default::default()})}}
 /// 📪️ Empty input removal, physical authorities and enclosing context binding each yield separately.
 pub fn close_step(&mut self,input:RetainedTurnInput,budget:StepBudget)->OriginalActorCall<RetainedCloneStep,OriginalActorContextError>{let policy=budget.retained;let mut work_units_spent=0;let result=(||{if budget.fuel>input.work.fuel||budget.deadline_us>input.work.absolute_deadline_us{return Err(OriginalActorContextError::Refused(refusal("actor slot retirement scope exceeds its original work")))}self.validate_next_input(input).map_err(OriginalActorContextError::Refused)?;OriginalActorContext::<()>::validate_policy(input,policy).map_err(OriginalActorContextError::Refused)?;let Some(original)=self.context.as_mut()else{return Ok(RetainedCloneStep::Complete(Default::default()))};if original.terminal_is_empty(){original.validate_currency(input).map_err(OriginalActorContextError::Refused)?;if budget.fuel==0||policy.maximum_items==0||policy.maximum_depth==0{return Ok(RetainedCloneStep::Progress(Default::default()))}work_units_spent=1;drop(self.context.take());self.binding=None;return Ok(metadata(true))}original.validate(input).map_err(OriginalActorContextError::Refused)?;if budget.fuel==0{return Ok(RetainedCloneStep::Progress(Default::default()))}if original.input().is_some(){original.begin(input).map_err(OriginalActorContextError::Refused)?;self.binding=Some((input.operation,input.generation,input.epoch));if policy.maximum_items==0||policy.maximum_depth==0{return Ok(RetainedCloneStep::Progress(Default::default()))}work_units_spent=1;original.work_units_spent=1;original.record_physical(RetainedCloneProgress{copied_items:1,..Default::default()}).map_err(OriginalActorContextError::Refused)?;original.input.take();return Ok(metadata(false))}let result=original.close_step(input,budget);if original.epoch==input.epoch{self.binding=Some((input.operation,input.generation,input.epoch));work_units_spent=u64::try_from(original.work_units_spent).map_err(|_|OriginalActorContextError::Refused(refusal("retirement actual work exceeds its fixed receipt")))?;}result})();let receipt_spent=match &result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};OriginalActorCall{input,receipt_spent,work_units_spent,result}}
 pub fn terminal_is_empty(&self)->bool{self.context.is_none()&&self.binding.is_none()}
 pub fn original_loans_are_returned(&self)->bool{self.context.as_ref().is_none_or(OriginalActorContext::original_loans_are_returned)}
 pub fn native_sources_pending(&self)->bool{self.context.as_ref().is_some_and(OriginalActorContext::native_sources_pending)}
 pub fn original_return_pinned(&self)->bool{self.context.as_ref().is_some_and(OriginalActorContext::original_return_pinned)}
 pub fn native_close_requires_execution(&self)->Option<bool>{self.context.as_ref().map_or(Some(false),OriginalActorContext::native_close_requires_execution)}
}
impl Drop for OriginalActorContextSlot{fn drop(&mut self){assert!(std::thread::panicking()||(self.terminal_is_empty()),"original guest context slot reached Drop before funded context closure");}}

/// 🎫️ Carries the exact original empty admission receipt without transporting refusal prose.
#[derive(Clone,Copy,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub struct OriginalActorAdmissionReply{pub input:RetainedTurnInput,pub spent:RetainedCloneProgress,pub work_units_spent:u64,pub ready:bool,pub refusal:Option<ValueRefusalKind>}
impl OriginalActorAdmissionReply{
 pub fn borrow_original(call:&OriginalActorCall<OriginalActorAdmission,OriginalActorAdmissionFailure>)->Self{Self{input:call.input,spent:call.receipt_spent,work_units_spent:call.work_units_spent,ready:call.result.as_ref().is_ok_and(|original|original.ready),refusal:call.result.as_ref().err().and_then(|original|original.primary_value().map(|v|v.kind))}}
}
/// ↩️ Carries raw original closure effects even when a child is blocked or refuses receipt validation.
#[derive(Clone,Copy,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub struct OriginalActorCloseReply{pub input:RetainedTurnInput,pub spent:RetainedCloneProgress,pub work_units_spent:u64,pub complete:bool,pub blocked:bool,pub refusal:Option<ValueRefusalKind>}
impl OriginalActorCloseReply{
 pub fn borrow_original(call:&OriginalActorCall<RetainedCloneStep,OriginalActorContextError>)->Self{Self{input:call.input,spent:call.receipt_spent,work_units_spent:call.work_units_spent,complete:matches!(&call.result,Ok(RetainedCloneStep::Complete(_))),blocked:matches!(&call.result,Err(OriginalActorContextError::Cancellation(CancelTokenRetirementError::Blocked(_))|OriginalActorContextError::CancellationReceipt{..})),refusal:match &call.result{Err(OriginalActorContextError::Refused(original))|Err(OriginalActorContextError::Cancellation(CancelTokenRetirementError::Refused(original)))=>Some(original.kind),Err(OriginalActorContextError::CancellationReceipt{receipt,..})=>receipt.primary_value().or(receipt.receipt_refusal.as_ref()).or(receipt.context_refusal.as_ref()).map(|error|error.kind),Err(OriginalActorContextError::Original(original))=>original.primary_value().or(original.receipt_refusal.as_ref()).or(original.context_refusal.as_ref()).map(|error|error.kind),_=>None}}}
}


#[path="📥️input/🦀️.rs"]mod actor_input;
pub use actor_input::{OriginalActorInputDisposition,OriginalActorInputAdmissionReply};

#[path="📦️return/🦀️.rs"]
mod actor_return;
pub use actor_return::OriginalActorReturnSlot;

/// 🪪️ A nominal capture origin seals an actual failed native call without granting another Source or job.
pub struct OriginalActorFailureCall<I:Copy>{_origin:I,reference:semio_framework_actor_failure::ActorFailureCallReference,producer:semio_framework_job::OriginalNativeRecipientIdentity,binding:semio_framework_job::OriginalSourceBinding}
impl<I:Copy> OriginalActorFailureCall<I>{
 pub fn captured_by(origin:I,reference:semio_framework_actor_failure::ActorFailureCallReference,producer:semio_framework_job::OriginalNativeRecipientIdentity,cx:&StepContext<'_>)->Result<Self,OriginalTurnFailure>{reference.validate()?;producer.validate_context(cx)?;Ok(Self{_origin:origin,reference,producer,binding:semio_framework_job::OriginalSourceBinding::borrow(cx)})}
 pub fn reference_for(&self,producer:semio_framework_job::OriginalNativeRecipientIdentity,cx:&StepContext<'_>)->Result<semio_framework_actor_failure::ActorFailureCallReference,OriginalTurnFailure>{producer.validate_context(cx)?;if self.producer!=producer||!self.binding.matches(cx){return Err(ValueError::invariant("actor failure reference changed its actual native producer").into())}Ok(self.reference)}
}

/// 🧾️ Quotes exactly what the next step of `close_retained_source_slot` charges: its items, its demand and its work; the capture is one indivisible step of two work units.
pub fn close_retained_source_slot_quote<T:semio_framework_value::RetireOwned>(source:&Option<T>,retirement:&Option<semio_framework_value::retirement::controlled::ControlledRetirement<T>>,copy:usize)->Result<(usize,RetirementDemand,u64),ValueError>{
 match retirement{
  Some(owner) if !owner.terminal_is_empty()=>Ok((0,owner.next_demand(copy)?,owner.next_computational_work(copy)?)),
  None if source.is_none()=>Ok((0,Default::default(),0)),
  _=>{let capture=retirement.is_none();Ok((1,RetirementDemand{copy_bytes:std::mem::size_of_val(retirement)+if capture{std::mem::size_of_val(source)}else{0},depth:1,..Default::default()},if capture{2}else{1}))}
 }
}
/// ♻️ Closes an actual retained slot through its genuine actor Source and full work receipt, charging exactly its quote.
pub fn close_retained_source_slot<T:semio_framework_value::RetireOwned>(source:&mut Option<T>,retirement:&mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<T>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 cx.original_source_parent()?.validate_borrowed_context(cx)?;
 if source.is_none()&&retirement.is_none(){return Ok(true)}
 let bytes=cx.retained_grant().maximum_copy_bytes;let(items,demand,work)=close_retained_source_slot_quote(source,retirement,bytes)?;
 if let Some(owner)=retirement.as_mut(){if !owner.terminal_is_empty(){if work>cx.fuel_remaining(){return Ok(false)}semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(bytes,effect))?;return Ok(false)}}
 let capture=retirement.is_none();let progress=RetainedCloneProgress{copied_items:items,copied_bytes:demand.copy_bytes,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()<work||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(false)}cx.retained_progress().checked_add(progress)?;
 if capture{*retirement=Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(source.take().ok_or_else(||refusal("Source close keeps its original owner"))?))}else{retirement.take();}let posted=cx.consume_retained(progress);cx.consume_fuel(work);posted?;Ok(source.is_none()&&retirement.is_none())
}

