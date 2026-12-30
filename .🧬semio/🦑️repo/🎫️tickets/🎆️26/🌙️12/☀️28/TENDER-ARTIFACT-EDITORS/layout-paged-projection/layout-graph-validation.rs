//! ✅️ Connects the original natural-file output to the retained Layout graph validator.
use crate::receiving_owner::NaturalJsonValidation;
use semio_framework_job::{close_original_retained_effect_step, receive_original_retained_work, OriginalTurnFailure, StepContext};
use semio_framework_value::{retained_clone::{retained_clone_grant_admits, RetainedCloneRef, RetainedCloneStep}, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_s_artifact_layout_layout_model::{snapshot::LayoutSnapshot, validation::retained::LayoutValidationCursor};

pub struct LayoutGraphValidation(LayoutValidationCursor);

impl Default for LayoutGraphValidation {
    fn default() -> Self {
        Self(LayoutValidationCursor::standalone())
    }
}

impl NaturalJsonValidation<LayoutSnapshot> for LayoutGraphValidation {
    fn advance(&mut self, snapshot: RetainedCloneRef<'_, LayoutSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let body = grant.maximum_copy_bytes;
        let demand = self.0.demand(snapshot, body)?;
        cx.admit_supply(demand)?;
        if cx.is_cancelled() || cx.should_yield() || !retained_clone_grant_admits(grant, demand) {
            return Ok(false);
        }
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| self.0.advance(snapshot, body, effect))? else {
            return Ok(false);
        };
        let mut done = false;
        let result = result.map(|turn| {
            done = turn.done;
            turn
        }).and_then(|turn| match turn.error {
            Some(message) => Err(ValueError::literal(ValueRefusalKind::InvalidValue, message).with_retained_progress(turn.progress)),
            None => Ok(RetainedCloneStep::Progress(turn.progress)),
        });
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(done)
    }

    fn begin_close(&mut self) {
        self.0.begin_close();
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.0.close_demand(body)?;
        close_original_retained_effect_step(cx, demand, |effect| self.0.close_step(body, effect))?;
        Ok(self.0.terminal_is_empty())
    }

    fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.0.close_demand(body)
    }

    fn terminal_is_empty(&self) -> bool {
        self.0.terminal_is_empty()
    }
}
