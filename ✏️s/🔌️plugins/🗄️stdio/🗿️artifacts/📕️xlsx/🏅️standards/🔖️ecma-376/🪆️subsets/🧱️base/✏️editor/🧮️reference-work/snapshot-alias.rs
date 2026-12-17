//! 🧷 Paid sharing of the exact snapshot held by an original insertion proof.

use super::{OriginalTurnFailure, RetirementDemand, StepContext, ValueError, XlsxSnapshot, Arc, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, receive_original_retained_work, size_of};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::insertion_revision::InsertionRevisionOutput;

/// 📏 Quotes the original snapshot's shared-alias handoff.
pub fn snapshot_alias_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: 2 * size_of::<Option<Arc<XlsxSnapshot>>>(), depth: 1, ..Default::default() }
}

/// 📤 Admits one shared alias only while the same original proof and snapshot are current.
pub fn clone_snapshot_alias(proof: &InsertionRevisionOutput, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, output: &mut Option<Arc<XlsxSnapshot>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    proof.authenticated_read(generation, revision, owner, cx)?;
    if output.is_some() { return Err(ValueError::invariant("snapshot alias slot occupied").into()); }
    let demand = snapshot_alias_demand();
    if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
    let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
        if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        proof.authenticated_read(generation, revision, owner, cx)?;
        *output = Some(Arc::clone(owner));
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    })? else { return Ok(false); };
    receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
    Ok(output.is_some())
}
