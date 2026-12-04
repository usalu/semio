//! 🪢️ Original retained reply routing and paid settlement.
use crate::owe;
use crate::field::{Done,Flight,Reply};
use semio_framework_value::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedWorkOutcome,RetirementPollExit,ValueError,retained_clone::RetainedCloneProgress};
/// 📥️ Lends this turn's slot to one child action.
#[doc(hidden)]
pub fn slot<T,E>(stash:&mut Option<Result<T,E>>)->Result<Reply<'_,T,E>,ValueError>{semio_framework_value::retained_clone::OriginalEffectReply::borrow(stash)}
/// 🪢️ Runs a child that completes natively inside the caller's own original action (alias release, output moves) and adds its performed work to the caller's total.
#[doc(hidden)]
pub fn native_child<T,E>(effect:&mut RetainedAllocationEffect<'_>,work:&mut u128,call:impl for<'r> FnOnce(&mut RetainedAllocationEffect<'_>,Reply<'r,T,E>)->Result<Done<'r,T,E>,ValueError>)->Result<Result<T,E>,ValueError>{
 let before=effect.performed_work();let mut stash=None;
 let done=slot(&mut stash).and_then(|reply|call(effect,reply));
 *work+=effect.performed_work().saturating_sub(before);drop(done?);
 stash.take().ok_or_else(||ValueError::invariant("native retained child left its reply pending"))
}
/// 🛰️ Runs one pending-capable child under the owner's retained route and returns its recorded result, or leaves the whole turn pending.
#[doc(hidden)]
#[macro_export]
macro_rules! retained_routed{
 ($flight:expr,$effect:ident,$recover:expr,$route:expr,$body:expr,$max:expr,$loan:expr,$work:expr,|$r:ident| $fresh:expr,$again:expr)=>{{
  let mut stash=None;let before=$effect.performed_work();
  if $recover{if $flight.resume(&*$effect,$body,$max,$loan)?!=$route{return Err($crate::value::ValueError::invariant("retained action route changed").into())}}else{$flight.start(&*$effect,$route,$body,$max,$loan)?;}
  {let $r=$crate::slot(&mut stash)?;let done=if $recover{$again}else{$fresh}?;drop(done);}
  $work+=$effect.performed_work().saturating_sub(before);
  match $flight.settle(&mut stash){None=>return Err($crate::value::RetirementPollExit::Pending(0)),Some(result)=>result}
 }};
}
/// 🔁️ Runs one poll-shaped child under the owner's retained route; a Pending poll keeps the route for the recovery turn.
#[doc(hidden)]
pub fn polled<T,E>(flight:&mut Flight,effect:&mut RetainedAllocationEffect<'_>,recover:bool,route:u8,body:usize,work:&mut u128,call:impl FnOnce(&mut RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkPoll<T,E>)->Result<Result<T,E>,RetirementPollExit>{
 if recover{if flight.resume(&*effect,body,0,None)?!=route{return Err(ValueError::invariant("retained poll route changed").into())}}else{flight.start(&*effect,route,body,0,None)?;}
 match call(effect){
  semio_framework_value::RetainedWorkPoll::Complete(turn)=>{*work+=turn.work;let mut cleared=Some(());flight.settle(&mut cleared);Ok(turn.result)},
  semio_framework_value::RetainedWorkPoll::Pending{work:pending}=>{*work+=pending;Err(RetirementPollExit::Pending(0))},
 }
}
/// ⏳️ Settles a pending-capable turn into its reply: a recorded result, or pending after the owed work is charged.
#[doc(hidden)]
pub fn conclude<'r,T>(effect:&mut RetainedAllocationEffect<'_>,base:u128,result:Result<T,RetirementPollExit>,work:u128,progress:impl FnOnce(&T)->RetainedCloneProgress,reply:Reply<'r,T,OriginalRetirementFailure>)->Result<Done<'r,T,OriginalRetirementFailure>,ValueError>{
 match result{
  Err(RetirementPollExit::Pending(_))=>Ok(match owe(effect,base,work){Ok(())=>reply.pending(),Err(refusal)=>reply.complete(Err(OriginalRetirementFailure::from_work_refusal(refusal)))}),
  Err(RetirementPollExit::Failed(failure))=>Ok(reply.complete(settle_value(effect,base,Err(failure),work,progress).result)),
  Ok(value)=>Ok(reply.complete(settle_value(effect,base,Ok(value),work,progress).result)),
 }
}

/// 🧾️ Settles a typed turn against its effect once; a work refusal never drops the primary failure.
pub fn settle_value<T>(effect:&mut RetainedAllocationEffect<'_>,base:u128,result:Result<T,OriginalRetirementFailure>,work:u128,progress:impl FnOnce(&T)->RetainedCloneProgress)->RetainedWorkOutcome<T,OriginalRetirementFailure>{
 let result=match(result,owe(effect,base,work)){
  (result,Ok(()))=>result,
  (Ok(step),Err(refusal))=>Err(OriginalRetirementFailure::from_work_refusal(refusal.with_retained_progress(progress(&step)))),
  (Err(primary),Err(refusal))=>Err(OriginalRetirementFailure::from_owned_parts(None,Some(refusal),None,None,Some(Box::new(primary)),None)),
 };
 RetainedWorkOutcome{result,work}
}
