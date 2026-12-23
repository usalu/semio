//! 🔺️ Sparse diff builder for `UnpinCell` — an id-keyed delta over `Grid3dSnapshot`, never a
//! whole-snapshot capture.

use crate::diff::{skipped_cell, Grid3dDiff, Grid3dPinnedDelta};
use crate::schema::snapshot::*;

pub fn diff(payload: &super::UnpinCell, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    let key = cell_key(payload.x, payload.y, payload.z);
    if pinned_index(base, payload.x, payload.y, payload.z).is_none() {
        return skipped_cell(key.clone(), &format!("Cell {key} carries no pin."), &format!("Die Zelle {key} ist nicht angeheftet."));
    }
    protocol::MutationOutcome::new(Grid3dDiff { pinned: Grid3dPinnedDelta::removal(&base.pinned, base.pinned.iter().position(|row| protocol::list_delta::Keyed::key(row) == key).unwrap_or(usize::MAX)), ..Default::default() })
}
