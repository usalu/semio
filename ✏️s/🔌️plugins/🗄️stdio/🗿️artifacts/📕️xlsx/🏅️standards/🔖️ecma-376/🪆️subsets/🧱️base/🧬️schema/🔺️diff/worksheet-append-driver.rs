//! 🧭 Drives original workbook discovery and worksheet append preflight under one Store lease.

use super::worksheet_append_inert::RetainedRosterScan;
use super::{RetainedWorksheetAppendPreflight, RetainedWorksheetAppendProof, WorksheetAppendLane, WorksheetAppendProjection, XlsxDiff};
use crate::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError,
    retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits},
};
use semio_s_artifact_stdio_xlsx_base_workbook_selection::workbook_source::{StoreWorkbookSource, WorkbookSourceStep};
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);

#[derive(Clone, Copy, PartialEq, Eq)]
struct Source {
    original: Identity,
    diff: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
}

#[derive(Default, PartialEq, Eq)]
enum Stage {
    #[default]
    Initial,
    Locate,
    Roster,
    Verify,
    Retire,
}

/// 🗝 Finds and verifies the main workbook part before issuing structural append authority.
#[derive(Default)]
pub struct WorksheetAppendSourcePreflight {
    stage: Stage,
    source: Option<Source>,
    workbook: Option<StoreWorkbookSource>,
    roster: RetainedRosterScan,
    preflight: Option<RetainedWorksheetAppendPreflight>,
}

impl WorksheetAppendSourcePreflight {
    /// 📏 Quotes bounded discovery or proof work under the caller’s allowance.
    pub fn quote(&self, original: RetainedCloneRef<'_, XlsxSnapshot>, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.source.is_some_and(|source| source.original != original.reference_identity()) { return Err(changed()); }
        if maximum < 2 { return Ok(idle()); }
        let allowed = maximum - 1;
        let (demand, work, extra) = match self.stage {
            Stage::Initial => (StoreWorkbookSource::birth_demand(), 1, size_of::<Option<Source>>()),
            Stage::Locate => {
                let (demand, work) = self.workbook.as_ref().ok_or_else(changed)?.quote(original, allowed)?;
                (demand, work, 0)
            }
            Stage::Roster => {
                let (demand, work) = self.roster.quote(allowed)?;
                (demand, work, 0)
            }
            Stage::Verify => {
                let (mut projection, work) = StoreWorkbookSource::projection_quote::<XlsxSnapshot>()?;
                let Ok(work_size) = usize::try_from(work) else { return Err(changed()); };
                let Some(proof_work) = allowed.checked_sub(work_size).filter(|work| *work != 0) else { return Ok(idle()); };
                let (proof, units) = self.preflight.as_ref().map_or_else(
                    || (RetainedWorksheetAppendPreflight::birth_demand(), 1),
                    |owner| owner.quote(proof_work),
                );
                if units == 0 { return Ok(idle()); }
                projection.copy_bytes = projection.copy_bytes.checked_add(proof.copy_bytes).ok_or_else(changed)?;
                projection.depth = projection.depth.max(proof.depth);
                (projection, work.checked_add(units).ok_or_else(changed)?, 0)
            }
            Stage::Retire => return Ok(idle()),
        };
        if work == 0 { return Ok(idle()); }
        Ok((with_bytes(demand, size_of::<Stage>() + extra)?, work.checked_add(1).ok_or_else(changed)?))
    }

