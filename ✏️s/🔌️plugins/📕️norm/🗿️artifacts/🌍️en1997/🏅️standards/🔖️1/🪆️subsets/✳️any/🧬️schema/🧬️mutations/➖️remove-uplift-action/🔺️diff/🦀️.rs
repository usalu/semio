use crate::remove_uplift_action::RemoveUpliftAction;
use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997UpliftCasesPatch, En1997UpliftCasesRows, En1997UpliftCasesVariableActionsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn diff(payload: &RemoveUpliftAction, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
    let Some(parent) = base.uplift_cases.iter().find(|row| row.id == payload.uplift_case_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("uplift {} missing", payload.uplift_case_id), vec![payload.uplift_case_id.clone()]);
    };
    if payload.index >= parent.variable_actions.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("uplift-action #{} missing", payload.index), vec![payload.index.to_string()]);
    }
    protocol::MutationOutcome::new(En1997Diff { uplift_cases: Some(En1997UpliftCasesRows::modification(&payload.uplift_case_id, En1997UpliftCasesPatch { variable_actions: En1997UpliftCasesVariableActionsRows::removal(&parent.variable_actions, payload.index), ..Default::default() })), ..Default::default() })
}
