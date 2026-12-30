//! 🔺️ Sparse diff of `ApplyBatch`: every mutation read against the model its predecessors left, the diffs absorbed into
//! one. One refused mutation refuses the batch.

use crate::diff::ReferenceEnergyModelDiff as EnergyModelDiff;
use crate::snapshot::reference::EnergyModelSnapshot;
use protocol::{ColdMutationDiff, DiffAlgebra};
use semio_framework_diagnostic::Severity;
use semio_framework_value::FromValue;

//#region 🔖️Diff
pub fn diff<Op>(payload: &super::ApplyBatch, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff>
where
    Op: protocol::ColdMutation<EnergyModelSnapshot, ReferenceDiff = EnergyModelDiff> + FromValue,
{
    let operations = match payload.operations::<Op>() {
        Ok(operations) => operations,
        Err(error) => return protocol::MutationOutcome::fatal("mutation.invariant", error.to_string(), payload.ids()),
    };
    let mut working = base.clone();
    let mut total = EnergyModelDiff::default();
    for operation in operations {
        let outcome = operation.diff(&working);
        if outcome.worst_level().is_some_and(|level| level >= Severity::Error) {
            return protocol::MutationOutcome::empty().absorb_messages(outcome.into_parts().1);
        }
        let step = outcome.into_parts().0;
        if let Err(error) = protocol::apply_diff_cold_into(&step, &mut working) {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("{error:?}"), payload.ids());
        }
        <EnergyModelDiff as ColdMutationDiff<EnergyModelSnapshot>>::absorb(&mut total, step);
    }
    if <EnergyModelDiff as DiffAlgebra<EnergyModelSnapshot>>::is_empty(&total) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The batch changes nothing.".to_string());
    }
    protocol::MutationOutcome::new(total)
}
//#endregion 🔖️Diff
