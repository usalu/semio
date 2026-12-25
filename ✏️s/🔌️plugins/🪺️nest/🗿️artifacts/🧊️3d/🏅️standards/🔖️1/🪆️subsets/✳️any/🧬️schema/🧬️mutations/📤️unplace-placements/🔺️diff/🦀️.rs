//! 🔺️ Sparse delta of `unplace-placements`.

use crate::schema::mutations::{is_key, no_op, placement_outcome};
use crate::schema::snapshot::Nest3dSnapshot;
use crate::diff::Nest3dDiff;

pub fn diff(payload: &super::UnplacePlacements, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    let placements: Vec<_> = base.placements.iter().filter(|row| !payload.keys.iter().any(|key| is_key(row, key))).cloned().collect();
    if placements.len() == base.placements.len() {
        return no_op("No named placement exists.".to_string());
    }
    placement_outcome(base, placements, 0)
}
