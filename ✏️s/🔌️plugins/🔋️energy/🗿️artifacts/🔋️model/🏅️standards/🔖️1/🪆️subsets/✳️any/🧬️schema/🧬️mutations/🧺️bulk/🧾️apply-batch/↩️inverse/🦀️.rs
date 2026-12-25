//! ↩️ Inverse of `ApplyBatch`, computed from BASE: the inverses of its mutations, last first, as one batch that holds the
//! old values by column.

use crate::diff::ReferenceEnergyModelDiff as EnergyModelDiff;
use crate::snapshot::reference::EnergyModelSnapshot;
use semio_framework_diagnostic::Severity;
use semio_framework_value::{FromValue, ToValue, ValueError, ValueRefusalKind};

//#region 🔖️Inverse
/// ↩️ A refused or no-op batch answers with no steps. Each mutation's own inverse list is applied last to first, so the
/// collected list is reversed once before it is grouped in application order.
pub fn inverse<Op>(payload: &super::ApplyBatch, base: &EnergyModelSnapshot) -> Result<Vec<Op>, ValueError>
where
    Op: protocol::ColdMutation<EnergyModelSnapshot, ReferenceDiff = EnergyModelDiff> + FromValue + ToValue + From<super::ApplyBatch>,
{
    let mut working = base.clone();
    let mut steps: Vec<Op> = Vec::new();
    for operation in payload.operations::<Op>()? {
        let outcome = operation.diff(&working);
        if outcome.worst_level().is_some_and(|level| level >= Severity::Error) {
            return Ok(Vec::new());
        }
        steps.extend(operation.inverse(&working)?);
        protocol::apply_diff_cold_into(&outcome.into_parts().0, &mut working).map_err(|error| ValueError::new(ValueRefusalKind::InvalidValue, format!("{error:?}")))?;
    }
    if steps.is_empty() {
        return Ok(steps);
    }
    steps.reverse();
    Ok(vec![super::compact(&steps)?.into()])
}
//#endregion 🔖️Inverse
