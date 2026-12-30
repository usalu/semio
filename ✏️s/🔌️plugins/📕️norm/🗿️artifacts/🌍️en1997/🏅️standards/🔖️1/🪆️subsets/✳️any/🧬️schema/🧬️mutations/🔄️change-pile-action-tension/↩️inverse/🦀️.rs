//! ↩️ `change-pile-action-tension` inverse: restores the previous `tension`.

use crate::change_pile_action_tension::ChangePileActionTension;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileActionTension, base: &En1997Snapshot) -> Option<ChangePileActionTension> {
    let action = base.piles.iter().find(|row| row.id == payload.pile_id)?.variable_actions.iter().find(|row| row.id == payload.id)?;
    Some(ChangePileActionTension { pile_id: payload.pile_id.clone(), id: payload.id.clone(), new_tension: action.tension })
}
