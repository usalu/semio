//! 🧮 Proves that every worksheet in one original roster is free of formula and table work.

use super::{sheet_inert_gate::{DetachedWorksheetView, SheetInertCursor, SheetInertGate}, sheet_target::WorksheetTarget, workbook_source::WorkbookSource, OriginalWorksheetRead};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{OriginalSourceBinding, OriginalTurnFailure, StepContext, receive_original_retained_work};
use std::{mem::size_of, sync::atomic::{AtomicU64, Ordering}};

static GATE_ADMISSIONS: AtomicU64 = AtomicU64::new(1);
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct WorkbookGateIdentity(u64);

/// 🚦 Reports one funded roster observation or a terminal workbook decision.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkbookEligibilityStep {
    Waiting,
    #[default]
    Recorded,
    Eligible,
    Ineligible,
}

/// 🧾 Records the complete sheet count needed to qualify a structural append.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbookEligibilityDecision {
    Eligible { worksheets: usize },
    Ineligible,
}

#[derive(Clone, Copy, Debug, Default)]
struct Coverage {
    next: usize,
    step: WorkbookEligibilityStep,
}

impl Coverage {
    fn record(self, worksheet: usize, acknowledged: usize, eligible: bool) -> Result<Self, ValueError> {
        if self.step != WorkbookEligibilityStep::Recorded || worksheet != self.next || acknowledged != self.next {
            return Err(changed());
        }
        let next = self.next.checked_add(1).ok_or_else(changed)?;
        Ok(Self { next, step: if eligible { WorkbookEligibilityStep::Recorded } else { WorkbookEligibilityStep::Ineligible } })
    }

    fn seal(self, complete: bool, acknowledged: usize) -> Result<Self, ValueError> {
        if !complete || self.next == 0 || acknowledged != self.next || self.step != WorkbookEligibilityStep::Recorded {
            return Err(changed());
        }
        Ok(Self { step: WorkbookEligibilityStep::Eligible, ..self })
    }
}

/// 🔒 Holds sequential worksheet eligibility under a single original Store read.
pub struct WorkbookInertGate<'a> {
    read: &'a OriginalWorksheetRead,
    binding: OriginalSourceBinding,
    identity: WorkbookGateIdentity,
    coverage: Coverage,
    settled: bool,
    retired: bool,
}

impl Drop for WorkbookInertGate<'_> {
    fn drop(&mut self) {
        assert!(self.retired || std::thread::panicking(), "workbook eligibility requires original retirement");
    }
}

