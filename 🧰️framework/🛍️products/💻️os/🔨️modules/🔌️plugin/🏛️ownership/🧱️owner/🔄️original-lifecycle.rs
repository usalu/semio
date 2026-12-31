//! 🔄️ Original worker and rejection lifecycle accounting.
use crate::bounded_ownership::PluginLifecycleStep;
use semio_framework_value::{RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep};

/// 🎞️ Folds a pending child poll into a zero-progress retry and keeps a settled failure.
pub fn poll_step(poll:semio_framework_value::OriginalRetirementPoll)->Result<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>{match poll{semio_framework_value::RetainedWorkPoll::Pending{..}=>Ok(RetainedCloneStep::Progress(Default::default())),semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.result}}

/// 🧮️ A worker job reports only its fresh effects; the receipt of the enclosing lifecycle turn also covers the reserved returns it redeemed.
fn original_redeeming_lifecycle_step(cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant,demand:RetirementDemand,advance:impl FnOnce(&mut semio_framework_job::StepContext<'_>,RetainedCloneGrant)->Result<(PluginLifecycleStep,bool),crate::bounded_ownership::PluginLifecycleFailure>)->Result<PluginLifecycleStep,crate::bounded_ownership::PluginLifecycleFailure>{
    let reserved=cx.reserved_return_progress();
    let mut step=crate::bounded_ownership::original_lifecycle_step(cx,grant,demand,advance)?;
    if let PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress)=&mut step{*progress=progress.checked_add(crate::bounded_ownership::original_lifecycle_delta(reserved,cx.reserved_return_progress())?)?}
    Ok(step)
}

/// 🎟️ Keeps original worker receipts and child terminal evidence through one admitted lifecycle turn.
pub fn original_worker_lifecycle(cx:&mut semio_framework_job::StepContext<'_>,demand:RetirementDemand,grant:RetainedCloneGrant,reason:&'static str,owner:impl FnOnce(&mut semio_framework_job::StepContext<'_>)->Result<(semio_framework_job_worker_authority::WorkerJobCloseStep,bool),semio_framework_job::OriginalTurnFailure>)->Result<PluginLifecycleStep,crate::bounded_ownership::PluginLifecycleFailure>{
    original_redeeming_lifecycle_step(cx,grant,demand,|cx,grant|{
        let(step,terminal)=cx.with_retained_loan(grant,owner)?;
        let step=match step{
            semio_framework_job_worker_authority::WorkerJobCloseStep::Pending{progress}if progress.fits(grant)=>PluginLifecycleStep::Progress(progress),
            semio_framework_job_worker_authority::WorkerJobCloseStep::Complete{progress}if progress.fits(grant)&&terminal=>PluginLifecycleStep::Progress(progress),
            semio_framework_job_worker_authority::WorkerJobCloseStep::Blocked=>PluginLifecycleStep::AwaitingInput{reason},
            _=>return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original worker retirement violated its grant or terminal witness").with_retained_progress(step.progress()).into())
        };Ok((step,false))
    })
}

/// 🎟️ Retains the whole original rejected source through its actual context and paid terminal witness.
#[doc(hidden)]
pub fn original_rejection_lifecycle(cx:&mut semio_framework_job::StepContext<'_>,demand:RetirementDemand,grant:RetainedCloneGrant,reason:&'static str,owner:impl FnOnce(&mut semio_framework_job::StepContext<'_>)->Result<(semio_framework_job::InteractiveJobCloseStep,bool),semio_framework_job::OriginalTurnFailure>)->Result<PluginLifecycleStep,crate::bounded_ownership::PluginLifecycleFailure>{
    original_redeeming_lifecycle_step(cx,grant,demand,|cx,grant|{
        let(step,terminal)=cx.with_retained_loan(grant,owner)?;let step=match step.admit(grant,terminal)?{
            semio_framework_job::InteractiveJobCloseStep::Pending{progress}|semio_framework_job::InteractiveJobCloseStep::Complete{progress}=>PluginLifecycleStep::Progress(progress),
            semio_framework_job::InteractiveJobCloseStep::Blocked=>PluginLifecycleStep::AwaitingInput{reason},
        };Ok((step,false))
    })
}

