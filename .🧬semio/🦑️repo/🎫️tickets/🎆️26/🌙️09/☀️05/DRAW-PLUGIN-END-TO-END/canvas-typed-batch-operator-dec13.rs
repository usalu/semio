
use semio_framework_value::RetainedWorkOutcome;
use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectFailure;
/// 🧾 Keeps pending Work or the complete native failure in the original caller's custody.
pub enum CanvasSequenceBatchExit {
 Pending { work:u128 },
 Stopped,
 Failure(RetainedWorkOutcome<RetainedCloneStep,NativeReceivingEffectFailure<OriginalRetirementFailure>>),
}
impl CanvasSequenceBox {
 /// 🔂 Drives at most 256 individually settled original actions under the same borrowed receiver.
 pub fn step_batch(&mut self,control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,work:u64,maximum_actions:usize,complete:&mut impl FnMut(RetainedCloneStep,u128)->bool)->Result<CanvasSequenceBatchExit,ValueError>{
  for _ in 0..maximum_actions.min(256) {
   if self.status()!=CanvasTypedLayerStatus::Running {break}
   match self.step(control,demand,work)? {
    NativeReceivingEffectPoll::Pending{work}=>return Ok(CanvasSequenceBatchExit::Pending{work}),
    NativeReceivingEffectPoll::Complete(turn)=>match turn.result {
     Ok(step)=>{if !complete(step,turn.work){break}},
     Err(failure)=>return Ok(CanvasSequenceBatchExit::Failure(RetainedWorkOutcome{result:Err(failure),work:turn.work})),
    },
   }
  }
  Ok(CanvasSequenceBatchExit::Stopped)
 }
}
