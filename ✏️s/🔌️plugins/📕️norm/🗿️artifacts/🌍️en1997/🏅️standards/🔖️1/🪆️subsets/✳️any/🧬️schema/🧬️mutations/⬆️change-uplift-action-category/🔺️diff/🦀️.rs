//! 🔺️ `change-uplift-action-category` diff: patches `category` of the addressed variable action row.

use crate::change_uplift_action_category::ChangeUpliftActionCategory;
use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997UpliftCasesPatch, En1997UpliftCasesRows, En1997UpliftCasesVariableActionsPatch, En1997UpliftCasesVariableActionsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn diff(payload: &ChangeUpliftActionCategory, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
    let Some(parent) = base.uplift_cases.iter().find(|row| row.id == payload.uplift_case_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("uplift {} missing", payload.uplift_case_id), vec![payload.uplift_case_id.clone()]);
    };
    let Some(action) = parent.variable_actions.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("uplift-action {} missing", payload.id), vec![payload.id.clone()]);
    };
    if action.category == payload.new_category {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The variable action already has this value.");
    }
    let variable_actions = En1997UpliftCasesVariableActionsRows::modification(&payload.id, En1997UpliftCasesVariableActionsPatch { category: Some(payload.new_category), ..Default::default() });
    protocol::MutationOutcome::new(En1997Diff { uplift_cases: Some(En1997UpliftCasesRows::modification(&payload.uplift_case_id, En1997UpliftCasesPatch { variable_actions, ..Default::default() })), ..Default::default() })
}
