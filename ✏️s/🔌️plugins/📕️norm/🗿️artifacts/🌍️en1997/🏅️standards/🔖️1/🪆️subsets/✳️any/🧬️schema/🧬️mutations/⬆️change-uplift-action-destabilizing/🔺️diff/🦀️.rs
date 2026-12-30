//! 🔺️ `change-uplift-action-destabilizing` diff: patches `destabilizing` of the addressed variable action row.

use crate::change_uplift_action_destabilizing::ChangeUpliftActionDestabilizing;
use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997UpliftCasesPatch, En1997UpliftCasesRows, En1997UpliftCasesVariableActionsPatch, En1997UpliftCasesVariableActionsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn diff(payload: &ChangeUpliftActionDestabilizing, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
    if !payload.new_destabilizing.is_finite() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be finite.", Vec::<String>::new());
    }
    let Some(parent) = base.uplift_cases.iter().find(|row| row.id == payload.uplift_case_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("uplift {} missing", payload.uplift_case_id), vec![payload.uplift_case_id.clone()]);
    };
    let Some(action) = parent.variable_actions.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("uplift-action {} missing", payload.id), vec![payload.id.clone()]);
    };
    if action.destabilizing == payload.new_destabilizing {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The variable action already has this value.");
    }
    let variable_actions = En1997UpliftCasesVariableActionsRows::modification(&payload.id, En1997UpliftCasesVariableActionsPatch { destabilizing: Some(payload.new_destabilizing), ..Default::default() });
    protocol::MutationOutcome::new(En1997Diff { uplift_cases: Some(En1997UpliftCasesRows::modification(&payload.uplift_case_id, En1997UpliftCasesPatch { variable_actions, ..Default::default() })), ..Default::default() })
}
