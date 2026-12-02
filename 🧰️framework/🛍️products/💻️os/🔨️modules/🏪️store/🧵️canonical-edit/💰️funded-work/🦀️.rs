//! 💰️ Funded progress and retained-work helpers shared by canonical edit owners.
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedWorkPoll, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneProgress, RetainedCloneStep}};

/// 🪙️ Records exactly the work a grant-shaped step performed into the caller's one effect.
pub fn pay(effect:&mut RetainedAllocationEffect<'_>,work:u128)->Result<(),ValueError>{if work==0{return Ok(())}if u64::try_from(work).is_ok_and(|work|effect.performed(work).unwrap_or(false)){Ok(())}else{Err(ValueError::literal(ValueRefusalKind::WorkLimit,"canonical native source exceeds its work ceiling"))}}
/// 🪙️ A progressing step that recorded no work pays exactly one unit.
pub fn paid_progress(effect:&mut RetainedAllocationEffect<'_>,step:RetainedCloneStep)->Result<RetainedCloneStep,ValueError>{if effect.performed_work()==0&&step.progress()!=RetainedCloneProgress::default(){pay(effect,1)?;}Ok(step)}
/// 🚦️ A pending child keeps its resident effect and reports no new progress; a settled failure is kept.
pub fn polled(poll:OriginalRetirementPoll)->Result<RetainedCloneProgress,ValueError>{match poll{RetainedWorkPoll::Pending{..}=>Ok(Default::default()),RetainedWorkPoll::Complete(turn)=>turn.result.map(|step|step.progress()).map_err(|failure|failure.into_value_error())}}
