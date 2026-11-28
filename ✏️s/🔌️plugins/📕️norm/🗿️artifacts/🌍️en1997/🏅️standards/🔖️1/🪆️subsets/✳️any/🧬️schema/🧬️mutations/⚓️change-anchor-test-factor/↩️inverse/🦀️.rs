//! ↩️ `change-anchor-test-factor` inverse: restores the previous `test_factor`.

use crate::change_anchor_test_factor::ChangeAnchorTestFactor;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeAnchorTestFactor, base: &En1997Snapshot) -> Option<crate::change_anchor_test_factor::ChangeAnchorTestFactor> {
    match base.anchors.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeAnchorTestFactor { id: payload.id.clone(), new_test_factor: row.test_factor }),
        None => None,
    }
}
