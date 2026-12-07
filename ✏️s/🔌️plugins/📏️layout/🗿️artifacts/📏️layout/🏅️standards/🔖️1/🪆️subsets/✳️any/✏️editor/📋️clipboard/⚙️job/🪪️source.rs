//! 🪪️ Original byte-source admission for the retained Clipboard JSON receiver.
use semio_framework_job::{OriginalTurnFailure, StepContext, close_original_effect_step, receive_original_retained_work};
use semio_framework_pack_json::retained_alias;
use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, retained_clone::{RetainedCloneClose, RetainedCloneSource, RetainedCloneSourceAdmission, RetainedOwnedProjection}};
use semio_s_artifact_layout_layout_clipboard_core::admit_scan_turn;

type Admission = RetainedCloneSourceAdmission<Vec<u8>, Vec<u8>>;

/// 📦️ Retains the exact moved Paste bytes until the receiver returns its borrowed projection.
#[derive(Default)]
pub struct PasteWire {
    admission: Option<Admission>,
    source: Option<RetainedCloneSource<Vec<u8>>>,
    returned: Option<(Vec<u8>, ())>,
    retirement: RetainedCloneClose,
    alias_sent: bool,
    alias_credit: bool,
    closing: bool,
}

impl PasteWire {
    /// 🧷️ Admits the original bytes and publishes one owning projection without copying their content.
    pub fn step(&mut self, input: &mut Option<Vec<u8>>, output: &mut Option<RetainedOwnedProjection<Vec<u8>>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || self.alias_sent || output.is_some() { return Err(ValueError::invariant("Clipboard Paste wire destination is invalid").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        if self.admission.is_none() && self.source.is_none() {
            if input.is_none() { return Err(ValueError::invariant("Clipboard Paste wire input is absent").into()); }
            let bytes = std::mem::size_of::<Option<Admission>>() + std::mem::size_of::<Option<Vec<u8>>>();
            if !admit_scan_turn(cx, "clipboard-paste-source", bytes)? { return Ok(false); }
            self.admission = Some(RetainedCloneSource::admission_owned(input.take().expect("original Paste bytes"), ()));
            return Ok(false);
        }
        if let Some(admission) = self.admission.as_mut() {
            if admission.terminal_is_empty() {
                if !admit_scan_turn(cx, "clipboard-paste-source-admitted", std::mem::size_of::<Option<Admission>>())? { return Ok(false); }
                self.admission = None;
                return Ok(false);
            }
            let grant = cx.retained_grant();
            let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| match admission.phase() {
                "projectionStart" => admission.project_owned(effect),
                "ready" => admission.take_output(&mut self.source, effect),
                _ => admission.advance(effect),
            })? else { return Ok(false) };
            receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?;
            return Ok(false);
        }
        if !self.alias_credit {
            if !admit_scan_turn(cx, "clipboard-paste-projection", 2 * std::mem::size_of::<bool>())? { return Ok(false); }
            self.alias_credit = true; return Ok(false);
        }
        let source = self.source.as_ref().ok_or_else(|| ValueError::invariant("Clipboard Paste source was lost"))?.try_borrow()?;
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
            let Some((projection, receipt)) = retained_alias(source, effect)? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
            *output = Some(projection);
            self.alias_sent = true; self.alias_credit = false;
            Ok(RetainedCloneStep::Complete(receipt))
        })? else { return Ok(false) };
        receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work })?;
        Ok(self.alias_sent)
    }

    /// ♻️ Requests return and retirement after the receiver closes its projection.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 📏️ Quotes the next original source or returned-byte retirement.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(admission) = &self.admission {
            return if admission.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<Admission>>(), depth: 1, ..Default::default() }) } else if admission.phase() == "ready" { Ok(admission.take_output_demand()) } else { admission.next_return_demand() };
        }
        if let Some(source) = &self.source {
            return if source.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<RetainedCloneSource<Vec<u8>>>>(), depth: 1, ..Default::default() }) } else { source.next_close_demand(body) };
        }
        self.retirement.next_owner_demands::<(Vec<u8>, ())>(self.returned.is_some(), &None, body)
    }

    /// 🧹️ Retires one source frontier without abandoning an interrupted admission.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.closing { return Err(ValueError::invariant("Clipboard Paste source is not closing").into()); }
        let body = cx.retained_grant().maximum_copy_bytes;
        if let Some(admission) = &mut self.admission {
            if !admission.terminal_is_empty() {
                if admission.phase() == "ready" {
                    let demand = admission.take_output_demand();
                    close_original_effect_step(cx, demand, |effect| RetainedWorkPoll::Complete(admission.take_output(&mut self.source, effect)))?;
                } else {
                    let demand = admission.next_return_demand()?;
                    close_original_effect_step(cx, demand, |effect| RetainedWorkPoll::Complete(admission.return_inputs(&mut self.returned, effect)))?;
                }
                return Ok(false);
            }
            let grant = cx.retained_grant();
            let bytes = std::mem::size_of::<Option<Admission>>();
            if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
            cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.admission = None; return Ok(false);
        }
        if let Some(source) = &mut self.source {
            if !source.terminal_is_empty() {
                close_original_effect_step(cx, source.next_close_demand(body)?, |effect| source.close_step(body, effect))?;
                return Ok(false);
            }
            let grant = cx.retained_grant();
            let bytes = std::mem::size_of::<Option<RetainedCloneSource<Vec<u8>>>>();
            if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
            cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.source = None; return Ok(false);
        }
        let demand = self.close_demand(body)?;
        close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.returned, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            } else { self.retirement.step_granted(body, effect) }
        })?;
        Ok(self.terminal_is_empty())
    }

    /// ✅️ No source, returned input or retirement action remains.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.admission.is_none() && self.source.is_none() && self.returned.is_none() && self.retirement.is_empty() }
}

