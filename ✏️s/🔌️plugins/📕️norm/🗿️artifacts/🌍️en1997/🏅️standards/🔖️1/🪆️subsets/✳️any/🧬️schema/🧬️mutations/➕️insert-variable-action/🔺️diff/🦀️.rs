use crate::insert_variable_action::InsertVariableAction;
use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997FootingsLoadCasesPatch, En1997FootingsLoadCasesRows, En1997FootingsLoadCasesVariableActionsRows, En1997FootingsPatch, En1997FootingsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn diff(payload: &InsertVariableAction, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
    let Some(footing) = base.footings.iter().find(|row| row.id == payload.footing_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("footing {} missing", payload.footing_id), vec![payload.footing_id.clone()]);
    };
    let Some(parent) = footing.load_cases.iter().find(|row| row.id == payload.load_case_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("load-case {} missing", payload.load_case_id), vec![payload.load_case_id.clone()]);
    };
    if parent.variable_actions.iter().any(|existing| existing.id == payload.variable_action.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Variable action id {} already exists.", payload.variable_action.id), [payload.variable_action.id.clone()]);
    }
    if payload.index > parent.variable_actions.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Insert index {} is past the end ({} rows).", payload.index, parent.variable_actions.len()), Vec::<String>::new());
    }
    let load_cases = En1997FootingsLoadCasesRows::modification(&payload.load_case_id, En1997FootingsLoadCasesPatch { variable_actions: Some(En1997FootingsLoadCasesVariableActionsRows::insertion(payload.index, payload.variable_action.clone())), ..Default::default() });
    protocol::MutationOutcome::new(En1997Diff { footings: Some(En1997FootingsRows::modification(&payload.footing_id, En1997FootingsPatch { load_cases, ..Default::default() })), ..Default::default() })
}
