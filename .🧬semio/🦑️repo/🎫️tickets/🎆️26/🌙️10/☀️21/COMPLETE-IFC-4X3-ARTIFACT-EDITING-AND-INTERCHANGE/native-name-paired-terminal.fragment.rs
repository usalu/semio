// Ticket-only candidate for the existing reactor patch-owner test module.
// The separately passed Vec models opaque custody, not selection or publication authority.
use semio_framework_value::{OriginalRetirementFailure, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, retirement::RetireOwned, retained_clone::RetainedCloneClose};

struct OpaqueDonorTerminal { donor: Option<Vec<u8>>, closing: RetainedCloneClose }

impl OpaqueDonorTerminal {
    fn new(donor: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<Option<Self>, semio_framework_job::OriginalTurnFailure> {
        let grant = cx.retained_grant();
        if donor.as_ref().is_none_or(|value| value.len() > 1020 || value.capacity() > 1020) || !Vec::<u8>::controlled_retirement_supported() || cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < std::mem::size_of::<Self>() { return Ok(None); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Self>(), ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(Some(Self { donor: donor.take(), closing: RetainedCloneClose::default() }))
    }
    fn terminal_is_empty(&self) -> bool { self.donor.is_none() && self.closing.is_empty() }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(true); }
        let body = cx.retained_grant().maximum_copy_bytes.min(4096);
        let demand = self.closing.next_owner_demands::<Vec<u8>>(self.donor.is_some(), &None, body)?;
        if self.closing.is_empty() {
            semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let turn = self.closing.begin_granted(&mut self.donor, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(OriginalRetirementFailure::from), work: turn.work })
            })?;
        } else {
            semio_framework_job::close_original_effect_step(cx, demand, |effect| self.closing.step_granted(body, effect))?;
        }
        Ok(self.terminal_is_empty())
    }
}

impl Drop for OpaqueDonorTerminal {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty()); }
}

fn close_paired_terminal(tree: &mut MountedTreeTerminal, donor: &mut OpaqueDonorTerminal, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    if !tree.terminal_is_empty() { tree.close_step(cx, false)?; return Ok(false); }
    donor.close_step(cx)
}
