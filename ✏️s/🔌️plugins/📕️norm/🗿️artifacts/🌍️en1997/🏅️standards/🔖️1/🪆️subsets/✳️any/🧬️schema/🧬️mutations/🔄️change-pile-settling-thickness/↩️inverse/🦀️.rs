//! ↩️ `change-pile-settling-thickness` inverse: restores the previous `settling_thickness`.

use crate::change_pile_settling_thickness::ChangePileSettlingThickness;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileSettlingThickness, base: &En1997Snapshot) -> Option<crate::change_pile_settling_thickness::ChangePileSettlingThickness> {
    match base.piles.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileSettlingThickness { id: payload.id.clone(), new_settling_thickness: row.settling_thickness }),
        None => None,
    }
}
