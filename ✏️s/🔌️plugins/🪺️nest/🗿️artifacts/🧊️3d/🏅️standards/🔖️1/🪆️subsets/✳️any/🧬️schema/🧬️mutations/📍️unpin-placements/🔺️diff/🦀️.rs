//! 🔺️ Sparse delta of `unpin-placements`.

use crate::schema::mutations::{is_key, no_op, placement_outcome};
use crate::schema::snapshot::{Placement3d, PlacementKey};
use crate::schema::snapshot::Nest3dSnapshot;
use crate::diff::Nest3dDiff;

pub fn diff(payload: &super::UnpinPlacements, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    let changes: Vec<PlacementKey> = base.placements.iter().filter(|row| row.pinned != false && payload.keys.iter().any(|key| is_key(row, key))).map(Placement3d::placement_key).collect();
    if changes.is_empty() {
        return no_op("No named placement changes.".to_string());
    }
    let placements = base.placements.iter().map(|row| Placement3d { pinned: if changes.iter().any(|key| is_key(row, key)) { false } else { row.pinned }, ..row.clone() }).collect();
    placement_outcome(base, placements, 0)
}
