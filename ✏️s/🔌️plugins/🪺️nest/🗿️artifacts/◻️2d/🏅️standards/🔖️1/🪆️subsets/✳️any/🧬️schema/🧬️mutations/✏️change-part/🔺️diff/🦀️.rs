//! 🔺️ Sparse diff builder of `change-part`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_part, Nest2dRefusal, part, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{missing_part, insert_part, outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::ChangePart, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    validate_part(&payload.part)?;
    if part(base, &payload.part.id).is_none() {
        return Err(missing_part(&payload.part.id));
    }
    let mut next = base.clone();
    next.parts.retain(|part| part.id != payload.part.id);
    insert_part(&mut next, payload.part.clone());
    next.placements.retain(|placement| placement.part_id != payload.part.id || placement.copy < payload.part.quantity);
    Ok(next)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::ChangePart, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
