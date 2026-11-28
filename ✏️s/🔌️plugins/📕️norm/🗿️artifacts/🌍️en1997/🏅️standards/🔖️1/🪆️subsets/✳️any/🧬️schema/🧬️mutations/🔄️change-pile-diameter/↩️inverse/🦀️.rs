//! ↩️ `change-pile-diameter` inverse: restores the previous `diameter`.

use crate::change_pile_diameter::ChangePileDiameter;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileDiameter, base: &En1997Snapshot) -> Option<crate::change_pile_diameter::ChangePileDiameter> {
    match base.piles.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileDiameter { id: payload.id.clone(), new_diameter: row.diameter }),
        None => None,
    }
}
