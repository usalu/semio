//! 📝️ Bounded, resumable Clipboard identifier copying.
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneClose};
use semio_s_artifact_layout_layout_clipboard_core::admit_scan_turn;
use semio_s_artifact_layout_layout_clipboard_wire::packet_bytes::PacketBytes;

#[derive(Default, semio_framework_value::RetireOwned)]
struct TextState {
    bytes: PacketBytes<4096>,
    offset: usize,
    finish_credit: bool,
    taken: bool,
}

#[derive(Default)]
pub struct ChunkedText {
    state: Option<TextState>,
    retirement: RetainedCloneClose,
    closing: bool,
}

impl ChunkedText {
    pub fn take_step(&mut self, source: &str, output: &mut Option<String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || output.is_some() { return Err(ValueError::invariant("Clipboard identifier destination is invalid").into()); }
        if source.is_empty() || source.len() > 4096 { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard identifier exceeds capacity").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        if self.state.is_none() {
            if !admit_scan_turn(cx, "clipboard-id-state", std::mem::size_of::<Option<TextState>>())? { return Ok(false); }
            self.state = Some(TextState::default());
            return Ok(false);
        }
        let state = self.state.as_mut().expect("funded Clipboard identifier state");
        if state.taken { return Err(ValueError::invariant("Clipboard identifier was already transferred").into()); }
        if state.offset < source.len() { state.bytes.append(source.as_bytes(), &mut state.offset, cx)?; return Ok(false); }
        if !state.finish_credit {
            if !admit_scan_turn(cx, "clipboard-id-handoff", std::mem::size_of::<Option<String>>() + 2 * std::mem::size_of::<bool>())? { return Ok(false); }
            state.finish_credit = true; return Ok(false);
        }
        if let Some(text) = state.bytes.finish(cx)? {
            *output = Some(text);
            state.taken = true;
            state.finish_credit = false;
            return Ok(true);
        }
        Ok(false)
    }

    pub fn begin_close(&mut self) { self.closing = true; }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.retirement.next_owner_demands::<TextState>(self.state.is_some(), &None, body)
    }

    pub fn close_step(&mut self, _source: &str, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.state, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            } else { self.retirement.step_granted(body, effect) }
        })?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { InteractiveJobCloseStep::Pending { progress: step.progress() } })
    }

    pub fn terminal_is_empty(&self) -> bool { self.closing && self.state.is_none() && self.retirement.is_empty() }
}

impl Drop for ChunkedText {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.state.is_none() && self.retirement.is_empty(), "Clipboard identifier requires funded closure"); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};

    const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 512, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
    const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

    #[test]
    fn unicode_identifier_copies_across_turns_and_retires() {
        let source = "λ💠".repeat(400);
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(735), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut text = ChunkedText::default();
        let mut output = None;
        let mut turns = 0;
        for _ in 0..10000 {
            turns += 1;
            if caller.turn(GRANT, |cx| text.take_step(&source, &mut output, cx)).unwrap() { break; }
        }
        assert!(turns > 2);
        assert_eq!(output.as_deref(), Some(source.as_str()));
        text.begin_close();
        for _ in 0..10000 { if text.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| text.close_step(&source, cx)).unwrap(); }
        assert!(text.terminal_is_empty());
        let mut output = ControlledRetirement::retain(output.unwrap());
        for _ in 0..10000 {
            if output.terminal_is_empty() { break; }
            caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, output.next_demand(body)?, |effect| output.step(body, effect))?; Ok(()) }).unwrap();
        }
        assert!(output.terminal_is_empty());
        caller.retire(STOCK);
    }

    #[test]
    fn partial_identifier_is_retired_after_cancellation() {
        let source = "α".repeat(1000);
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(736), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut text = ChunkedText::default();
        let mut output = None;
        for _ in 0..10000 {
            assert!(!caller.turn(GRANT, |cx| text.take_step(&source, &mut output, cx)).unwrap());
            if text.state.as_ref().is_some_and(|state| state.offset > 0) { break; }
        }
        assert!(text.state.as_ref().is_some_and(|state| state.offset > 0));
        text.begin_close();
        caller.cancel().cancel_now();
        for _ in 0..10000 { if text.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| text.close_step(&source, cx)).unwrap(); }
        assert!(text.terminal_is_empty());
        assert!(output.is_none());
        caller.retire(STOCK);
    }
}