impl<'a> WorkbookInertGate<'a> {
    /// 📏 Quotes fixed storage for the workbook coverage receipt.
    pub fn birth_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>() + size_of::<bool>()) }

    /// 🎟 Admits coverage before the original roster acknowledges its first entry.
    pub fn receive(
        source: &WorkbookSource<'_>, read: &'a OriginalWorksheetRead, output: &mut Option<Self>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() { return Err(changed().into()); }
        let binding = OriginalSourceBinding::borrow(cx);
        let demand = Self::birth_demand();
        if !ready(cx, demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand);
            if !binding.matches(cx) { return Err(changed().with_retained_progress(mark)); }
            check_source(source, read, cx).map_err(|error| error.with_retained_progress(mark))?;
            if source.acknowledged(cx).map_err(|error| error.with_retained_progress(mark))? != 0 {
                return Err(changed().with_retained_progress(mark));
            }
            let id = GATE_ADMISSIONS.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1)).map_err(|_| changed().with_retained_progress(mark))?;
            *output = Some(Self { read, binding, identity: WorkbookGateIdentity(id), coverage: Coverage::default(), settled: false, retired: false });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(owner) = output.as_mut() { owner.settled = true; }
        Ok(output.is_some())
    }

    /// 📐 Quotes one fixed roster transition.
    pub fn demand() -> RetirementDemand { fixed(2 * size_of::<Coverage>() + size_of::<bool>()) }

    /// 📋 Accepts this held worksheet once, before its source advances the roster.
    pub fn record<'b>(
        &mut self, source: &WorkbookSource<'b>, gate: &SheetInertGate<'_, '_, 'b>, cx: &mut StepContext<'_>,
    ) -> Result<WorkbookEligibilityStep, OriginalTurnFailure> {
        self.record_checked(source, cx, |source, read, cx| {
            let item = gate.evidence_for_source(source, read, cx)?.ok_or_else(changed)?;
            Ok((item.sheet_index, item.eligible))
        })
    }

    /// 🧭 Accepts a movable scan under its exact retained worksheet target.
    pub fn record_cursor<'b>(
        &mut self, source: &WorkbookSource<'b>, target: &WorksheetTarget<'_, 'b>,
        cursor: &SheetInertCursor, cx: &mut StepContext<'_>,
    ) -> Result<WorkbookEligibilityStep, OriginalTurnFailure> {
        self.record_checked(source, cx, |source, read, cx| {
            let item = cursor.evidence_for_source(target, source, read, cx)?.ok_or_else(changed)?;
            Ok((item.sheet_index, item.eligible))
        })
    }

    /// 🧳 Accepts a worksheet scan whose parent parked the target and path independently.
    pub fn record_detached<'b>(
        &mut self, view: DetachedWorksheetView<'_, 'b>, cursor: &SheetInertCursor, cx: &mut StepContext<'_>,
    ) -> Result<WorkbookEligibilityStep, OriginalTurnFailure> {
        self.record_checked(view.source(), cx, |_, read, cx| {
            let item = cursor.evidence_detached(view, read, cx)?.ok_or_else(changed)?;
            Ok((item.sheet_index, item.eligible))
        })
    }

    pub(super) fn record_detached_once<'b>(
        &mut self, view: DetachedWorksheetView<'_, 'b>, cursor: &SheetInertCursor, recorded: &mut Option<WorkbookGateIdentity>, cx: &mut StepContext<'_>,
    ) -> Result<WorkbookEligibilityStep, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        self.check_read(self.read, cx)?;
        if recorded.is_some() { return Err(changed().into()); }
        let mut demand = Self::demand(); demand.copy_bytes += 2 * size_of::<Option<WorkbookGateIdentity>>();
        if !ready(cx, demand)? { return Ok(WorkbookEligibilityStep::Waiting); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand);
            let source = view.source();
            check_source(source, self.read, cx).map_err(|error| error.with_retained_progress(mark))?;
            if recorded.is_some() { return Err(changed().with_retained_progress(mark)); }
            let item = cursor.evidence_detached(view, self.read, cx).map_err(|error| error.with_retained_progress(mark))?.ok_or_else(|| changed().with_retained_progress(mark))?;
            let (index, _, _) = source.entry(cx).map_err(|error| error.with_retained_progress(mark))?.ok_or_else(|| changed().with_retained_progress(mark))?;
            if item.sheet_index != index { return Err(changed().with_retained_progress(mark)); }
            let next = self.coverage.record(index, source.acknowledged(cx).map_err(|error| error.with_retained_progress(mark))?, item.eligible).map_err(|error| error.with_retained_progress(mark))?;
            self.settled = false; self.coverage = next; *recorded = Some(self.identity);
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(WorkbookEligibilityStep::Waiting); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        self.settled = true;
        Ok(if *recorded == Some(self.identity) { self.coverage.step } else { WorkbookEligibilityStep::Waiting })
    }

    pub(super) fn check_recorded(&self, receipt: WorkbookGateIdentity, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(), ValueError> {
        self.check_read(read, cx)?; if receipt != self.identity { return Err(changed()); } Ok(())
    }

    fn record_checked<'b>(
        &mut self, source: &WorkbookSource<'b>, cx: &mut StepContext<'_>,
        evidence: impl FnOnce(&WorkbookSource<'b>, &OriginalWorksheetRead, &StepContext<'_>) -> Result<(usize, bool), ValueError>,
    ) -> Result<WorkbookEligibilityStep, OriginalTurnFailure> {
        self.transition(source, cx, |coverage, read, source, cx| {
            let (worksheet, eligible) = evidence(source, read, cx)?;
            let (index, _, _) = source.entry(cx)?.ok_or_else(changed)?;
            if worksheet != index { return Err(changed()); }
            coverage.record(index, source.acknowledged(cx)?, eligible)
        })
    }

    pub(super) fn needs_acknowledgement(&self, source: &WorkbookSource<'_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<bool, ValueError> {
        self.check_read(read, cx)?; check_source(source, read, cx)?;
        let acknowledged = source.acknowledged(cx)?;
        if self.coverage.next == acknowledged { return Ok(false); }
        let (index, _, _) = source.entry(cx)?.ok_or_else(changed)?;
        if self.coverage.next == acknowledged.checked_add(1).ok_or_else(changed)? && index == acknowledged { return Ok(true); }
        Err(changed())
    }

    /// ✅ Issues workbook eligibility after every original worksheet has been acknowledged.
    pub fn seal(&mut self, source: &WorkbookSource<'_>, cx: &mut StepContext<'_>) -> Result<WorkbookEligibilityStep, OriginalTurnFailure> {
        self.transition(source, cx, |coverage, _, source, cx| {
            coverage.seal(source.is_complete(cx)?, source.acknowledged(cx)?)
        })
    }

    /// 🛡 Returns the decision under the exact original lease after the roster owner can retire.
    pub fn decision(&self, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<Option<WorkbookEligibilityDecision>, ValueError> {
        self.check_read(read, cx)?;
        Ok(match self.coverage.step {
            WorkbookEligibilityStep::Eligible => Some(WorkbookEligibilityDecision::Eligible { worksheets: self.coverage.next }),
            WorkbookEligibilityStep::Ineligible => Some(WorkbookEligibilityDecision::Ineligible),
            WorkbookEligibilityStep::Waiting | WorkbookEligibilityStep::Recorded => None,
        })
    }

    fn check_read(&self, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.settled || !self.binding.matches(cx) || !std::ptr::eq(read, self.read) || !read.current() {
            return Err(changed());
        }
        read.scratch_issuer(cx)?;
        Ok(())
    }

    fn transition<'b>(
        &mut self, source: &WorkbookSource<'b>, cx: &mut StepContext<'_>,
        update: impl FnOnce(Coverage, &OriginalWorksheetRead, &WorkbookSource<'b>, &StepContext<'_>) -> Result<Coverage, ValueError>,
    ) -> Result<WorkbookEligibilityStep, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        self.check_read(self.read, cx)?;
        let demand = Self::demand();
        if !ready(cx, demand)? { return Ok(WorkbookEligibilityStep::Waiting); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand);
            check_source(source, self.read, cx).map_err(|error| error.with_retained_progress(mark))?;
            let next = update(self.coverage, self.read, source, cx).map_err(|error| error.with_retained_progress(mark))?;
            self.settled = false;
            self.coverage = next;
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(WorkbookEligibilityStep::Waiting); };
        let funded = work != 0;
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        self.settled = true;
        Ok(if funded { self.coverage.step } else { WorkbookEligibilityStep::Waiting })
    }

    /// ♻ Releases the fixed receipt under the original issuer, even after source staleness.
    pub fn close(output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(owner) = output.as_ref() else { return Ok(true); };
        if !cx.original_retirement_active() || !owner.binding.matches(cx) { return Err(changed().into()); }
        owner.read.scratch_issuer(cx)?;
        let demand = Self::birth_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            output.as_mut().expect("workbook receipt checked").retired = true;
            *output = None;
            Ok(RetainedCloneStep::Complete(progress(demand)))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_none())
    }
}

