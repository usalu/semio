//! 🎯️ Source-bound custody of an original evaluation request and its non-owning pool reservation.

use crate::{NormLiveEditor, OriginalEvaluateRequest};
use semio_framework_action_bus::OriginalToolJobIdentity;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_s_plugin_norm_compliance::{CheckResult, NormEvaluationFamily};
use semio_s_plugin_norm_compliance::incremental_evaluation::{CandidatePoll, EvaluationSource, Handoff, PendingSelectedUnit, ReservationPoll, SelectionReservation};
use std::mem::{ManuallyDrop, size_of};

/// 🚦️ One bounded request or selected-unit metadata step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormSelectionStep { Pending, Ready, Finished, Unsupported, Superseded, Cancelled, Unknown }

/// 🫴️ The original producer stays in its slot unless its memo handoff succeeds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormHandoffStep { Busy, Refused, Accepted, Cancelled }

/// 🎒️ Owns the donated request until its exact selection returns and retirement completes.
pub struct NormEvaluationSelection {
    request: OriginalEvaluateRequest,
    loan: ManuallyDrop<Option<Option<Vec<String>>>>,
    reservation: ManuallyDrop<Option<SelectionReservation>>,
    pending: Option<PendingSelectedUnit>,
    source: Option<EvaluationSource>,
}

impl NormEvaluationSelection {
    /// 🌱️ Creates inline empty custody under the measured original Work construction.
    pub fn new(identity: OriginalToolJobIdentity) -> Self {
        Self { request: OriginalEvaluateRequest::new(identity), loan: ManuallyDrop::new(None), reservation: ManuallyDrop::new(None), pending: None, source: None }
    }

    /// 🫴️ Receives the exact command arguments through the host's original typed command loan.
    pub fn receive<A: NormLiveEditor>(&mut self, command: &mut A::Command, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.request.receive::<A>(command, cx)
    }

    pub fn reason(&self) -> Option<&str> { self.request.reason() }

    /// ✅️ Whether the exact next unit has already been qualified for its producer.
    pub fn has_pending_unit(&self) -> bool { self.pending.is_some() }

