//! ↩️ `change-ground-investigation-depth` inverse: restores the previous `depth`.

use crate::change_ground_investigation_depth::ChangeGroundInvestigationDepth;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeGroundInvestigationDepth, base: &En1997Snapshot) -> Option<crate::change_ground_investigation_depth::ChangeGroundInvestigationDepth> {
    match base.investigations.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeGroundInvestigationDepth { id: payload.id.clone(), new_depth: row.depth }),
        None => None,
    }
}
