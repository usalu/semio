//! ↩️ `change-pile-alpha-s` inverse: restores the previous `alpha_s`.

use crate::change_pile_alpha_s::ChangePileAlphaS;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileAlphaS, base: &En1997Snapshot) -> Option<crate::change_pile_alpha_s::ChangePileAlphaS> {
    match base.piles.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileAlphaS { id: payload.id.clone(), new_alpha_s: row.alpha_s }),
        None => None,
    }
}
