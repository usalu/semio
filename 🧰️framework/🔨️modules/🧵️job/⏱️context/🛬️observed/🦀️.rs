//! 🪪️ Original Source custody for one permitted native receiving poll.
use super::*;
#[path="🏠️child/🦀️.rs"]
mod source_child;
pub use source_child::OriginalSourceReceivingChild;

/// 🧳️ Keeps one observed child poll and its Source settlement in the same typed owner.
pub struct OriginalObservedReceivingPoll{poll:semio_framework_value_native_owned::owned::NativeReceivingObservedPoll,staged:Option<RetainedCloneProgress>,staged_work:Option<u64>,confirmed:bool}
impl OriginalObservedReceivingPoll{
 /// 🔎️ Borrows the original child poll without transferring any owned refusal.
 pub fn poll(&self)->&semio_framework_value_native_owned::owned::NativeReceivingObservedPoll{&self.poll}
 /// 🧾️ Reports whether both the exact invocation and Source observation settled.
 pub fn source_settled(&self)->bool{self.confirmed}
 /// 📐️ Quotes consuming the already-receipted matching observation.
 pub fn reconcile_equal_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<RetainedCloneProgress>>()+std::mem::size_of::<Option<u64>>()+std::mem::size_of::<bool>(),depth:1,..Default::default()}}
 /// 🧾️ Consumes one Source observation only when it already covers the exact semantic receipt.
 pub fn reconcile_equal<'reply,E:semio_framework_value_native_owned::native_decoding::NativeReceivingEffectError>(&mut self,evidence:&semio_framework_value_native_owned::owned::NativeReceivingHandoffEvidence<'_,E>,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>)->Result<semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,RetainedCloneStep,semio_framework_value_retained_clone::OriginalRetirementFailure>,ValueError>{
  let identity=self.poll.witness().map(|witness|witness.semantic_identity());
  if !self.confirmed||!self.poll.completed_in_invocation()||identity!=Some(evidence.semantic_identity())||!evidence.semantic_identity().0.matches_effect(effect)||self.staged!=Some(evidence.retained_progress())||self.staged_work.map(u128::from)!=Some(evidence.work()){return Ok(reply.complete(Err(ValueError::invariant("observed Source receipt does not exactly cover this original child").into())))}
  let demand=Self::reconcile_equal_demand();if !semio_framework_value_retained_clone::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"observed Source reconciliation exceeded Work"))}self.staged=None;self.staged_work=None;self.confirmed=false;
  Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }
}
impl semio_framework_value_retained_clone::retirement::RetireOwned for OriginalObservedReceivingPoll{
 type RetirementCursor=<semio_framework_value_native_owned::owned::NativeReceivingObservedPoll as semio_framework_value_retained_clone::retirement::RetireOwned>::RetirementCursor;
 fn retirement_ready(&self)->bool{semio_framework_value_retained_clone::retirement::RetireOwned::retirement_ready(&self.poll)}
 fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value_retained_clone::retirement::RetireOwned::retirement_seed(self.poll)}
 fn controlled_retirement_supported()->bool{semio_framework_value_retained_clone::retirement::support::controlled_retirement_supported::<Self>()}
 fn controlled_retirement_supported_in(path:&semio_framework_value_retained_clone::retirement::RetirementSupport<'_>)->bool{path.supports::<semio_framework_value_native_owned::owned::NativeReceivingObservedPoll>()}
}
fn confirmed_receipt(confirmed:bool,progress:Option<RetainedCloneProgress>,work:Option<u64>)->Option<(RetainedCloneProgress,u64)>{
 if !confirmed{return None}
 Some((progress?,work?))
}

