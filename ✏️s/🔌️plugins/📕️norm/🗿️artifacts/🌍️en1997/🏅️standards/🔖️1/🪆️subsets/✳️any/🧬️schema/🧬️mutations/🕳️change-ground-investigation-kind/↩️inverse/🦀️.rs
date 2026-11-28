//! ↩️ `change-ground-investigation-kind` inverse: restores the previous `kind`.

use crate::change_ground_investigation_kind::ChangeGroundInvestigationKind;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeGroundInvestigationKind, base: &En1997Snapshot) -> Option<crate::change_ground_investigation_kind::ChangeGroundInvestigationKind> {
    match base.investigations.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeGroundInvestigationKind { id: payload.id.clone(), new_kind: row.kind }),
        None => None,
    }
}
