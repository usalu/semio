//! 🗂 Checks a private worksheet append candidate's part-table layout against its original.

use super::{RetainedWorksheetAppendProof, WorksheetAppendLane, WorksheetAppendSourcePreflight, XlsxDiff, XlsxSnapshot, worksheet_insert_link::match_bytes};
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind,
    retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits},
};
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);
const TURN_UNITS: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Scope {
    original: Identity,
    diff: Identity,
    post: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
}

impl Scope {
    fn new(
        original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>, post: RetainedCloneRef<'_, XlsxSnapshot>,
        effect: &RetainedAllocationEffect<'_>,
    ) -> Result<Self, ValueError> {
        let issuer = effect.work_source_turn().ok_or_else(changed)?.issuer();
        Ok(Self { original: original.reference_identity(), diff: diff.reference_identity(), post: post.reference_identity(), issuer })
    }
}

/// 📍 Identifies both workbook positions and the appended part slot on the same private Post.
pub struct WorksheetAppendPartLayout {
    scope: Scope,
    original_workbook: usize,
    candidate_workbook: usize,
    inserted_part: usize,
}

impl WorksheetAppendPartLayout {
    /// 📚 Returns the original workbook row index before staging.
    pub fn original_workbook(&self) -> usize { self.original_workbook }

    /// 📗 Returns the workbook row index after insertion.
    pub fn candidate_workbook(&self) -> usize { self.candidate_workbook }

    /// 📄 Returns the insertion position of the validated worksheet part.
    pub fn inserted_part(&self) -> usize { self.inserted_part }

    /// 🔒 Recognizes the exact approved Original, diff and private Post for later insertion.
    pub fn matches(
        &self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        post: RetainedCloneRef<'_, XlsxSnapshot>, effect: &RetainedAllocationEffect<'_>,
    ) -> bool {
        Scope::new(original, diff, post, effect).is_ok_and(|scope| scope == self.scope)
    }
}

/// 📐 Holds bounded part-table order and content-type verification.
pub struct WorksheetAppendPartLayoutPreflight {
    scope: Scope,
    row: usize,
    offset: usize,
    part: usize,
    workbook: usize,
    type_selected: bool,
    settled: bool,
}

impl WorksheetAppendPartLayoutPreflight {
    /// 📏 Quotes fixed part-table proof storage.
    pub fn birth_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 🎟 Binds the certified append to its independent, unpublished candidate layout.
    pub fn receive(
        original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>, post: RetainedCloneRef<'_, XlsxSnapshot>,
        source: &WorksheetAppendSourcePreflight, proof: &RetainedWorksheetAppendProof,
        output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start = effect.performed_work();
        let result = (|| {
            if output.is_some() || !source.issued_by(effect) || std::ptr::eq(original.get(), post.get()) { return Err(changed()); }
            source.with_quote_lane(original, diff, proof, WorksheetAppendLane::Part, |_| Ok(()))?;
            let scope = Scope::new(original, diff, post, effect)?;
            let demand = Self::birth_demand();
            if !pay(effect, demand, 1)? { return Ok(None); }
            let progress = progress(demand);
            if original.get().xml_parts.len() != post.get().xml_parts.len() {
                return Err(invalid("worksheet append Post part count differs from the original").with_retained_progress(progress));
            }
            let inventory = proof.inventory();
            *output = Some(Self {
                scope, row: 0, offset: 0, part: inventory.part_insert_index, workbook: inventory.workbook_part,
                type_selected: false, settled: false,
            });
            Ok(Some(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📏 Quotes a bounded Original and Post comparison.
    pub fn quote(&self, maximum: usize) -> (RetirementDemand, u64) {
        let work = maximum.min(TURN_UNITS);
        if self.settled || work == 0 { return (RetirementDemand::default(), 0); }
        (fixed(size_of::<Self>() + size_of::<WorksheetAppendPartLayout>() + work), work as u64)
    }

    /// ⏭ Checks the private Post table path and content-type keys in physical order.
    pub fn advance(
        &mut self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        post: RetainedCloneRef<'_, XlsxSnapshot>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<(Option<WorksheetAppendPartLayout>, RetainedCloneProgress)> {
        let start = effect.performed_work();
        let result = (|| {
            if self.scope != Scope::new(original, diff, post, effect)? { return Err(changed()); }
            let (demand, work) = self.quote(maximum);
            if work == 0 || !pay(effect, demand, work)? { return Ok((None, Default::default())); }
            let progress = progress(demand);
            let checked = self.compare(original.get(), post.get(), work as usize);
            self.settled = !matches!(&checked, Ok(false));
            if !checked.map_err(|error| error.with_retained_progress(progress))? { return Ok((None, progress)); }
            let candidate_workbook = self.workbook + usize::from(self.part <= self.workbook);
            Ok((Some(WorksheetAppendPartLayout {
                scope: self.scope, original_workbook: self.workbook, candidate_workbook, inserted_part: self.part,
            }), progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    fn compare(&mut self, original: &XlsxSnapshot, post: &XlsxSnapshot, mut budget: usize) -> Result<bool, ValueError> {
        while budget > 0 {
            let Some(original) = original.xml_parts.get(self.row) else { return Ok(true); };
            let post = post.xml_parts.get(self.row).ok_or_else(changed)?;
            let checked = if self.type_selected {
                match_bytes(original.content_type.as_bytes(), post.content_type.as_bytes(), b"", &mut self.offset, &mut budget, "worksheet append Post part content type changed")
            } else {
                match_bytes(original.path.as_bytes(), post.path.as_bytes(), b"", &mut self.offset, &mut budget, "worksheet append Post part key or order changed")
            }.map_err(invalid)?;
            if !checked || budget == 0 { return Ok(false); }
            budget -= 1;
            self.offset = 0;
            if self.type_selected { self.row += 1; }
            self.type_selected = !self.type_selected;
        }
        Ok(false)
    }

    /// 📉 Quotes source-free disposal of the fixed layout cursor.
    pub fn retire_demand() -> RetirementDemand { Self::birth_demand() }

    /// ♻ Retires the layout cursor under the original Source issuer.
    pub fn retire(owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start = effect.performed_work();
        let result = (|| {
            let Some(current) = owner.as_ref() else { return Ok(None); };
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(current.scope.issuer) { return Err(changed()); }
            let demand = Self::retire_demand();
            if !pay(effect, demand, 1)? { return Ok(None); }
            *owner = None;
            Ok(Some(progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }
}

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

fn pay(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work && effect.performed(work)?)
}

fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn invalid(reason: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, reason) }
fn changed() -> ValueError { ValueError::invariant("worksheet append private part table source changed") }
