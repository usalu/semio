//! ↩️ `change-pile-action-compression` inverse: restores the previous `compression`.

use crate::change_pile_action_compression::ChangePileActionCompression;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileActionCompression, base: &En1997Snapshot) -> Option<ChangePileActionCompression> {
    let action = base.piles.iter().find(|row| row.id == payload.pile_id)?.variable_actions.iter().find(|row| row.id == payload.id)?;
    Some(ChangePileActionCompression { pile_id: payload.pile_id.clone(), id: payload.id.clone(), new_compression: action.compression })
}
