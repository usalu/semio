//! 📬️ Original Paste argument-to-source ownership handoff.
use semio_framework_job::{OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_value::{DslValue, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, retained_clone::{RetainedCloneClose, RetainedOwnedProjection}};
use semio_s_artifact_layout_layout_clipboard_core::admit_scan_turn;
use crate::{factory::PacketFactory, failure::NativeFailureSlot, input::{PasteArgs, PasteInputError}, source::PasteWire};

/// 🧳️ Holds the validated original Paste bytes until the receiver takes their projection.
#[derive(Default)]
pub struct PastePipeline {
    args: PasteArgs,
    factory: PacketFactory,
    failure: NativeFailureSlot,
    bytes: Option<Vec<u8>>,
    wire: PasteWire,
    retirement: RetainedCloneClose,
    transition_credit: bool,
    wire_started: bool,
    closing: bool,
}

impl PastePipeline {
    /// 🧭 Advances the original arguments through validation and source projection.
    pub fn step<const MAX: usize>(&mut self, args: &mut DslValue, output: &mut Option<RetainedOwnedProjection<Vec<u8>>>, cx: &mut StepContext<'_>) -> Result<Result<bool, PasteInputError>, OriginalTurnFailure> {
        if self.closing { return Err(ValueError::invariant("Clipboard Paste pipeline is closing").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(Ok(false)); }
        if !self.factory.step(cx)? { return Ok(Ok(false)); }
        if !self.wire_started {
            if !self.transition_credit {
                if !admit_scan_turn(cx, "clipboard-paste-source-handoff", 2 * std::mem::size_of::<bool>())? { return Ok(Ok(false)); }
                self.transition_credit = true; return Ok(Ok(false));
            }
            return match self.args.step::<MAX>(args, &mut self.bytes, cx)? {
                Ok(true) => { self.wire_started = true; self.transition_credit = false; Ok(Ok(false)) },
                other => Ok(other),
            };
        }
        self.wire.step(&mut self.bytes, output, cx).map(Ok)
    }

    /// 🏭️ Borrows the funded typed packet factory for receiving.
    pub fn factory(&self) -> &PacketFactory { &self.factory }

    /// 🧯️ Borrows the retained native failure slot for decoder refusals.
    pub fn failure_mut(&mut self) -> &mut NativeFailureSlot { &mut self.failure }

    /// 📍 Returns the validated requested placement.
    pub fn placement(&self) -> Result<semio_framework::kernel::PastePlacement, ValueError> { self.args.placement() }

    /// ♻️ Requests paid cancellation after the receiver and its projection have closed or recovered.
    pub fn begin_close(&mut self) { self.closing = true; self.wire.begin_close(); self.failure.begin_close(); self.factory.begin_close(); }

    /// 📏️ Quotes the next wire or intermediate-byte retirement.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.failure.terminal_is_empty() { return self.failure.close_demand(body); }
        if !self.wire.terminal_is_empty() { return self.wire.close_demand(body); }
        if self.bytes.is_some() || !self.retirement.is_empty() { return self.retirement.next_owner_demands::<Vec<u8>>(self.bytes.is_some(), &None, body); }
        self.factory.close_demand(body)
    }

    /// 🧹️ Retires one frontier while preserving interrupted original bytes.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.closing { return Err(ValueError::invariant("Clipboard Paste pipeline is not closing").into()); }
        if !self.failure.terminal_is_empty() { self.failure.close_step(cx)?; return Ok(false); }
        if !self.wire.terminal_is_empty() { self.wire.close_step(cx)?; return Ok(false); }
        if self.bytes.is_none() && self.retirement.is_empty() { return self.factory.close_step(cx); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.bytes, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            } else { self.retirement.step_granted(body, effect) }
        })?;
        Ok(self.terminal_is_empty())
    }

    /// ✅️ No original Paste source or intermediate bytes remain.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.wire.terminal_is_empty() && self.bytes.is_none() && self.retirement.is_empty() && self.failure.terminal_is_empty() && self.factory.terminal_is_empty() }
}

