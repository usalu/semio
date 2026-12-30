use crate::remove_variable_action::RemoveVariableAction;
use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997FootingsLoadCasesPatch, En1997FootingsLoadCasesRows, En1997FootingsLoadCasesVariableActionsRows, En1997FootingsPatch, En1997FootingsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn diff(payload: &RemoveVariableAction, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
    let Some(footing) = base.footings.iter().find(|row| row.id == payload.footing_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("footing {} missing", payload.footing_id), vec![payload.footing_id.clone()]);
    };
    let Some(parent) = footing.load_cases.iter().find(|row| row.id == payload.load_case_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("load-case {} missing", payload.load_case_id), vec![payload.load_case_id.clone()]);
    };
    if payload.index >= parent.variable_actions.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("variable-action #{} missing", payload.index), vec![payload.index.to_string()]);
    }
    let load_cases = En1997FootingsLoadCasesRows::modification(&payload.load_case_id, En1997FootingsLoadCasesPatch { variable_actions: Some(En1997FootingsLoadCasesVariableActionsRows::removal(&parent.variable_actions, payload.index)), ..Default::default() });
    protocol::MutationOutcome::new(En1997Diff { footings: Some(En1997FootingsRows::modification(&payload.footing_id, En1997FootingsPatch { load_cases, ..Default::default() })), ..Default::default() })
}
