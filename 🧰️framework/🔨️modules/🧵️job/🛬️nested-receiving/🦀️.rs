//! 🪆️ Source-bound nested native receiving and exact settlement.
use crate::{StepContext,OriginalTurnFailure,OriginalTurnPrimary};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkPoll,ValueError,ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,NativeReceivingFailure,OriginalReceivingPrimary};
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}

/// 🪆️ Runs one nested receiving action under its own original turn, issued exactly what it quoted.
pub fn run_nested_receiving(cx:&mut StepContext<'_>,issued:RetainedCloneGrant,work:u64,run:impl FnOnce(&mut NativeDecodeControl<'_>,RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>)->Result<(),OriginalTurnFailure>{
 let mut scope:Option<crate::OriginalNativeDecodeSource>=None;
 if !cx.with_native_receiving_exact_value(&mut scope,(issued,work+semio_framework_value::ORIGINAL_INVOCATION_WORK),|native,offered|Ok(run(native,offered).map(RetainedCloneStep::Progress).map_err(NativeReceivingFailure::Primary).into()))?{return Ok(())}
 settle_nested_receiving(cx,issued,scope)
}
/// 📬️ Runs a nested native decoder without flattening its retained effect failure.
pub fn run_nested_native_receiving(cx:&mut StepContext<'_>,issued:RetainedCloneGrant,work:u64,run:impl FnOnce(&mut NativeDecodeControl<'_>,RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>)->Result<(),OriginalTurnFailure>{
 let mut scope:Option<crate::OriginalNativeDecodeSource>=None;
 let quoted=work.checked_add(semio_framework_value::ORIGINAL_INVOCATION_WORK).ok_or_else(||invalid("original nested decoder work quote overflow"))?;
 if !cx.with_native_receiving_exact_value(&mut scope,(issued,quoted),|native,offered|Ok(run(native,offered).into()))?{return Ok(())}
 settle_nested_receiving(cx,issued,scope)
}
/// 🚑️ Recovers one refused callback of a nested receiving action before its owner closes.
pub fn recover_nested_receiving(cx:&mut StepContext<'_>,run:impl FnOnce(&mut crate::NativeRetirementDecodeControl<'_, '_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>)->Result<(),OriginalTurnFailure>{
 let issued=cx.retained_grant();let work=cx.fuel_remaining().saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK);
 if cx.retirement_should_yield()||work==0{return Ok(())}
 let mut scope:Option<crate::OriginalNativeDecodeSource>=None;
 if !cx.with_native_retirement_receiving_value(&mut scope,(issued,work),|native,_,_|Ok(run(native).map(RetainedCloneStep::Progress).map_err(NativeReceivingFailure::Primary).into()))?{return Ok(())}
 settle_nested_receiving(cx,issued,scope)
}
/// 📬️ Posts the receipt and work of one nested turn, or returns its retained refusal.
pub fn settle_nested_receiving(cx:&mut StepContext<'_>,issued:RetainedCloneGrant,scope:Option<crate::OriginalNativeDecodeSource>)->Result<(),OriginalTurnFailure>{
 let scope=scope.ok_or_else(||invalid("original nested receiving lost its Source outcome"))?;
 let progress=scope.retained_output().map_or_else(Default::default,|poll|poll.retained_progress());
 if scope.is_refused(){return Err(OriginalTurnFailure{effects:progress,primary:OriginalTurnPrimary::NativeDecoderSource(scope),receipt_refusal:None,context_refusal:None,work_refusal:None})}
 let Ok(call)=scope.call else{return Err(invalid("original nested receiving lost its call").into())};
 match call.into_poll(){
  RetainedWorkPoll::Pending{work}=>{cx.consume_work(work);Ok(())},
  RetainedWorkPoll::Complete(turn)=>{let receipt=cx.consume_receiving_retained(issued,progress);cx.consume_work(turn.work);if let Err(failure)=turn.result{return Err(OriginalTurnFailure{effects:progress,primary:OriginalTurnPrimary::NativeDecoder(failure),receipt_refusal:receipt.err(),context_refusal:None,work_refusal:None})}Ok(receipt?)}
 }
}
