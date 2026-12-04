//! 🧮 Source-bound post-removal worksheet revision and inverse vacancy inputs.

use super::{NumericRemoveMutationSource, NumericRemoveProof, NumericRemovalDiffBinding, NumericRemovalSite, NumericRemovalValue};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, vocabulary::revision::{RevisionAddressCursor, RevisionHashStream, RevisionTreeFrame, RevisionTreeStatus, WorksheetChildRemoval, WorksheetRemovalView}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);

/// 🪢 Exact original removal, authenticated worksheet and Store-issued sparse diff.
pub struct NumericRemovalSources<'a, 'b, 'c, 'd, M> {
    pub mutation: RetainedCloneRef<'a, M>,
    pub address: RetainedCloneRef<'b, XlsxCellAddress>,
    pub root: RetainedCloneRef<'c, XmlNode>,
    pub node: RetainedCloneRef<'c, XmlNode>,
    pub diff: RetainedCloneRef<'d, XlsxDiff>,
}

impl<M> Copy for NumericRemovalSources<'_, '_, '_, '_, M> {}
impl<M> Clone for NumericRemovalSources<'_, '_, '_, '_, M> { fn clone(&self) -> Self { *self } }

impl<M> NumericRemovalSources<'_, '_, '_, '_, M> {
    fn identities(&self) -> [Identity; 5] {
        [self.mutation.reference_identity(), self.address.reference_identity(), self.root.reference_identity(), self.node.reference_identity(), self.diff.reference_identity()]
    }
}

/// 📍 Exact physical reinsertion and worksheet-revision inputs for an inverse numeric insertion.
#[derive(Clone, Copy)]
pub struct NumericRemovalInverseInputs {
    pub sheet_data: usize,
    pub row: u32,
    pub column: u32,
    pub insertion_index: usize,
    pub keep_row: bool,
    pub unanchor_next: bool,
    pub value: NumericRemovalValue,
    pub revision: u64,
}

/// 🚦 One bounded post-removal revision step or its caller-owned frame request.
pub enum NumericRemovalRevisionStep {
    Progress(RetainedCloneProgress), NeedFrames(RetainedCloneProgress, usize), NeedBudget(RetainedCloneProgress, usize), Ready(RetainedCloneProgress),
}

/// 🧮 Holds the canonical borrowed removal view traversal and original Store issuer.
pub struct NumericRemovalRevision {
    sources: [Identity; 5],
    issuer: OriginalSourceTurnIssuerIdentity,
    site: NumericRemovalSite,
    sheet_data: usize,
    cursor: RevisionAddressCursor,
    stream: RevisionHashStream,
    ready: bool,
}

impl NumericRemovalRevision {
    /// 📏 Quotes fixed source binding, including the admitted diff check.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>() + size_of::<bool>()) }

    /// 📥 Admits the exact proven original and the verified Store-issued diff allocation.
    pub fn receive<M: NumericRemoveMutationSource>(proof: &NumericRemoveProof, binding: &NumericRemovalDiffBinding, sources: NumericRemovalSources<'_, '_, '_, '_, M>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        run(effect, |effect| {
            if output.is_some() { return Err(fault()); }
            let demand = Self::receive_demand();
            if !admits(effect, demand, 20)? { return Ok(None); }
            let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(fault)?;
            if !effect.performed(8)? { return Err(fault()); }
            let mark = progress(fixed(size_of::<Option<Self>>()));
            let site = proof.site(sources.mutation, sources.address, sources.root, sources.node).ok_or_else(|| fault().with_retained_progress(mark))?;
            let sheet_data = match site.removal { WorksheetChildRemoval::Row { sheet_data, .. } | WorksheetChildRemoval::Cell { sheet_data, .. } => sheet_data };
            removal_view(sources.root.get(), &site).map_err(|error| ValueError::invariant(error).with_retained_progress(mark))?;
            let issued = binding.matches_admitted(sources.address, sources.diff, effect);
            let (matches, receipt) = issued.result.map_err(|error| { let total = mark.saturating_add(error.retained_progress()); error.with_retained_progress(total) })?.ok_or_else(|| fault().with_retained_progress(mark))?;
            let total = mark.checked_add(receipt)?;
            if !matches { return Err(fault().with_retained_progress(total)); }
            *output = Some(Self { sources: sources.identities(), issuer, site, sheet_data, cursor: Default::default(), stream: Default::default(), ready: false });
            Ok(Some(total))
        })
    }

    /// 📏 Quotes one bounded source check and traversal of caller-owned scratch frames.
    pub fn advance_demand(maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if maximum == 0 { return Err(fault()); }
        let bytes = maximum.checked_mul(size_of::<RevisionTreeFrame>()).and_then(|n| n.checked_add(size_of::<Self>())).ok_or_else(fault)?;
        let work = u64::try_from(maximum).ok().and_then(|n| n.checked_add(8)).ok_or_else(fault)?;
        Ok((fixed(bytes), work))
    }

