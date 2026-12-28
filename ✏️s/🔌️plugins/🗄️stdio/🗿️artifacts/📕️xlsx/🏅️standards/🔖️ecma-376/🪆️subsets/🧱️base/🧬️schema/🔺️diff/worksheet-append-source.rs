//! 🔏 Retained structural authority for one worksheet append under a Store source turn.

use super::{WorksheetAppendRoster, WorksheetAppendStructuralCursor, WorksheetAppendStructuralProof, WorksheetInsertInventory, XlsxDiff};
use crate::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSnapshot, XlsxXmlPart};
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind,
    retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits},
};
use semio_s_artifact_stdio_xlsx_base_workbook_selection::workbook_source::WorkbookPart;
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);
const TURN_UNITS: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Scope {
    snapshot: Identity,
    diff: Identity,
    part: Identity,
    root: Identity,
    index: usize,
}

impl Scope {
    fn new(snapshot: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>, workbook: &WorkbookPart<'_, XlsxXmlPart>) -> Self {
        Self {
            snapshot: snapshot.reference_identity(),
            diff: diff.reference_identity(),
            part: workbook.part().reference_identity(),
            root: workbook.root().reference_identity(),
            index: workbook.index(),
        }
    }

    fn authenticate(snapshot: RetainedCloneRef<'_, XlsxSnapshot>, workbook: &WorkbookPart<'_, XlsxXmlPart>) -> Result<(), ValueError> {
        let part = snapshot.get().xml_parts.get(workbook.index()).ok_or_else(changed)?;
        let root = part.document.root.as_ref().ok_or_else(changed)?;
        if snapshot.source_identity() == workbook.part().source_identity()
            && snapshot.source_identity() == workbook.root().source_identity()
            && std::ptr::eq(part, workbook.part().get())
            && std::ptr::eq(root, workbook.root().get())
        {
            Ok(())
        } else {
            Err(changed())
        }
    }
}

/// 🧾 Certifies structural equivalence under the exact Store lease and issuer.
pub struct RetainedWorksheetAppendProof {
    scope: Scope,
    issuer: OriginalSourceTurnIssuerIdentity,
    structure: WorksheetAppendStructuralProof,
}

impl RetainedWorksheetAppendProof {
    /// 📦 Returns the original package indexes and authenticated worksheet part ordinal.
    pub fn inventory(&self) -> WorksheetInsertInventory { self.structure.inventory() }

    /// 📋 Returns the authored entry and its verified position in the original workbook.
    pub fn roster(&self) -> WorksheetAppendRoster { self.structure.roster() }


    /// 📉 Quotes clearing the fixed certificate within the original issuer.
    pub fn retire_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// ♻ Clears the issued certificate after its last projected field is returned.
    pub fn retire(owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start = effect.performed_work();
        let result = (|| {
            let Some(proof) = owner.as_ref() else { return Ok(None); };
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(proof.issuer) { return Err(changed()); }
            let demand = Self::retire_demand();
            if !pay(effect, demand, 1)? { return Ok(None); }
            *owner = None;
            Ok(Some(progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 🔐 Verifies that a later effect still holds the exact original structural authority.
    pub fn matches(
        &self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        workbook: &WorkbookPart<'_, XlsxXmlPart>, effect: &RetainedAllocationEffect<'_>,
    ) -> bool {
        effect.work_source_turn().map(|turn| turn.issuer()) == Some(self.issuer)
            && self.matches_sources(snapshot, diff, workbook)
    }

    pub(super) fn matches_sources(
        &self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        workbook: &WorkbookPart<'_, XlsxXmlPart>,
    ) -> bool {
        workbook.issued_by(self.issuer)
            && self.scope == Scope::new(snapshot, diff, workbook)
            && self.structure.matches(snapshot.get(), workbook.index(), diff.get())
    }
}

/// 🧭 Checks one structural candidate using the workbook part issued by original-source discovery.
pub struct RetainedWorksheetAppendPreflight {
    scope: Scope,
    issuer: OriginalSourceTurnIssuerIdentity,
    cursor: WorksheetAppendStructuralCursor,
    settled: bool,
}

impl RetainedWorksheetAppendPreflight {
    /// 📏 Quotes fixed storage for retaining the structural proof cursor.
    pub fn birth_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 🎟 Binds the candidate and both authenticated workbook projections to one issuer.
    pub fn receive(
        snapshot: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        workbook: &WorkbookPart<'_, XlsxXmlPart>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start = effect.performed_work();
        let result = (|| {
            let issuer = effect.work_source_turn().ok_or_else(changed)?.issuer();
            if output.is_some() || !workbook.issued_by(issuer) { return Err(changed()); }
            let demand = Self::birth_demand();
            if !pay(effect, demand, 1)? { return Ok(None); }
            Scope::authenticate(snapshot, workbook).map_err(|error| error.with_retained_progress(progress(demand)))?;
            *output = Some(Self { scope: Scope::new(snapshot, diff, workbook), issuer, cursor: Default::default(), settled: false });
            Ok(Some(progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📐 Quotes the retained cursor update and a bounded original-source scan.
    pub fn quote(&self, maximum: usize) -> (RetirementDemand, u64) {
        let work = maximum.min(TURN_UNITS);
        if self.settled || work == 0 { return (RetirementDemand::default(), 0); }
        (fixed(size_of::<WorksheetAppendStructuralCursor>() + size_of::<bool>() + size_of::<RetainedWorksheetAppendProof>() + work), work as u64)
    }

    /// ⏭ Pays for a bounded scan and issues the structural proof once.
    pub fn advance(
        &mut self, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        workbook: &WorkbookPart<'_, XlsxXmlPart>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<(Option<RetainedWorksheetAppendProof>, RetainedCloneProgress)> {
        let start = effect.performed_work();
        let result = (|| {
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer)
                || !workbook.issued_by(self.issuer)
                || self.scope != Scope::new(snapshot, diff, workbook)
            {
                return Err(changed());
            }
            let (demand, work) = self.quote(maximum);
            if work == 0 || !pay(effect, demand, work)? { return Ok((None, Default::default())); }
            let checked = self.cursor.advance(snapshot.get(), self.scope.index, diff.get(), work as usize);
            self.settled = !matches!(&checked, Ok((_, None)));
            let progress = progress(demand);
            let (_, proof) = checked.map_err(|reason| {
                ValueError::literal(ValueRefusalKind::InvalidValue, reason).with_retained_progress(progress)
            })?;
            let certificate = proof.map(|structure| RetainedWorksheetAppendProof { scope: self.scope, issuer: self.issuer, structure });
            Ok((certificate, progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📏 Quotes source-free disposal of the fixed cursor.
    pub fn retire_demand() -> RetirementDemand { Self::birth_demand() }

    /// ♻ Retires the proof even if discovery stopped before its final turn.
    pub fn retire(owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start = effect.performed_work();
        let result = (|| {
            let Some(current) = owner.as_ref() else { return Ok(None); };
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(current.issuer) { return Err(changed()); }
            let demand = Self::retire_demand();
            if !pay(effect, demand, 1)? { return Ok(None); }
            *owner = None;
            Ok(Some(progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }
}

fn fixed(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

fn pay(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work && effect.performed(work)?)
}

fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn changed() -> ValueError { ValueError::invariant("worksheet append preflight source, workbook, or candidate changed") }
