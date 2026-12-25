//! 🔺️ Sparse diff builder of `create-part`.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_part, Nest2dRefusal, part, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{duplicate, insert_part, outcome};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::CreatePart, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    validate_part(&payload.part)?;
    if part(base, &payload.part.id).is_some() {
        return Err(duplicate(&payload.part.id));
    }
    let mut next = base.clone();
    insert_part(&mut next, payload.part.clone());
    Ok(next)
}

/// 🔺️ The delta the mutation applies.
pub fn diff(payload: &super::CreatePart, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    outcome(base, successor(payload, base))
}