    /// ⏭ Pays for one source phase and returns a certificate once structural verification passes.
    pub fn advance(
        &mut self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        maximum: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<(Option<RetainedWorksheetAppendProof>, RetainedCloneProgress)> {
        let start = effect.performed_work();
        let result = (|| {
            let issuer = effect.work_source_turn().ok_or_else(changed)?.issuer();
            let source = Source { original: original.reference_identity(), diff: diff.reference_identity(), issuer };
            if self.source.is_some_and(|current| current != source) { return Err(changed()); }
            let (demand, work) = self.quote(original, maximum)?;
            if !admitted(effect, demand, work)? { return Ok((None, Default::default())); }
            if !effect.performed(1)? { return Ok((None, Default::default())); }
            let mut progress = RetainedCloneProgress { copied_bytes: size_of::<Stage>(), ..Default::default() };
            let mut certificate = None;
            let turn = match self.stage {
                Stage::Initial => {
                    let child = StoreWorkbookSource::receive(original, &mut self.workbook, effect).result
                        .and_then(|value| value.ok_or_else(changed));
                    if child.is_ok() {
                        self.source = Some(source);
                        self.stage = Stage::Locate;
                        progress.copied_bytes += size_of::<Option<Source>>();
                    }
                    child
                }
                Stage::Locate => self.workbook.as_mut().ok_or_else(changed)?.advance(original, maximum - 1, effect).result.map(|(step, child)| {
                    if step == WorkbookSourceStep::Ready { self.stage = Stage::Roster; }
                    child
                }),
                Stage::Roster => {
                    let workbook = self.workbook.as_ref().ok_or_else(changed)?;
                    self.roster.advance(original, workbook, maximum - 1, effect).map(|child| {
                        if self.roster.count().is_some() { self.stage = Stage::Verify; }
                        child
                    })
                }
                Stage::Verify => {
                    let (_, projection_work) = StoreWorkbookSource::projection_quote::<XlsxSnapshot>()?;
                    let projection = self.workbook.as_ref().ok_or_else(changed)?.project(original, effect).result
                        .and_then(|value| value.ok_or_else(changed));
                    projection.and_then(|(workbook, paid)| {
                        progress = progress.saturating_add(paid);
                        match self.preflight.as_mut() {
                            Some(preflight) => {
                                let remaining = work.checked_sub(projection_work + 1).ok_or_else(changed)?;
                                let scan = usize::try_from(remaining).map_err(|_| changed())?;
                                let (proof, child) = preflight.advance(original, diff, &workbook, scan, effect).result?;
                                if let Some(proof) = proof {
                                    if self.roster.count() != Some(proof.roster().sheet_count) {
                                        return Err(changed().with_retained_progress(child));
                                    }
                                    certificate = Some(proof);
                                }
                                Ok(child)
                            }
                            None => RetainedWorksheetAppendPreflight::receive(original, diff, &workbook, &mut self.preflight, effect).result
                                .and_then(|value| value.ok_or_else(changed)),
                        }
                    })
                }
                Stage::Retire => return Err(changed()),
            };
            let child = turn.map_err(|error| {
                    let captured = progress.saturating_add(error.retained_progress());
                    error.with_retained_progress(captured)
                })?;
            Ok((certificate, progress.saturating_add(child)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 👁 Lends a certified candidate field for a read-only demand callback.
    pub fn with_quote_lane<R>(
        &self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        proof: &RetainedWorksheetAppendProof, lane: WorksheetAppendLane,
        quote: impl for<'a> FnOnce(WorksheetAppendProjection<'a>) -> Result<R, ValueError>,
    ) -> Result<R, ValueError> {
        let workbook = self.certified_workbook(original, diff)?;
        workbook.with_quote_part(original, |part| proof.with_quote_lane(original, diff, &part, lane, quote))
    }

    /// 📏 Quotes reissuing the original workbook and one certified candidate field.
    pub fn lane_quote(
        &self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        proof: &RetainedWorksheetAppendProof, lane: WorksheetAppendLane,
    ) -> Result<(RetirementDemand, u64), ValueError> {
        self.with_quote_lane(original, diff, proof, lane, |_| {
            let (mut projection, work) = StoreWorkbookSource::projection_quote::<XlsxSnapshot>()?;
            let (child, child_work) = lane.quote()?;
            projection.copy_bytes = projection.copy_bytes.checked_add(child.copy_bytes).ok_or_else(changed)?;
            projection.depth = projection.depth.max(child.depth);
            Ok((projection, work.checked_add(child_work).ok_or_else(changed)?))
        })
    }

    /// 🧷 Pays both reissues without exposing or transferring the retained workbook locator.
    pub fn project_lane<'a>(
        &self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'a, XlsxDiff>,
        proof: &RetainedWorksheetAppendProof, lane: WorksheetAppendLane, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(WorksheetAppendProjection<'a>, RetainedCloneProgress)>> {
        let start = effect.performed_work();
        let result = (|| {
            if !self.issued_by(effect) { return Err(changed()); }
            let (demand, work) = self.lane_quote(original, diff, proof, lane)?;
            if !admitted(effect, demand, work)? { return Ok(None); }
            let workbook = self.certified_workbook(original, diff)?;
            let (part, selected) = workbook.project(original, effect).result?.ok_or_else(changed)?;
            let child = proof.project_lane(original, diff, &part, lane, effect).result
                .and_then(|value| value.ok_or_else(changed))
                .map_err(|error| {
                    let captured = selected.saturating_add(error.retained_progress());
                    error.with_retained_progress(captured)
                })?;
            Ok(Some((child.0, selected.saturating_add(child.1))))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    pub(super) fn issued_by(&self, effect: &RetainedAllocationEffect<'_>) -> bool {
        self.source.is_some_and(|source| effect.work_source_turn().map(|turn| turn.issuer()) == Some(source.issuer))
    }

    fn certified_workbook(
        &self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
    ) -> Result<&StoreWorkbookSource, ValueError> {
        let source = self.source.ok_or_else(changed)?;
        if self.stage != Stage::Verify || source.original != original.reference_identity() || source.diff != diff.reference_identity() {
            return Err(changed());
        }
        self.workbook.as_ref().ok_or_else(changed)
    }

    /// 📉 Quotes retirement of one live proof or original workbook locator.
    pub fn retire_quote(&self) -> Option<(RetirementDemand, u64)> {
        let mut demand = if self.preflight.is_some() {
            RetainedWorksheetAppendPreflight::retire_demand()
        } else if let Some(path) = self.roster.path_retire_demand() {
            path
        } else {
            self.workbook.as_ref()?.retire_demand()
        };
        demand.copy_bytes += size_of::<Stage>() + size_of::<Option<Source>>();
        Some((demand, 2))
    }

    /// ♻ Closes in reverse acquisition order, retaining the original issuer until the buffer is gone.
    pub fn retire(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start = effect.performed_work();
        let result = (|| {
            let Some((demand, work)) = self.retire_quote() else { return Ok(None); };
            let source = self.source.ok_or_else(changed)?;
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(source.issuer) { return Err(changed()); }
            if !admitted(effect, demand, work)? || !effect.performed(1)? { return Ok(None); }
            self.stage = Stage::Retire;
            let outer = RetainedCloneProgress { copied_bytes: size_of::<Stage>() + size_of::<Option<Source>>(), ..Default::default() };
            let result = if self.preflight.is_some() {
                RetainedWorksheetAppendPreflight::retire(&mut self.preflight, effect).result
            } else if let Some(path) = self.roster.path_retire_demand() {
                if !effect.performed(1)? { return Err(changed()); }
                Ok(Some(self.roster.retire_path(path)))
            } else {
                StoreWorkbookSource::retire(&mut self.workbook, effect).result
            };
            let child = result.and_then(|value| value.ok_or_else(changed))
                .map_err(|error| {
                    let captured = outer.saturating_add(error.retained_progress());
                    error.with_retained_progress(captured)
                })?;
            if self.workbook.is_none() { self.source = None; }
            Ok(Some(outer.saturating_add(child)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }
}

pub(super) fn idle() -> (RetirementDemand, u64) { (RetirementDemand::default(), 0) }

pub(super) fn with_bytes(mut demand: RetirementDemand, bytes: usize) -> Result<RetirementDemand, ValueError> {
    demand.copy_bytes = demand.copy_bytes.checked_add(bytes).ok_or_else(changed)?;
    demand.depth = demand.depth.max(1);
    Ok(demand)
}

pub(super) fn admitted(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(work != 0 && retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work)
}

pub(super) fn changed() -> ValueError { ValueError::invariant("worksheet append original-source driver changed") }
