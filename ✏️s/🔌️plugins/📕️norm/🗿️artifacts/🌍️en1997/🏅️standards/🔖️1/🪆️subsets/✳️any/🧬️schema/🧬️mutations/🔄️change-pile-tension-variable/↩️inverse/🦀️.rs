//! ↩️ `change-pile-tension-variable` inverse: restores the previous `tension_variable`.

use crate::change_pile_tension_variable::ChangePileTensionVariable;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileTensionVariable, base: &En1997Snapshot) -> Option<crate::change_pile_tension_variable::ChangePileTensionVariable> {
    match base.piles.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileTensionVariable { id: payload.id.clone(), new_tension_variable: row.tension_variable }),
        None => None,
    }
}