fn check_source(source: &WorkbookSource<'_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(), ValueError> {
    if !read.current() || !source.matches_read(read, cx)? { return Err(changed()); }
    read.scratch_issuer(cx)?;
    Ok(())
}

fn ready(cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<bool, OriginalTurnFailure> {
    if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
    cx.admit_supply(demand)?;
    Ok(cx.admit_work_step(demand)?)
}

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn changed() -> ValueError { ValueError::invariant("workbook eligibility source or worksheet coverage changed") }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workbook_eligibility_requires_exact_roster_coverage() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️tests/workbook-inert-gate.json")).unwrap();
        for case in cases {
            let formula = case["formula"].as_u64();
            let worksheets = case["sheets"].as_array().unwrap().len();
            let mut proof = Ok(Coverage::default());
            for (acknowledged, index) in case["observed"].as_array().unwrap().iter().enumerate() {
                let index = index.as_u64().unwrap();
                let count = case["acknowledged"].get(acknowledged).and_then(serde_json::Value::as_u64)
                    .map_or(acknowledged, |count| count as usize);
                proof = proof.and_then(|scope| scope.record(index as usize, count, Some(index) != formula));
                if !matches!(&proof, Ok(scope) if scope.step == WorkbookEligibilityStep::Recorded) { break; }
            }
            if matches!(&proof, Ok(scope) if scope.step == WorkbookEligibilityStep::Recorded) {
                proof = proof.and_then(|scope| scope.seal(case["closed"].as_bool().unwrap_or(false), worksheets));
            }
            let actual = match proof {
                Ok(scope) if scope.step == WorkbookEligibilityStep::Eligible => "eligible",
                Ok(scope) if scope.step == WorkbookEligibilityStep::Ineligible => "ineligible",
                _ => "refused",
            };
            assert_eq!(case["expected"].as_str(), Some(actual), "{}", case["name"]);
        }
    }
}
