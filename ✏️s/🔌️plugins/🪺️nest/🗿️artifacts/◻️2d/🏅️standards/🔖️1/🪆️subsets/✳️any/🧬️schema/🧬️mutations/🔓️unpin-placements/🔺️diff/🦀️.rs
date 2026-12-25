//! 🔺️ Sparse diff builder of `unpin-placements`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dRefusal, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{pinning, outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::UnpinPlacements, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    pinning(base, &payload.keys, false)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::UnpinPlacements, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
