//! 🧯️ Retains the complete native Clipboard decoder failure until paid retirement.
use semio_framework_job::{OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, native_decoding::NativeReceivingFailure, retained_clone::RetainedCloneClose};
use semio_s_artifact_layout_layout_clipboard_core::admit_scan_turn;

/// 🧳️ Holds a nested native receiving failure without flattening its independent owners.
#[derive(Default)]
pub struct NativeFailureSlot {
    failure: Option<NativeReceivingFailure>,
    retirement: RetainedCloneClose,
    closing: bool,
}

impl NativeFailureSlot {
    /// 📏️ Quotes capturing the original nested failure.
    pub fn capture_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<NativeReceivingFailure>>(), depth: 1, ..Default::default() } }

    /// 📥️ Transfers a complete original failure under a paid resident header.
    pub fn capture(&mut self, source: &mut Option<NativeReceivingFailure>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || self.failure.is_some() || source.is_none() { return Err(ValueError::invariant("Clipboard failure capture is invalid").into()); }
        let bytes = Self::capture_demand().copy_bytes;
        if !admit_scan_turn(cx, "clipboard-native-failure", bytes)? { return Ok(false); }
        self.failure = source.take();
        Ok(true)
    }

    /// 🛑 Takes a pending native failure even after cancellation, before retiring its owner.
    pub fn capture_on_close(&mut self, source: &mut Option<NativeReceivingFailure>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.closing || self.failure.is_some() || source.is_none() { return Err(ValueError::invariant("Clipboard failure close capture is invalid").into()); }
        let bytes = Self::capture_demand().copy_bytes;
        let grant = cx.retained_grant();
        if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        self.failure = source.take();
        Ok(true)
    }

    /// 🔎️ Borrows the exact nested failure while a separate typed fault is prepared.
    pub fn get(&self) -> Option<&NativeReceivingFailure> { self.failure.as_ref() }

    /// ♻️ Requests paid release of the original failure tree.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 📏️ Quotes the next failure retirement frontier.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.retirement.next_owner_demands::<NativeReceivingFailure>(self.failure.is_some(), &None, body)
    }

    /// 🧹️ Retires one failure frontier without discarding nested causes.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.closing { return Err(ValueError::invariant("Clipboard failure owner is not closing").into()); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.failure, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            } else { self.retirement.step_granted(body, effect) }
        })?;
        Ok(self.terminal_is_empty())
    }

    /// ✅️ No failure or active retirement action remains.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.failure.is_none() && self.retirement.is_empty() }
}

impl Drop for NativeFailureSlot {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.failure.is_none() && self.retirement.is_empty(), "Clipboard failure requires funded closure"); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{RetainedCloneGrant, ValueRefusalKind};

    const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
    const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

    #[test]
    fn original_native_failure_is_retained_and_paid_after_cancellation() {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(747), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut input = Some(NativeReceivingFailure::from(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid Clipboard packet")));
        let mut slot = NativeFailureSlot::default();
        for _ in 0..128 { if caller.turn(GRANT, |cx| slot.capture(&mut input, cx)).unwrap() { break; } }
        assert!(input.is_none());
        assert_eq!(slot.get().unwrap().primary().refusal().unwrap().message.as_ref(), "invalid Clipboard packet");
        slot.begin_close(); caller.cancel().cancel_now();
        for _ in 0..10000 { if slot.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| slot.close_step(cx)).unwrap(); }
        assert!(slot.terminal_is_empty()); caller.retire(STOCK);
    }
    #[test]
    fn cancellation_before_capture_preserves_and_retires_the_failure() {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(748), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut input = Some(NativeReceivingFailure::from(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid Clipboard packet")));
        let mut slot = NativeFailureSlot::default();
        slot.begin_close(); caller.cancel().cancel_now();
        for _ in 0..128 { if caller.retirement_turn(GRANT, |cx| slot.capture_on_close(&mut input, cx)).unwrap() { break; } }
        assert!(input.is_none());
        assert!(slot.get().is_some());
        for _ in 0..10000 { if slot.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| slot.close_step(cx)).unwrap(); }
        assert!(slot.terminal_is_empty()); caller.retire(STOCK);
    }

}