impl Drop for PasteWire {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.admission.is_none() && self.source.is_none() && self.returned.is_none() && self.retirement.is_empty(), "Clipboard Paste source requires funded closure"); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;

    const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
    const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

    #[test]
    fn original_bytes_are_projected_and_closed_without_copying() {
        let mut input = Some(" { \"schema\": \"layout.clipboard.v1\" } ".as_bytes().to_vec());
        let address = input.as_ref().unwrap().as_ptr();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(739), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut wire = PasteWire::default();
        let mut projection = None;
        for _ in 0..10000 { if caller.turn(GRANT, |cx| wire.step(&mut input, &mut projection, cx)).unwrap() { break; } }
        assert!(input.is_none());
        let mut projection = projection.expect("original source projection");
        assert_eq!(projection.borrow().unwrap().get().as_ptr(), address);
        for _ in 0..10000 {
            if projection.terminal_is_empty() { break; }
            caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, projection.next_close_demand(body)?, |effect| projection.close_step(body, effect))?; Ok(()) }).unwrap();
        }
        assert!(projection.terminal_is_empty());
        wire.begin_close();
        for _ in 0..10000 { if wire.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| wire.close_step(cx)).unwrap(); }
        assert!(wire.terminal_is_empty()); caller.retire(STOCK);
    }

    #[test]
    fn cancellation_returns_and_retires_an_unpublished_source() {
        let mut input = Some(b"{}".to_vec());
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(740), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut wire = PasteWire::default();
        let mut projection = None;
        caller.turn(GRANT, |cx| wire.step(&mut input, &mut projection, cx)).unwrap();
        assert!(input.is_none());
        assert!(wire.admission.is_some());
        wire.begin_close(); caller.cancel().cancel_now();
        for _ in 0..10000 { if wire.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| wire.close_step(cx)).unwrap(); }
        assert!(wire.terminal_is_empty());
        assert!(projection.is_none()); caller.retire(STOCK);
    }
    #[test]
    fn cancellation_after_source_is_ready_retires_the_published_owner() {
        let mut input = Some(b"{}".to_vec());
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(745), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut wire = PasteWire::default();
        let mut projection = None;
        for _ in 0..10000 {
            caller.turn(GRANT, |cx| wire.step(&mut input, &mut projection, cx)).unwrap();
            if wire.admission.as_ref().is_some_and(|admission| admission.phase() == "ready") { break; }
        }
        assert!(wire.admission.as_ref().is_some_and(|admission| admission.phase() == "ready"));
        assert!(projection.is_none());
        wire.begin_close(); caller.cancel().cancel_now();
        for _ in 0..10000 { if wire.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| wire.close_step(cx)).unwrap(); }
        assert!(wire.terminal_is_empty()); caller.retire(STOCK);
    }

    #[test]
    fn cancellation_during_source_birth_returns_the_original_input() {
        let mut input = Some(b"{}".to_vec());
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(746), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut wire = PasteWire::default();
        let mut projection = None;
        for _ in 0..10000 {
            caller.turn(GRANT, |cx| wire.step(&mut input, &mut projection, cx)).unwrap();
            if wire.admission.as_ref().is_some_and(|admission| admission.phase() == "lease") { break; }
        }
        assert!(wire.admission.as_ref().is_some_and(|admission| admission.phase() == "lease"));
        assert!(projection.is_none());
        wire.begin_close(); caller.cancel().cancel_now();
        for _ in 0..10000 { if wire.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| wire.close_step(cx)).unwrap(); }
        assert!(wire.terminal_is_empty()); caller.retire(STOCK);
    }

}