    /// 📏️ Bounds the next inline reservation or candidate metadata movement.
    pub fn metadata_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<SelectionReservation>>() + 2 * size_of::<Option<PendingSelectedUnit>>() + 2 * size_of::<Option<Option<Vec<String>>>>() + size_of::<Option<EvaluationSource>>(), depth: 1, ..Default::default() }
    }

    fn pay_demand(cx: &mut StepContext<'_>, demand: RetirementDemand, retirement: bool) -> Result<bool, OriginalTurnFailure> {
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        if retirement {
            if cx.retirement_should_yield() || !cx.charge_retirement_retained_item(demand.copy_bytes, 0, 0)? { return Ok(false); }
        } else {
            if cx.should_yield() || cx.is_cancelled() || !cx.charge_work_unit() { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        }
        Ok(true)
    }

    fn pay(cx: &mut StepContext<'_>, retirement: bool) -> Result<bool, OriginalTurnFailure> { Self::pay_demand(cx, Self::metadata_demand(), retirement) }

    /// 📏️ Includes the original producer and displaced-result slot movements.
    pub fn handoff_demand<P>() -> Result<RetirementDemand, ValueError> {
        let mut demand = Self::metadata_demand();
        demand.copy_bytes = size_of::<Option<P>>().checked_mul(2).and_then(|bytes| demand.copy_bytes.checked_add(bytes)).and_then(|bytes| bytes.checked_add(2 * size_of::<Option<Vec<CheckResult>>>())).ok_or_else(|| ValueError::invariant("evaluation handoff header quote overflow"))?;
        Ok(demand)
    }

    /// 🧭️ Borrows the window key; all IDs and the session remain in their original owners.
    pub fn advance<F: NormEvaluationFamily>(&mut self, window: &str, source: EvaluationSource, expected: &str, current: &dyn Fn() -> bool, cx: &mut StepContext<'_>) -> Result<NormSelectionStep, OriginalTurnFailure> {
        self.request.validate(cx)?;
        if cx.is_cancelled() { return Ok(NormSelectionStep::Cancelled); }
        if self.source.is_some_and(|held| held != source) { return Ok(NormSelectionStep::Superseded); }
        if self.pending.is_some() { return Ok(NormSelectionStep::Ready); }
        if self.reservation.is_none() {
            if !self.request.selection_is_out() {
                if !self.request.take_selection(&mut self.loan, cx)? { return Ok(NormSelectionStep::Pending); }
                return Ok(NormSelectionStep::Pending);
            }
            if !Self::pay(cx, false)? { return Ok(NormSelectionStep::Pending); }
            let selected = self.loan.take().ok_or_else(|| ValueError::invariant("evaluation selection loan is absent"))?;
            match F::reserve_window(window, source, selected, current) {
                Ok(reservation) => { *self.reservation = Some(reservation); self.source = Some(source); }
                Err((reason, selected)) => {
                    *self.loan = Some(selected);
                    return Ok(match reason { ReservationPoll::Busy | ReservationPoll::Pending => NormSelectionStep::Pending, ReservationPoll::Superseded => NormSelectionStep::Superseded, ReservationPoll::Cancelled => NormSelectionStep::Cancelled, ReservationPoll::Unknown => NormSelectionStep::Unknown, ReservationPoll::Ready => NormSelectionStep::Pending });
                }
            }
            return Ok(NormSelectionStep::Pending);
        }
        if !Self::pay(cx, false)? { return Ok(NormSelectionStep::Pending); }
        let reservation = self.reservation.as_mut().expect("evaluation reservation");
        Ok(match F::candidate_window(window, reservation, expected, false, current) {
            CandidatePoll::Busy | CandidatePoll::Pending => NormSelectionStep::Pending,
            CandidatePoll::Ready(pending) => { self.pending = Some(pending); NormSelectionStep::Ready }
            CandidatePoll::Finished => NormSelectionStep::Finished,
            CandidatePoll::Unsupported => NormSelectionStep::Unsupported,
            CandidatePoll::Superseded => NormSelectionStep::Superseded,
            CandidatePoll::Cancelled => NormSelectionStep::Cancelled,
            CandidatePoll::Unknown => NormSelectionStep::Unknown,
        })
    }

    /// 🫴️ Transfers only a trusted Work's already paid typed producer; refusal returns it unchanged.
    pub fn handoff<F: NormEvaluationFamily, P>(&mut self, window: &str, producer: &mut Option<P>, displaced: &mut Option<Vec<CheckResult>>, current: &dyn Fn() -> bool, transfer: impl FnOnce(P) -> Result<Vec<CheckResult>, P>, cx: &mut StepContext<'_>) -> Result<NormHandoffStep, OriginalTurnFailure> {
        self.request.validate(cx)?;
        if producer.is_none() || displaced.is_some() { return Err(ValueError::invariant("evaluation handoff requires its original producer and empty displaced slot").into()); }
        if cx.is_cancelled() { return Ok(NormHandoffStep::Cancelled); }
        if self.pending.is_none() || self.reservation.is_none() { return Ok(NormHandoffStep::Refused); }
        if !Self::pay_demand(cx, Self::handoff_demand::<P>()?, false)? { return Ok(NormHandoffStep::Busy); }
        let pending = self.pending.as_ref().expect("pending selected unit");
        let reservation = self.reservation.as_mut().expect("evaluation reservation");
        let original = producer.take().expect("validated original producer");
        Ok(match F::handoff_window(window, reservation, pending, original, false, current, transfer) {
            Handoff::Busy(original) => { *producer = Some(original); NormHandoffStep::Busy }
            Handoff::Refused(original) => { *producer = Some(original); NormHandoffStep::Refused }
            Handoff::Accepted(previous) => { *displaced = Some(previous); self.pending = None; NormHandoffStep::Accepted }
        })
    }

    /// 📏️ Quotes the next inline selection return or original request retirement.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.pending.is_some() || self.reservation.is_some() || self.request.selection_is_out() { Ok(Self::metadata_demand()) } else { self.request.close_demand(body) }
    }

    /// ♻️ Returns the exact loan, then retires the donated arguments even after cancellation.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.request.validate(cx)?;
        if self.pending.is_some() {
            if Self::pay(cx, true)? { self.pending = None; }
            return Ok(false);
        }
        if self.reservation.is_some() {
            if Self::pay(cx, true)? { *self.loan = Some(self.reservation.take().expect("evaluation reservation").close()); }
            return Ok(false);
        }
        if self.request.selection_is_out() {
            self.request.return_selection(&mut self.loan, cx)?;
            return Ok(false);
        }
        if !self.request.terminal_is_empty() { self.request.close_step(cx)?; }
        Ok(self.terminal_is_empty())
    }

    pub fn terminal_is_empty(&self) -> bool { self.pending.is_none() && self.reservation.is_none() && self.loan.is_none() && self.request.terminal_is_empty() }
}

impl Drop for NormEvaluationSelection {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "evaluation selection requires controlled close");
    }
}
