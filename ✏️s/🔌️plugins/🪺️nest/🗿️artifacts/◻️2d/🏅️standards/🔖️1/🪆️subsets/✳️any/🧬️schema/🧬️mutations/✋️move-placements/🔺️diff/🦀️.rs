//! 🔺️ Sparse diff builder of `move-placements`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dRefusal, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{check_placements, upsert, outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::MovePlacements, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    check_placements(base, &payload.placements)?;
    let mut next = base.clone();
    for placement in &payload.placements {
        upsert(&mut next, placement.clone());
    }
    Ok(next)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::MovePlacements, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
