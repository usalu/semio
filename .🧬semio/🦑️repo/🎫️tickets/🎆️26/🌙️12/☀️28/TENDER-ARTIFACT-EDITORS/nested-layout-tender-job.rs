//! 🧪️ Real Layout parent and nested Tender receiver under one original headless Source.
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use semio_framework_job::{Generation, InteractiveStage, Operation, OperationId, OriginalJobDecodeOwner, OriginalTurnFailure, RevisionId, StepContext};
use semio_framework_job_headless::{HeadlessSite, ResidentNativeCaller};
use semio_framework_job_native_decode::OriginalNativeDecodePolicy;
use semio_framework_pack_json::{ArtifactCanonicalJsonTree, JsonReadLimits};
use semio_framework_pack_json_output_receiving::{OriginalJsonOutputClose, OriginalJsonOutputOutcome, OriginalJsonOutputSource};
use semio_framework_value::{retained_clone::RetainedCloneRef, retirement::controlled::ControlledRetirement, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_plugin::natural_json::{NaturalJsonAdvance, NaturalJsonOwner, NaturalJsonValidation};
use semio_s_artifact_layout_layout_model::{snapshot::LayoutSnapshot, validation::retained::natural_json::LayoutGraphValidation};
use semio_tendering::Tender;

struct NestedValidation {
    graph: LayoutGraphValidation,
    child: OriginalJsonOutputSource<Tender>,
    receipt: Option<ControlledRetirement<OriginalJsonOutputOutcome>>,
    value: Option<Tender>,
    retiring: Option<ControlledRetirement<Tender>>,
    expected: Tender,
    phase: u8,
    state: Arc<AtomicUsize>,
    closing: bool,
}
impl NestedValidation {
    fn new(expected: Tender, state: Arc<AtomicUsize>) -> Self {
        Self { graph: LayoutGraphValidation::default(), child: OriginalJsonOutputSource::new(OriginalNativeDecodePolicy { maximum_owned_bytes: 8 << 20 }, JsonReadLimits { maximum_bytes: 2 << 20, maximum_allocation_bytes: 8 << 20, maximum_depth: 128, maximum_items: 1_000_000 }), receipt: None, value: None, retiring: None, expected, phase: 0, state, closing: false }
    }
    fn pay_move(cx: &mut StepContext<'_>, bytes: usize) -> Result<bool, OriginalTurnFailure> {
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
        if cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?; cx.consume_fuel(1); Ok(true)
    }
    fn child_close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(receipt) = self.receipt.as_mut() {
            if receipt.terminal_is_empty() {
                if Self::pay_move(cx, std::mem::size_of::<Option<ControlledRetirement<OriginalJsonOutputOutcome>>>())? { self.receipt = None; }
            } else if let Some(reply) = self.child.close_owned_step(receipt, cx)? {
                assert!(reply.receiving_refusal.is_none()); reply.value?;
            }
            return Ok(false);
        }
        if self.value.is_some() && self.retiring.is_none() {
            if Self::pay_move(cx, std::mem::size_of::<Option<Tender>>() + std::mem::size_of::<Option<ControlledRetirement<Tender>>>())? {
                self.retiring = Some(ControlledRetirement::new(self.value.take().unwrap()).unwrap_or_else(|_| panic!("nested Tender retirement admission")));
            }
            return Ok(false);
        }
        if let Some(owner) = self.retiring.as_mut() {
            if owner.terminal_is_empty() {
                if Self::pay_move(cx, std::mem::size_of::<Option<ControlledRetirement<Tender>>>())? { self.retiring = None; }
            } else if let Some(reply) = self.child.close_owned_step(owner, cx)? {
                assert!(reply.receiving_refusal.is_none()); reply.value?;
            }
            return Ok(false);
        }
        if !self.child.terminal_is_empty() {
            if let OriginalJsonOutputClose::Producer(Some(reply)) = self.child.close_step(cx)? {
                assert!(reply.receiving_refusal.is_none()); reply.value?;
            }
            return Ok(false);
        }
        self.state.store(3, Ordering::SeqCst);
        Ok(true)
    }
}
impl NaturalJsonValidation<LayoutSnapshot> for NestedValidation {
    fn next_work_demand(&self, value: RetainedCloneRef<'_, LayoutSnapshot>) -> Result<Option<RetirementDemand>, ValueError> {
        if self.phase == 0 { self.graph.next_work_demand(value) }
        else if self.phase == 1 { self.graph.close_demand(0).map(Some) }
        else if self.phase == 3 { self.close_demand(0).map(Some) }
        else { Ok(None) }
    }
    fn advance(&mut self, layout: RetainedCloneRef<'_, LayoutSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.phase == 0 {
            if self.graph.advance(layout, cx)? { self.graph.begin_close(); self.phase = 1; }
            return Ok(false);
        }
        if self.phase == 1 {
            if self.graph.close_step(cx)? { self.phase = 2; }
            return Ok(false);
        }
        if self.phase == 3 { let done = self.child_close(cx)?; if !done { self.state.store(2, Ordering::SeqCst); } return Ok(done); }
        if let Some(receipt) = self.receipt.as_mut() {
            if receipt.terminal_is_empty() {
                if Self::pay_move(cx, std::mem::size_of::<Option<ControlledRetirement<OriginalJsonOutputOutcome>>>())? { self.receipt = None; }
            } else if let Some(reply) = self.child.close_owned_step(receipt, cx)? { assert!(reply.receiving_refusal.is_none()); reply.value?; }
            return Ok(false);
        }
        if self.value.is_some() {
            assert_eq!(self.value.as_ref(), Some(&self.expected));
            self.phase = 3; return Ok(false);
        }
        if cx.fuel_remaining() < 4 || cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        cx.consume_fuel(4);
        let field = layout.try_project(0, |snapshot| snapshot.data_fields.as_ref().and_then(|d| d.text_value(0)).ok_or_else(|| ValueError::invariant("fixture text missing")))?;
        assert_eq!(layout.get().data_fields.as_ref().unwrap().entries[0].question_id, "s.tender.tendering");
        let receiver_started = self.child.receiver().is_some();
        let reply = if self.child.ready() { self.child.take_step(&mut self.value, cx)? } else { self.child.receive_step(field.get().as_bytes(), cx)? };
        if receiver_started { self.state.store(1, Ordering::SeqCst); }
        if let Some(reply) = reply {
            assert!(reply.receiving_refusal.is_none());
            reply.value.as_ref().unwrap();
            self.receipt = Some(ControlledRetirement::retain(reply));
        }
        Ok(false)
    }
    fn begin_close(&mut self) { self.closing = true; self.graph.begin_close(); }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.child_close(cx)? { return Ok(false); }
        if !self.graph.terminal_is_empty() { self.graph.close_step(cx)?; return Ok(false); }
        Ok(true)
    }
    fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(receipt) = self.receipt.as_ref().filter(|v| !v.terminal_is_empty()) { return self.child.close_owned_demands(receipt, body); }
        if let Some(owner) = self.retiring.as_ref().filter(|v| !v.terminal_is_empty()) { return self.child.close_owned_demands(owner, body); }
        if !self.child.terminal_is_empty() { return self.child.close_demands(body); }
        self.graph.close_demand(body)
    }
    fn terminal_is_empty(&self) -> bool { self.closing && self.graph.terminal_is_empty() && self.child.terminal_is_empty() && self.receipt.is_none() && self.value.is_none() && self.retiring.is_none() }
}

