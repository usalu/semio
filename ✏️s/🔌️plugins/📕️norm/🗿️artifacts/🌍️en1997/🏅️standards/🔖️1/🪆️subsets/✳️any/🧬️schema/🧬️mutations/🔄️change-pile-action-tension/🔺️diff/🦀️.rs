//! 🔺️ `change-pile-action-tension` diff: patches `tension` of the addressed variable action row.

use crate::change_pile_action_tension::ChangePileActionTension;
use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997PilesPatch, En1997PilesRows, En1997PilesVariableActionsPatch, En1997PilesVariableActionsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn diff(payload: &ChangePileActionTension, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
    if !payload.new_tension.is_finite() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be finite.", Vec::<String>::new());
    }
    let Some(parent) = base.piles.iter().find(|row| row.id == payload.pile_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("pile {} missing", payload.pile_id), vec![payload.pile_id.clone()]);
    };
    let Some(action) = parent.variable_actions.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("pile-action {} missing", payload.id), vec![payload.id.clone()]);
    };
    if action.tension == payload.new_tension {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The variable action already has this value.");
    }
    let variable_actions = En1997PilesVariableActionsRows::modification(&payload.id, En1997PilesVariableActionsPatch { tension: Some(payload.new_tension), ..Default::default() });
    protocol::MutationOutcome::new(En1997Diff { piles: Some(En1997PilesRows::modification(&payload.pile_id, En1997PilesPatch { variable_actions, ..Default::default() })), ..Default::default() })
}
