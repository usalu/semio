//! ↩️ `change-anchor-fixed-diameter` inverse: restores the previous `fixed_diameter`.

use crate::change_anchor_fixed_diameter::ChangeAnchorFixedDiameter;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeAnchorFixedDiameter, base: &En1997Snapshot) -> Option<crate::change_anchor_fixed_diameter::ChangeAnchorFixedDiameter> {
    match base.anchors.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeAnchorFixedDiameter { id: payload.id.clone(), new_fixed_diameter: row.fixed_diameter }),
        None => None,
    }
}
