//! ↩️ `change-pile-action-category` inverse: restores the previous `category`.

use crate::change_pile_action_category::ChangePileActionCategory;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileActionCategory, base: &En1997Snapshot) -> Option<ChangePileActionCategory> {
    let action = base.piles.iter().find(|row| row.id == payload.pile_id)?.variable_actions.iter().find(|row| row.id == payload.id)?;
    Some(ChangePileActionCategory { pile_id: payload.pile_id.clone(), id: payload.id.clone(), new_category: action.category })
}
