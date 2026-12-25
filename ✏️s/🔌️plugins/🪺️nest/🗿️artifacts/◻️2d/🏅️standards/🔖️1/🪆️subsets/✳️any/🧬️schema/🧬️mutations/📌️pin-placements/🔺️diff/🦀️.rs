//! 🔺️ Sparse diff builder of `pin-placements`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dRefusal, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{pinning, outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::PinPlacements, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    pinning(base, &payload.keys, true)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::PinPlacements, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
