//! 💰️ Funded receiver loop: one reply folds in command steps proportional to its size over the grant, never to the number of units a step may spend one at a time.

use semio_framework_job::{OriginalTurnFailure, StepContext};

/// ⛽️ Repeats one retained receiver step while its grant and fuel pay and the step moves something.
/// @see [`crate::FlowEvaluationReplyReceiver::step`]
pub fn funded(cx: &mut StepContext<'_>, mut step: impl FnMut(&mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>) -> Result<bool, OriginalTurnFailure> {
    loop {
        let before = (cx.retained_progress(), cx.original_total_fuel_remaining());
        let folded = step(cx)?;
        if folded || cx.should_yield() || cx.is_cancelled() || before == (cx.retained_progress(), cx.original_total_fuel_remaining()) { return Ok(folded) }
    }
}
