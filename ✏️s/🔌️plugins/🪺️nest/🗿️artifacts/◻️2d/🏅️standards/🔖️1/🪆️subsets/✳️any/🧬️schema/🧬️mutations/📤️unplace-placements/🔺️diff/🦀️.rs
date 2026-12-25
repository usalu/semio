//! 🔺️ Sparse diff builder of `unplace-placements`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dRefusal, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{check_keys, outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::UnplacePlacements, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    check_keys(base, &payload.keys)?;
    let mut next = base.clone();
    next.placements.retain(|placement| !payload.keys.contains(&placement.key()));
    Ok(next)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::UnplacePlacements, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
