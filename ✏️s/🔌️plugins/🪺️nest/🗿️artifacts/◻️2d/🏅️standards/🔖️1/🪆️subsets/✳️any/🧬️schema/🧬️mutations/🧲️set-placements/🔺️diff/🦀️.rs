//! 🔺️ Sparse diff builder of `set-placements`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dRefusal, Nest2dPlacement, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{check_placements, outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::SetPlacements, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    check_placements(base, &payload.placements)?;
    let mut next = base.clone();
    next.placements = payload.placements.clone();
    next.placements.sort_by_key(Nest2dPlacement::key);
    Ok(next)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::SetPlacements, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
