//! 🧷 Joins the original worksheet capture and authored insertion under their settled work.
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::{
    candidate_slot::WorksheetCandidateAllocation,
    indexed_insertion::WorksheetIndexedEdit,
    sparse_swap::{WorksheetChildrenTarget, project_worksheet_parent, worksheet_parent_demand, worksheet_parent_work_demand},
};
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError,
    retained_clone::{OriginalConstructionCompletion, OriginalConstructionLoan, OriginalWorkActionProof, OriginalWorkBorrow, RetainedCloneRef, retained_clone_grant_admits},
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    diff::{XlsxDiff, retained_parts::RetainedXmlChildrenClone}, snapshot::XlsxSnapshot, vocabulary::revision::{WorksheetChildInsertion, XmlNode},
};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::sparse_diff_plan::SparseDiffPreflight;

/// 🧾 Lends the settled original construction and work receipts of a retained action.
#[derive(Clone, Copy)]
pub struct SettledInsertionAction<'turn, 'scope> {
    pub loan: &'turn OriginalConstructionLoan<'scope>,
    pub completion: &'turn OriginalConstructionCompletion,
    pub work: &'turn OriginalWorkBorrow<'scope>,
    pub proof: &'turn OriginalWorkActionProof,
}

/// 🔐 Identifies the three distinct actions that authorized and projected the authored addition.
#[derive(Clone, Copy)]
pub struct WorksheetInsertionReceipts<'turn, 'target, 'transfer, 'addition> {
    pub target: SettledInsertionAction<'turn, 'target>,
    pub transfer: SettledInsertionAction<'turn, 'transfer>,
    pub addition: SettledInsertionAction<'turn, 'addition>,
}

/// 🪢 Lends both original sources under their separate custody for a physical edit turn.
pub struct WorksheetInsertionSources<'snapshot, 'plan> {
    pub parent: RetainedCloneRef<'snapshot, XmlNode>,
    pub addition: RetainedCloneRef<'plan, XmlNode>,
    pub index: usize,
    pub target: WorksheetChildrenTarget,
    pub progress: RetainedCloneProgress,
}

/// 📏 Quotes revalidation of the authored node and projection of the physical parent.
pub fn worksheet_insertion_sources_demand(source: &SparseDiffPreflight) -> Result<RetirementDemand, ValueError> {
    include_demand(source.nested_added_node_demand()?, worksheet_parent_demand())
}

/// ⛽ Quotes the work required to reborrow both original sources.
pub fn worksheet_insertion_sources_work(source: &SparseDiffPreflight) -> Result<u64, ValueError> {
    desired_work(source.nested_added_node_work()?, worksheet_parent_work_demand())
}

/// 📏 Quotes the authored node, physical parent and private candidate handback.
pub fn worksheet_insertion_birth_demand(source: &SparseDiffPreflight) -> Result<RetirementDemand, ValueError> {
    include_demand(worksheet_insertion_sources_demand(source)?, WorksheetIndexedEdit::birth_demand())
}

/// ⛽ Quotes all original checks before ownership can leave the clone capture.
pub fn worksheet_insertion_birth_work(source: &SparseDiffPreflight) -> Result<u64, ValueError> {
    desired_work(worksheet_insertion_sources_work(source)?, WorksheetIndexedEdit::birth_work())
}

