//! 🏠️ Paid Source custody of an initially vacant native receiving child.
use super::*;
use semio_framework_value_native_owned::owned::NativeReceivingChild;
use semio_framework_value_native_owned::native_decoding::{NativeReceivingConstructionBinding,OriginalConstructionAcceptedProof,OriginalConstructionPublishedProof,OriginalEffectReply,OriginalEffectReplyComplete};
use semio_framework_value_retained_clone::{OriginalRetirementFailure,RetainedAllocationEffect};
use std::mem::size_of;

/// 🧳️ Holds a vacant child behind its exact accepted original Source action.
pub struct OriginalSourceReceivingChild {
 child:Option<NativeReceivingChild<ValueError>>,
 binding:NativeReceivingConstructionBinding,
}

fn vacant(child:&NativeReceivingChild<ValueError>)->bool{
 child.terminal_is_empty()&&child.effect_is_pristine()&&child.demand.is_none()&&child.grant.is_none()&&child.work.is_none()&&child.ceiling.is_none()&&child.request.is_none()&&child.tag==0
}

impl OriginalSourceReceivingChild {
 /// 📐️ Quotes the two original option-owner movements.
 pub fn movement_demand()->RetirementDemand{
  RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<NativeReceivingChild<ValueError>>>(),depth:1,..Default::default()}
 }
 /// 📥️ Moves one vacant child under its original construction action.
 pub fn take<'a>(input:&mut Option<NativeReceivingChild<ValueError>>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if output.is_some()||!input.as_ref().is_some_and(vacant){return Ok(reply.complete(Err(ValueError::invariant("source child requires vacant input and output").into())))}
  let binding=NativeReceivingConstructionBinding::from_effect(effect)?;
  let demand=Self::movement_demand();
  if !semio_framework_value_retained_clone::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  if !effect.performed(1)?{return Err(ValueError::invariant("source child movement exceeded Work"))}
  *output=Some(Self{child:input.take(),binding});
  Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }
 /// 📤️ Returns the same vacant child after the original construction was accepted.
 pub fn release<'a>(owner:&mut Option<Self>,output:&mut Option<NativeReceivingChild<ValueError>>,proof:&OriginalConstructionAcceptedProof<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  let valid=owner.as_ref().is_some_and(|owner|owner.child.as_ref().is_some_and(vacant)&&owner.binding.action()==proof.action_identity()&&owner.binding.work()==proof.work_binding()&&owner.binding.work_action()==proof.work_action()&&owner.binding.work().matches_effect(effect));
  if !valid||output.is_some(){return Ok(reply.complete(Err(ValueError::invariant("source child release requires its accepted original action").into())))}
  Self::release_paid(owner,output,effect,reply)
 }
 /// ↩️ Returns the same vacant child after the original construction was refused.
 pub fn release_refused<'a>(owner:&mut Option<Self>,output:&mut Option<NativeReceivingChild<ValueError>>,proof:&OriginalConstructionPublishedProof<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  let valid=proof.status()==semio_framework_value_native_owned::OriginalConstructionAcceptStatus::Refused&&owner.as_ref().is_some_and(|owner|owner.child.as_ref().is_some_and(vacant)&&owner.binding.action()==proof.action_identity()&&owner.binding.work()==proof.work_binding()&&owner.binding.work_action()==proof.work_action()&&owner.binding.work().matches_effect(effect));
  if !valid||output.is_some(){return Ok(reply.complete(Err(ValueError::invariant("source child release requires its refused original action").into())))}
  Self::release_paid(owner,output,effect,reply)
 }
 fn release_paid<'a>(owner:&mut Option<Self>,output:&mut Option<NativeReceivingChild<ValueError>>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  let demand=Self::movement_demand();
  if !semio_framework_value_retained_clone::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  if !effect.performed(1)?{return Err(ValueError::invariant("source child release exceeded Work"))}
  let mut held=owner.take().expect("source child checked");
  *output=held.child.take();
  Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }
}

impl Drop for OriginalSourceReceivingChild {
 fn drop(&mut self){assert!(std::thread::panicking()||self.child.is_none(),"source child requires its settled original release")}
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn source_custody_accepts_only_vacant_metadata(){
  let cases:serde_json::Value=serde_json::from_str(include_str!("cases.json")).unwrap();
  for case in cases.as_array().unwrap(){
   let mut child=NativeReceivingChild::<ValueError>::default();
   match case["field"].as_str().unwrap(){
    "none"=>{},
    "demand"=>child.demand=Some(Default::default()),
    "grant"=>child.grant=Some(Default::default()),
    "work"=>child.work=Some(0),
    "ceiling"=>child.ceiling=Some(0),
    "request"=>child.request=Some((0,0)),
    "tag"=>child.tag=1,
    _=>panic!("unknown case"),
   }
   assert_eq!(vacant(&child),case["vacant"].as_bool().unwrap(),"{case:?}");
   child.demand=None;child.grant=None;child.work=None;child.ceiling=None;child.request=None;child.tag=0;
   assert!(child.terminal_is_empty()&&child.effect_is_pristine());
  }
 }
 #[test]
 fn source_child_refuses_real_work_without_construction_action(){
  use semio_framework_value_testing_effect_bank::{EffectBank,Wallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
  let stock=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:32};
  let cases:serde_json::Value=serde_json::from_str(include_str!("issuer-cases.json")).unwrap();
  let expected=&cases[0];
  let mut bank=EffectBank::new(Wallet::new(stock,16));
  let mut input=Some(NativeReceivingChild::<ValueError>::default());
  let mut output=None;
  let (turn,_)=bank.run(stock,1,|effect|{
   assert!(effect.work_source_turn().is_some());
   assert!(effect.construction_action().is_none());
   let mut reply=None;
   let result=OriginalSourceReceivingChild::take(&mut input,&mut output,effect,OriginalEffectReply::borrow(&mut reply).unwrap());
   let accepted=result.is_ok();
   drop(result);
   assert_eq!(accepted,expected["accepted"].as_bool().unwrap());
   assert!(reply.is_none());
   assert_eq!(input.as_ref().is_some_and(vacant),expected["inputRetained"].as_bool().unwrap());
   assert_eq!(output.is_some(),expected["outputPresent"].as_bool().unwrap());
   RetainedWorkPoll::Complete(RetainedWorkOutcome::<(),ValueError>{result:Ok(()),work:0})
  });
  assert!(matches!(turn,RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(()),work:0})));
  assert!(input.as_ref().is_some_and(vacant));
  assert!(output.is_none());
 }

}