    /// ⏭ Advances the canonical revision of the sheetData after the exact removal.
    pub fn advance<M>(&mut self, sources: NumericRemovalSources<'_, '_, '_, '_, M>, frames: &mut [RevisionTreeFrame], maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<NumericRemovalRevisionStep> {
        run(effect, |effect| {
            let (demand, work) = Self::advance_demand(maximum)?;
            if !admits(effect, demand, work)? { return Ok(NumericRemovalRevisionStep::Progress(Default::default())); }
            if !effect.performed(8)? { return Err(fault()); }
            self.check(&sources, effect).map_err(|error| error.with_retained_progress(progress(demand)))?;
            if self.ready { return Ok(NumericRemovalRevisionStep::Ready(progress(fixed(size_of::<bool>())))); }
            let view = removal_view(sources.root.get(), &self.site).map_err(|error| ValueError::invariant(error).with_retained_progress(progress(demand)))?;
            let (used, status) = self.cursor.advance_in(&mut self.stream, &view, &[self.sheet_data], frames, maximum).map_err(|error| {
                let _ = effect.performed(maximum as u64);
                ValueError::invariant(error).with_retained_progress(progress(demand))
            })?;
            if used > maximum || !effect.performed(used as u64)? { return Err(fault().with_retained_progress(progress(demand))); }
            let mark = if used == 0 { progress(fixed(size_of::<RevisionTreeStatus>())) } else { progress(Self::advance_demand(used)?.0) };
            Ok(match status {
                RevisionTreeStatus::Progress => NumericRemovalRevisionStep::Progress(mark),
                RevisionTreeStatus::NeedFrames(required) => NumericRemovalRevisionStep::NeedFrames(mark, required),
                RevisionTreeStatus::NeedBudget(required) => NumericRemovalRevisionStep::NeedBudget(mark, required),
                RevisionTreeStatus::Complete => { self.ready = true; NumericRemovalRevisionStep::Ready(mark) }
            })
        })
    }

    /// 📏 Quotes the exact fixed-size inverse vacancy handoff.
    pub fn inverse_demand() -> RetirementDemand { fixed(size_of::<NumericRemovalInverseInputs>()) }

    /// ↩️ Returns the numeric inverse inputs only under the exact original issuer and sources.
    pub fn inverse<M>(&self, sources: NumericRemovalSources<'_, '_, '_, '_, M>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(NumericRemovalInverseInputs, RetainedCloneProgress)>> {
        run(effect, |effect| {
            let demand = Self::inverse_demand();
            if !admits(effect, demand, 4)? || !effect.performed(4)? { return Ok(None); }
            let mark = progress(demand);
            self.check(&sources, effect).map_err(|error| error.with_retained_progress(mark))?;
            if !self.ready { return Err(fault().with_retained_progress(mark)); }
            Ok(Some((NumericRemovalInverseInputs { sheet_data: self.sheet_data, row: self.site.row, column: self.site.column, insertion_index: self.site.insertion_index, keep_row: self.site.keep_row, unanchor_next: self.site.anchor.is_some(), value: self.site.value, revision: self.stream.hash_value() }, mark)))
        })
    }

    /// ♻ Returns the allocation-free revision owner under the original Store issuer.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        run(effect, |effect| {
            let Some(owner) = output.as_ref() else { return Ok(None); };
            let demand = fixed(size_of::<Option<Self>>());
            if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(None); }
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(owner.issuer) { return Err(fault().with_retained_progress(progress(demand))); }
            *output = None; Ok(Some(progress(demand)))
        })
    }

    fn check<M>(&self, sources: &NumericRemovalSources<'_, '_, '_, '_, M>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.sources != sources.identities() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); } Ok(())
    }
}

fn run<T>(effect: &mut RetainedAllocationEffect<'_>, turn: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<T, ValueError>) -> RetainedWorkOutcome<T> { let before = effect.performed_work(); let result = turn(effect); RetainedWorkOutcome { result, work: effect.performed_work() - before } }
fn admits(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
fn removal_view<'a>(root: &'a XmlNode, site: &'a NumericRemovalSite) -> Result<WorksheetRemovalView<'a>, &'static str> {
    match site.anchor.as_ref() {
        Some(anchor) => WorksheetRemovalView::with_anchored_successor(root, site.removal, anchor.index, anchor.reference()),
        None => WorksheetRemovalView::new(root, site.removal),
    }
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("numeric removal revision changed its source, publication or issuer") }
