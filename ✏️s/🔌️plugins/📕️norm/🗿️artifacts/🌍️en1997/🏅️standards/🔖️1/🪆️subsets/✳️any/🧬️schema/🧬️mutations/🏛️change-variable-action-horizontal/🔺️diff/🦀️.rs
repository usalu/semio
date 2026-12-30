//! 🔺️ `change-variable-action-horizontal` diff: patches `horizontal` of the addressed variable action row.

use crate::change_variable_action_horizontal::ChangeVariableActionHorizontal;
use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997FootingsLoadCasesPatch, En1997FootingsLoadCasesRows, En1997FootingsLoadCasesVariableActionsPatch, En1997FootingsLoadCasesVariableActionsRows, En1997FootingsPatch, En1997FootingsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn diff(payload: &ChangeVariableActionHorizontal, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
    if !payload.new_horizontal.is_finite() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be finite.", Vec::<String>::new());
    }
    let Some(r0) = base.footings.iter().find(|row| row.id == payload.footing_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("footing {} missing", payload.footing_id), vec![payload.footing_id.clone()]);
    };
    let Some(r1) = r0.load_cases.iter().find(|row| row.id == payload.load_case_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("load-case {} missing", payload.load_case_id), vec![payload.load_case_id.clone()]);
    };
    let Some(r2) = r1.variable_actions.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("variable-action {} missing", payload.id), vec![payload.id.clone()]);
    };
    if r2.horizontal == payload.new_horizontal {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The variable action already has this value.");
    }
    let actions = En1997FootingsLoadCasesVariableActionsRows::modification(&payload.id, En1997FootingsLoadCasesVariableActionsPatch { horizontal: Some(payload.new_horizontal), ..Default::default() });
    let load_cases = En1997FootingsLoadCasesRows::modification(&payload.load_case_id, En1997FootingsLoadCasesPatch { variable_actions: Some(actions), ..Default::default() });
    protocol::MutationOutcome::new(En1997Diff { footings: Some(En1997FootingsRows::modification(&payload.footing_id, En1997FootingsPatch { load_cases, ..Default::default() })), ..Default::default() })
}