impl Drop for PastePipeline {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.bytes.is_none() && self.retirement.is_empty(), "Clipboard Paste pipeline requires funded closure"); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;

    const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
    const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

    #[test]
    fn actual_arguments_preserve_original_bytes_through_source_projection() {
        let fragment = DslValue::object([
            ("schema".into(), DslValue::String("layout.clipboard.v1".into())),
            ("mediaType".into(), DslValue::object([("class".into(), DslValue::String("twoD".into())), ("form".into(), DslValue::String("design".into()))])),
            ("dslText".into(), DslValue::String("{ \"schema\": \"layout.clipboard.v1\" }".into())),
            ("sourceApp".into(), DslValue::String("layout".into())),
            ("label".into(), DslValue::String("one frame".into())),
        ]);
        let mut args = DslValue::object([("fragment".into(), fragment)]);
        let address = args.get("fragment").unwrap().get("dslText").unwrap().as_str().unwrap().as_ptr();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(741), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut pipeline = PastePipeline::default();
        let mut projection = None;
        for _ in 0..10000 {
            if caller.turn(GRANT, |cx| pipeline.step::<4096>(&mut args, &mut projection, cx)).unwrap().unwrap() { break; }
        }
        let mut projection = projection.expect("original Paste projection");
        assert_eq!(projection.borrow().unwrap().get().as_ptr(), address);
        for _ in 0..10000 {
            if projection.terminal_is_empty() { break; }
            caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, projection.next_close_demand(body)?, |effect| projection.close_step(body, effect))?; Ok(()) }).unwrap();
        }
        assert!(projection.terminal_is_empty());
        pipeline.begin_close();
        for _ in 0..10000 { if pipeline.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| pipeline.close_step(cx)).unwrap(); }
        assert!(pipeline.terminal_is_empty()); caller.retire(STOCK);
    }
    #[test]
    fn cancellation_between_argument_transfer_and_source_admission_retires_bytes() {
        let fragment = DslValue::object([
            ("schema".into(), DslValue::String("layout.clipboard.v1".into())),
            ("mediaType".into(), DslValue::object([("class".into(), DslValue::String("twoD".into())), ("form".into(), DslValue::String("design".into()))])),
            ("dslText".into(), DslValue::String("{}".into())),
            ("sourceApp".into(), DslValue::String("layout".into())),
            ("label".into(), DslValue::String("one frame".into())),
        ]);
        let mut args = DslValue::object([("fragment".into(), fragment)]);
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(742), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut pipeline = PastePipeline::default();
        let mut projection = None;
        for _ in 0..1000 {
            assert!(!caller.turn(GRANT, |cx| pipeline.step::<4096>(&mut args, &mut projection, cx)).unwrap().unwrap());
            if pipeline.bytes.is_some() { break; }
        }
        assert!(pipeline.bytes.is_some());
        assert!(projection.is_none());
        pipeline.begin_close(); caller.cancel().cancel_now();
        for _ in 0..10000 { if pipeline.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| pipeline.close_step(cx)).unwrap(); }
        assert!(pipeline.terminal_is_empty()); caller.retire(STOCK);
    }

    #[test]
    fn native_failure_is_retired_before_the_pipeline_finishes() {
        use semio_framework_value::{ValueRefusalKind, native_decoding::NativeReceivingFailure};
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(749), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut pipeline = PastePipeline::default();
        let mut failure = Some(NativeReceivingFailure::from(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid packet")));
        for _ in 0..128 { if caller.turn(GRANT, |cx| pipeline.failure_mut().capture(&mut failure, cx)).unwrap() { break; } }
        assert!(failure.is_none());
        pipeline.begin_close(); caller.cancel().cancel_now();
        for _ in 0..10000 { if pipeline.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| pipeline.close_step(cx)).unwrap(); }
        assert!(pipeline.terminal_is_empty()); caller.retire(STOCK);
    }

}
