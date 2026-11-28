//! ↩️ `change-pile-hammer-efficiency` inverse: restores the previous `hammer_efficiency`.

use crate::change_pile_hammer_efficiency::ChangePileHammerEfficiency;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileHammerEfficiency, base: &En1997Snapshot) -> Option<crate::change_pile_hammer_efficiency::ChangePileHammerEfficiency> {
    match base.piles.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileHammerEfficiency { id: payload.id.clone(), new_hammer_efficiency: row.hammer_efficiency }),
        None => None,
    }
}
