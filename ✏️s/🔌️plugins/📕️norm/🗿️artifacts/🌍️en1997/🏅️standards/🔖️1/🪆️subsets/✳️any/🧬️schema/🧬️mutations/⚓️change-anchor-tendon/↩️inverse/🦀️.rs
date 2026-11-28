//! ↩️ `change-anchor-tendon` inverse: restores the previous `tendon`.

use crate::change_anchor_tendon::ChangeAnchorTendon;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeAnchorTendon, base: &En1997Snapshot) -> Option<crate::change_anchor_tendon::ChangeAnchorTendon> {
    match base.anchors.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeAnchorTendon { id: payload.id.clone(), new_tendon: row.tendon }),
        None => None,
    }
}