/// 🔎 Revalidates the original receipts and returns the same indexed parent and authored node on each turn.
pub fn borrow_worksheet_insertion_sources<'snapshot, 'plan>(
    source: &'plan mut SparseDiffPreflight, snapshot: RetainedCloneRef<'snapshot, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
    ordinal: usize, receipts: WorksheetInsertionReceipts<'_, '_, '_, '_>, effect: &mut RetainedAllocationEffect<'_>,
) -> RetainedWorkOutcome<Option<WorksheetInsertionSources<'snapshot, 'plan>>> {
    let before = effect.performed_work();
    let result = (|source: &'plan mut SparseDiffPreflight, effect: &mut RetainedAllocationEffect<'_>| {
        if !retained_clone_grant_admits(effect.grant(), worksheet_insertion_sources_demand(source)?)
            || effect.remaining_work_units()? < worksheet_insertion_sources_work(source)?
        {
            return Ok(None);
        }
        let WorksheetInsertionReceipts { target, transfer, addition } = receipts;
        let Some((authored, mut progress)) = source.nested_added_node(
            snapshot, diff, ordinal, target.loan, target.completion, target.work, target.proof,
            transfer.loan, transfer.completion, transfer.work, transfer.proof,
            addition.loan, addition.completion, addition.work, addition.proof, effect,
        ).result? else { return Ok(None); };
        let (target, index) = match authored.site {
            WorksheetChildInsertion::Row { sheet_data, row } =>
                (WorksheetChildrenTarget::SheetData { part: authored.part, sheet_data }, row),
            WorksheetChildInsertion::Cell { sheet_data, row, cell } =>
                (WorksheetChildrenTarget::Row { part: authored.part, sheet_data, row }, cell),
        };
        let parent = project_worksheet_parent(snapshot, target, effect).result
            .map_err(|error| include_progress(error, progress))?
            .ok_or_else(|| ValueError::invariant("worksheet parent projection lost its grant").with_retained_progress(progress))?;
        progress.copied_bytes += worksheet_parent_demand().copy_bytes;
        Ok(Some(WorksheetInsertionSources { parent, addition: authored.node, index, target, progress }))
    })(source, effect);
    RetainedWorkOutcome { result, work: effect.performed_work() - before }
}

/// 🎟️ Starts the physical edit using the parent and coordinate proved by the accepted authored diff.
pub fn receive_worksheet_insertion(
    source: &mut SparseDiffPreflight, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
    ordinal: usize, receipts: WorksheetInsertionReceipts<'_, '_, '_, '_>, capture: &mut RetainedXmlChildrenClone,
    candidate: &mut Option<WorksheetCandidateAllocation>, output: &mut Option<WorksheetIndexedEdit>, effect: &mut RetainedAllocationEffect<'_>,
) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
    let before = effect.performed_work();
    let result = (|| {
        if effect.grant().maximum_items < WorksheetIndexedEdit::birth_item_demand()
            || !retained_clone_grant_admits(effect.grant(), worksheet_insertion_birth_demand(source)?)
            || effect.remaining_work_units()? < worksheet_insertion_birth_work(source)?
        {
            return Ok(None);
        }
        let Some(sources) = borrow_worksheet_insertion_sources(source, snapshot, diff, ordinal, receipts, effect).result? else {
            return Ok(None);
        };
        let progress = sources.progress;
        let positioned = WorksheetIndexedEdit::receive(sources.parent, sources.addition, capture, candidate, sources.index, output, effect).result
            .map_err(|error| include_progress(error, progress))?
            .ok_or_else(|| ValueError::invariant("worksheet insertion admission lost its grant").with_retained_progress(progress))?;
        Ok(Some(progress.checked_add(positioned)?))
    })();
    RetainedWorkOutcome { result, work: effect.performed_work() - before }
}

fn include_demand(mut demand: RetirementDemand, portion: RetirementDemand) -> Result<RetirementDemand, ValueError> {
    demand.copy_bytes = demand.copy_bytes.checked_add(portion.copy_bytes)
        .ok_or_else(|| ValueError::invariant("worksheet insertion preflight extent overflow"))?;
    demand.depth = demand.depth.max(portion.depth);
    Ok(demand)
}

fn desired_work(work: u64, portion: u64) -> Result<u64, ValueError> {
    work.checked_add(portion).ok_or_else(|| ValueError::invariant("worksheet insertion preflight work overflow"))
}

fn include_progress(error: ValueError, progress: RetainedCloneProgress) -> ValueError {
    let actual = progress.saturating_add(error.retained_progress());
    error.with_retained_progress(actual)
}
