//! 🔺️ Sparse delta of `set-placements`.

use crate::schema::mutations::{admitted, invalid, placement_outcome, sort_placements};
use crate::schema::snapshot::Nest3dSnapshot;
use crate::diff::Nest3dDiff;

pub fn diff(payload: &super::SetPlacements, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    let (rows, skipped) = match admitted(base, &payload.placements) {
        Ok(rows) => rows,
        Err(reason) => return invalid(reason, "placements"),
    };
    let mut placements: Vec<_> = rows.into_iter().cloned().collect();
    sort_placements(&mut placements);
    placement_outcome(base, placements, skipped)
}
