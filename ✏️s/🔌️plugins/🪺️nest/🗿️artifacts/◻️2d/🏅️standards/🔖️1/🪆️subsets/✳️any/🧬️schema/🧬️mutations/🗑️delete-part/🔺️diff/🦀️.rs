//! 🔺️ Sparse diff builder of `delete-part`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dRefusal, part, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{missing_part, outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::DeletePart, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    if part(base, &payload.id).is_none() {
        return Err(missing_part(&payload.id));
    }
    let mut next = base.clone();
    next.parts.retain(|part| part.id != payload.id);
    next.placements.retain(|placement| placement.part_id != payload.id);
    Ok(next)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::DeletePart, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
