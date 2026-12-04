//! 🎟️ Original-source work admission and receipt settlement.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{OriginalTurnFailure,StepContext,receive_original_retained_work};

/// ⏭️ Runs one admitted physical turn and settles its original receipt.
pub fn run_work(
    cx: &mut StepContext<'_>, demand: RetirementDemand,
    run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError>,
) -> Result<bool, OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if cx.original_retirement_active() || cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) {
        return Ok(false);
    }
    let Some((mut turn, performed)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| run(effect))? else {
        return Ok(false);
    };
    turn.work = turn.work.max(performed);
    Ok(matches!(receive_original_retained_work(cx, turn)?, RetainedCloneStep::Complete(_)))
}