/// 🧾️ Borrows one exact Source-confirmed child observation and its paid receipt; inspect the child observation for its own refusals before accepting it.
pub struct OriginalObservedReceivingReceipt<'a>{poll:&'a semio_framework_value_native_owned::owned::NativeReceivingObservedPoll,progress:RetainedCloneProgress,work:u64}
impl<'a> OriginalObservedReceivingReceipt<'a>{
 pub fn poll(&self)->&'a semio_framework_value_native_owned::owned::NativeReceivingObservedPoll{self.poll}
 pub fn progress(&self)->RetainedCloneProgress{self.progress}
 pub fn work(&self)->u64{self.work}
}
/// 🫴️ Lends a settled observed poll while keeping its complete Source outcome resident.
pub trait OriginalObservedReceivingOutcomeExt{
 /// 🔐️ Returns the original owner only when every enclosing Source observation succeeded.
 fn observed_receiving_mut(&mut self)->Option<&mut OriginalObservedReceivingPoll>;
 /// 🧾️ Borrows a complete Source receipt while retaining the original outcome.
 fn observed_receiving_receipt(&self)->Option<OriginalObservedReceivingReceipt<'_>>;
}
fn can_confirm<T>(outcome:&OriginalNativeReceivingOutcome<T>)->bool{!outcome.is_refused()}
impl OriginalObservedReceivingOutcomeExt for OriginalNativeReceivingOutcome<OriginalObservedReceivingPoll>{
 fn observed_receiving_mut(&mut self)->Option<&mut OriginalObservedReceivingPoll>{if !can_confirm(self){return None}self.call.as_mut().ok().filter(|value|value.source_settled())}
 fn observed_receiving_receipt(&self)->Option<OriginalObservedReceivingReceipt<'_>>{
  if !can_confirm(self){return None}
  let value=self.call.as_ref().ok()?;
  let (progress,work)=confirmed_receipt(value.confirmed,value.staged,value.staged_work)?;
  Some(OriginalObservedReceivingReceipt{poll:&value.poll,progress,work})
 }
}
impl StepContext<'_>{
 /// 📦️ Retains the typed callback output under the actual original receiving scope.
 pub fn with_native_receiving_work_value<T>(&mut self,out:&mut Option<OriginalNativeReceivingOutcome<T>>,floor:RetirementDemand,operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant,u64)->Result<T,ValueError>)->Result<bool,OriginalTurnFailure>{
  if self.receiving_floor_exceeds_turn(floor){return Ok(false)}self.ledger.receiving.open(self.retained_grant()).map_err(OriginalTurnFailure::from)?;
  let mut operation=Some(operation);let quote=self.covering_receiving_quote(floor);
  self.original_receiving_outcome(out,quote,Self::floor_grant(floor),semio_framework_job_receiving::OriginalReceivingOperation::ReceiveScoped{scope_funded:false,run:&mut |native,grant,units|operation.take().unwrap()(native,grant,units),observe:None})
 }
 /// 📦️ Retains the typed callback output under the exact original grant and work quote.
 pub fn with_native_receiving_exact_value<T>(&mut self,out:&mut Option<OriginalNativeReceivingOutcome<T>>,quote:(RetainedCloneGrant,u64),operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant)->Result<T,ValueError>)->Result<bool,OriginalTurnFailure>{
  self.native_receiving_exact_value(out,quote,false,operation)
 }
 /// 🧾️ Reuses the decoder's current Source scope for effects posted through its original construction recipient.
 pub fn with_native_receiving_exact_scope_value<T>(&mut self,out:&mut Option<OriginalNativeReceivingOutcome<T>>,quote:(RetainedCloneGrant,u64),operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant)->Result<T,ValueError>)->Result<bool,OriginalTurnFailure>{
  let opened=self.native_receiving_exact_value(out,quote,true,operation)?;
  if opened{
   let paid=self.ledger.receiving.spent();
   self.ledger.receiving.settle(quote.0,paid)?;
  }
  Ok(opened)
 }
 fn native_receiving_exact_value<T>(&mut self,out:&mut Option<OriginalNativeReceivingOutcome<T>>,quote:(RetainedCloneGrant,u64),scope_funded:bool,operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant)->Result<T,ValueError>)->Result<bool,OriginalTurnFailure>{
  self.ledger.receiving.open(self.retained_grant()).map_err(OriginalTurnFailure::from)?;let mut operation=Some(operation);let floor=Self::quote_floor(quote.0);
  self.original_receiving_outcome_exact(out,Some(quote),floor,semio_framework_job_receiving::OriginalReceivingOperation::ReceiveScoped{scope_funded,run:&mut |native,grant,_|operation.take().unwrap()(native,grant),observe:None},true,None,None)
 }
  /// ⏱️ Retains typed output and identifies a deadline or cancellation observed during the scoped call.
  pub fn with_native_receiving_exact_value_interruption<T>(&mut self,out:&mut Option<OriginalNativeReceivingOutcome<T>>,quote:(RetainedCloneGrant,u64),scope_funded:bool,operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant,&NativeReadinessWitness)->Result<T,ValueError>)->Result<(bool,Option<NativeReadinessInterruption>),OriginalTurnFailure>{
   self.ledger.receiving.open(self.retained_grant()).map_err(OriginalTurnFailure::from)?;let witness=NativeReadinessWitness::default();let mut operation=Some(operation);let floor=Self::quote_floor(quote.0);
   let opened=self.original_receiving_outcome_exact(out,Some(quote),floor,semio_framework_job_receiving::OriginalReceivingOperation::ReceiveScoped{scope_funded,run:&mut |native,grant,_|operation.take().unwrap()(native,grant,&witness),observe:None},true,Some(&witness),None)?;
   if opened&&scope_funded{let paid=self.ledger.receiving.spent();self.ledger.receiving.settle(quote.0,paid)?;}
   Ok((opened,witness.interruption()))
  }
  /// 🪪️ Retains one permitted child poll with its exact posted Source observation.
 pub fn with_native_receiving_exact_observed(&mut self,out:&mut Option<OriginalNativeReceivingOutcome<OriginalObservedReceivingPoll>>,quote:(RetainedCloneGrant,u64),operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant,semio_framework_value_native_owned::owned::NativeReceivingInvocation)->Result<semio_framework_value_native_owned::owned::NativeReceivingObservedPoll,ValueError>)->Result<bool,OriginalTurnFailure>{
  self.ledger.receiving.open(self.retained_grant()).map_err(OriginalTurnFailure::from)?;let (permit,key)=semio_framework_value_native_owned::owned::NativeReceivingInvocation::issue().map_err(OriginalTurnFailure::from)?;
  let mut operation=Some(operation);let mut permit=Some(permit);
  let mut run=|native:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,grant,_|{let poll=operation.take().expect("observed callback runs once")(native,grant,permit.take().expect("observed permit runs once"))?;Ok(OriginalObservedReceivingPoll{poll,staged:None,staged_work:None,confirmed:false})};
  let mut finish=|value:&mut OriginalObservedReceivingPoll,progress,work|{if !value.poll.matches(&key){return Err(ValueError::invariant("observed child changed its Source invocation"))}value.staged=Some(progress);value.staged_work=Some(work);Ok(())};
  let floor=Self::quote_floor(quote.0);let result=self.original_receiving_outcome_exact(out,Some(quote),floor,semio_framework_job_receiving::OriginalReceivingOperation::ReceiveScoped{scope_funded:false,run:&mut run,observe:Some(&mut finish)},true,None,None);
  if matches!(&result,Ok(true)){if let Some(outcome)=out.as_mut(){if can_confirm(outcome){if let Ok(value)=&mut outcome.call{value.confirmed=value.staged.is_some()&&value.staged_work.is_some()}}}}result
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn observed_source_never_confirms_any_retained_refusal(){
  let cases:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
  for case in cases.as_array().unwrap(){
   let fault=case["fault"].as_str().unwrap();let value=||ValueError::invariant("retained refusal");
   let call=if fault=="call"{Err(semio_framework_value_native_owned::native_decoding::NativeCallFailure{output:None,operation:Some(value()),context:None,receipt_refusal:None})}else{Ok(())};
   let outcome=OriginalNativeReceivingOutcome{call,source_refusal:(fault=="source").then(value),scope_refusal:(fault=="scope").then(value),observation_refusal:(fault=="observation").then(value),settlement_refusal:(fault=="settlement").then(value)};
   assert_eq!(can_confirm(&outcome),case["confirm"].as_bool().unwrap(),"{fault}");
  }
 }
 #[test]
 fn source_receipt_requires_confirmed_complete_observation(){
  let cases:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/receipt.json")).unwrap();
  for case in cases.as_array().unwrap(){
   let confirmed=case["confirmed"].as_bool().unwrap();
   let progress=case["progress"].as_bool().unwrap().then_some(RetainedCloneProgress::default());
   let work=case["work"].as_bool().unwrap().then_some(0);
   assert_eq!(confirmed_receipt(confirmed,progress,work).is_some(),case["available"].as_bool().unwrap());
  }
 }

}
