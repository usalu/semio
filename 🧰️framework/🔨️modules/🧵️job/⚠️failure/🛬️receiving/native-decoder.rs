//! 🛬️ Preserves the complete original decoder poll through Source settlement.
use super::{NativeReceivingFailure,RetainedCloneProgress};
use semio_framework_job_receiving::OriginalNativeReceivingOutcome;
use semio_framework_value_retained_clone::{RetainedCloneStep,RetainedWorkPoll,retirement::{RetireOwned,RetirementSupport}};

/// 📬️ An original decoder poll whose dynamic failure is retired under its enclosing owner.
#[derive(Debug)]
pub struct OriginalNativeDecodePoll(RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>);

impl OriginalNativeDecodePoll {
 /// 🔓️ Returns the full original poll after the Source accepts its settlement.
 pub fn into_poll(self)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{self.0}
 /// ⛽️ Returns the original decoder Work measured in the callback.
 pub fn work(&self)->u128{match &self.0{RetainedWorkPoll::Pending{work}=>*work,RetainedWorkPoll::Complete(turn)=>turn.work}}
 /// ⏳️ Tests whether the original callback still owns its operation.
 pub fn is_pending(&self)->bool{matches!(&self.0,RetainedWorkPoll::Pending{..})}
 /// 📊️ Returns the measured physical effect of the exact callback result.
 pub fn retained_progress(&self)->RetainedCloneProgress{match &self.0{RetainedWorkPoll::Pending{..}=>Default::default(),RetainedWorkPoll::Complete(turn)=>turn.result.as_ref().map_or_else(NativeReceivingFailure::retained_progress,|step|step.progress())}}
 /// ⚠️ Borrows the complete decoder failure when the callback completed with one.
 pub fn failure(&self)->Option<&NativeReceivingFailure>{match &self.0{RetainedWorkPoll::Complete(turn)=>turn.result.as_ref().err(),_=>None}}
 pub(super) fn status(&self)->&'static str{match &self.0{RetainedWorkPoll::Pending{..}=>"pending",RetainedWorkPoll::Complete(turn)=>match &turn.result{Ok(RetainedCloneStep::Progress(_))=>"progress",Ok(RetainedCloneStep::Complete(_))=>"complete",Err(_)=>"failed"}}}
}
impl From<RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>> for OriginalNativeDecodePoll {
 fn from(poll:RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>)->Self{Self(poll)}
}
impl RetireOwned for OriginalNativeDecodePoll {
 type RetirementCursor=<Option<NativeReceivingFailure> as RetireOwned>::RetirementCursor;
 fn retirement_ready(&self)->bool{self.failure().is_none_or(RetireOwned::retirement_ready)}
 fn retirement_seed(self)->Self::RetirementCursor{match self.0{RetainedWorkPoll::Pending{..}=>None,RetainedWorkPoll::Complete(turn)=>turn.result.err()}.retirement_seed()}
 fn controlled_retirement_supported()->bool{<Option<NativeReceivingFailure> as RetireOwned>::controlled_retirement_supported()}
 fn controlled_retirement_supported_in(path:&RetirementSupport<'_>)->bool{path.supports::<Option<NativeReceivingFailure>>()}
}

/// 🔗️ The original Source and decoder poll, including results retained during later refusal.
pub type OriginalNativeDecodeSource=OriginalNativeReceivingOutcome<OriginalNativeDecodePoll>;