fn now() -> Option<u64> { Some(1) }
#[derive(Clone, Copy)] enum Cut { Success, Nested, Close }
fn run(cut: Cut) {
    let bytes = include_bytes!("🗑️generated/layout-en.json");
    let json: serde_json::Value = serde_json::from_slice(bytes).unwrap();
    let expected: Tender = serde_json::from_str(json["dataFields"]["entries"][0]["value"]["value"].as_str().unwrap()).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 128 };
    let site = HeadlessSite { site: "nested-layout-tender", label: "nested-layout-tender", stage: InteractiveStage::InteractiveStep, fuel_per_step: 65536, step_budget_us: 1_000_000, retained_stock: stock, lifetime_fuel: 100_000_000, lifetime_budget_us: 100_000_000 };
    let mut caller = ResidentNativeCaller::new(Operation::new(OperationId(1019), RevisionId(0), Generation(1), 17), now, site).unwrap();
    for i in 0..100 { if caller.admit_step().unwrap() { break } assert!(i < 99) }
    let mut decoder = OriginalJobDecodeOwner::empty();
    for i in 0..10_000 { if caller.turn(|cx| decoder.admit_step(cx)).unwrap() { break } assert!(i < 9999) }
    assert!(decoder.source_loan_admitted());
    let state = Arc::new(AtomicUsize::new(0));
    let validation = NestedValidation::new(expected, state.clone());
    let mut owner = NaturalJsonOwner::with_owned_bytes_and_budget(bytes.to_vec(), 2 << 20, 64 << 20, |v: &LayoutSnapshot| v as &dyn ArtifactCanonicalJsonTree, validation);
    caller.turn(|cx| { cx.admit_supply(NaturalJsonOwner::<LayoutSnapshot, NestedValidation>::original_binding_demand())?; assert!(owner.bind_original_source(cx)?); Ok(()) }).unwrap();
    let mut stopped = false;
    for at in 0..500_000 {
        let phase = state.load(Ordering::SeqCst);
        if (matches!(cut, Cut::Nested) && phase == 1 && at > 10) || (matches!(cut, Cut::Close) && phase == 2) { caller.cancel().unwrap(); stopped = true; break; }
        if owner.output().is_some() { break; }
        let turn = caller.turn_with_decoder(&mut decoder, |cx| {
            owner.check_original_source(cx)?;
            if let Some(demand) = owner.next_work_demand()? { cx.admit_supply(demand)?; if !cx.retained_work_can_enter(demand) { return Ok(NaturalJsonAdvance::Yield) } }
            owner.advance_measured(cx)
        }).unwrap();
        match turn { NaturalJsonAdvance::Yield | NaturalJsonAdvance::Progress(_) | NaturalJsonAdvance::Ready(_) => {} }
        assert!(at < 499_999, "parent receive stalled");
    }
    if matches!(cut, Cut::Success) { assert_eq!(state.load(Ordering::SeqCst), 3); assert!(owner.output().is_some()); }
    else { assert!(stopped && owner.output().is_none()); }
    owner.begin_close();
    for at in 0..500_000 {
        if owner.terminal_is_empty() { break; }
        caller.retirement_turn_with_decoder(&mut decoder, |cx| owner.close_measured(cx).map(|_| ())).unwrap();
        assert!(at < 499_999, "parent close stalled");
    }
    assert!(owner.terminal_is_empty());
    assert_eq!(state.load(Ordering::SeqCst), 3);
    for at in 0..100_000 { if caller.close_decoder_step(&mut decoder).unwrap() { break } assert!(at < 99_999) }
    assert!(decoder.terminal_is_empty());
    for at in 0..100_000 { if caller.close_step().unwrap() { break } assert!(at < 99_999) }
    assert!(caller.terminal_is_empty());
}
#[test] fn actual_layout_and_nested_tender_share_original_job() { run(Cut::Success); }
#[test] fn cancellation_during_nested_receive_closes_child_first() { run(Cut::Nested); }
#[test] fn cancellation_during_nested_close_is_sticky() { run(Cut::Close); }
