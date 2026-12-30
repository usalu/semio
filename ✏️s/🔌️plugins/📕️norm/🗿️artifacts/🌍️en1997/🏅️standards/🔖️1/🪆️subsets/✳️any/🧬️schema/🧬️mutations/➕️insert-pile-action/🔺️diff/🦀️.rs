use crate::insert_pile_action::InsertPileAction;
use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997PilesPatch, En1997PilesRows, En1997PilesVariableActionsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn diff(payload: &InsertPileAction, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
    let Some(parent) = base.piles.iter().find(|row| row.id == payload.pile_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("pile {} missing", payload.pile_id), vec![payload.pile_id.clone()]);
    };
    if parent.variable_actions.iter().any(|existing| existing.id == payload.pile_action.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Variable action id {} already exists.", payload.pile_action.id), [payload.pile_action.id.clone()]);
    }
    if payload.index > parent.variable_actions.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Insert index {} is past the end ({} rows).", payload.index, parent.variable_actions.len()), Vec::<String>::new());
    }
    protocol::MutationOutcome::new(En1997Diff { piles: Some(En1997PilesRows::modification(&payload.pile_id, En1997PilesPatch { variable_actions: En1997PilesVariableActionsRows::insertion(payload.index, payload.pile_action.clone()), ..Default::default() })), ..Default::default() })
}
