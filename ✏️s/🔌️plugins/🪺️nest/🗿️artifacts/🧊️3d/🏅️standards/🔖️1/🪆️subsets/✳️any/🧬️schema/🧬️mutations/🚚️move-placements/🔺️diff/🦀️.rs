//! 🔺️ Sparse delta of `move-placements`.

use crate::schema::mutations::{admitted, invalid, placement_outcome, same_key, sort_placements};
use crate::schema::snapshot::Nest3dSnapshot;
use crate::diff::Nest3dDiff;

pub fn diff(payload: &super::MovePlacements, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
    let (rows, skipped) = match admitted(base, &payload.placements) {
        Ok(rows) => rows,
        Err(reason) => return invalid(reason, "placements"),
    };
    let mut placements: Vec<_> = base.placements.iter().filter(|old| !rows.iter().any(|row| same_key(old, row))).cloned().collect();
    placements.extend(rows.into_iter().cloned());
    sort_placements(&mut placements);
    let staged = payload.placements.iter().filter(|row| row.container_id.is_empty() && base.part(&row.part_id).is_some_and(|part| row.copy < part.quantity)).count();
    placement_outcome(base, placements, skipped.saturating_sub(staged))
}
