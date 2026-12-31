//! 🔺️ Sparse diff builder of `delete-part`.

use crate::mutations::kind_restore::{check_delete, Owner};
use crate::schema::snapshot::{Nest2dRefusal, part, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{missing_part};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::DeletePart, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    let current = part(base, &payload.id).ok_or_else(|| missing_part(&payload.id))?;
    let actual: Vec<_> = base.waiting_reservations.iter().filter(|key| key.part_id == payload.id).cloned().collect();
    if payload.expected.is_some() != payload.expected_reservations.is_some() { return Err(Nest2dRefusal::new("mutation.conflict", "reservation guard is missing", "Reservierungsschutz fehlt", payload.id.clone())); }
    if let Some(expected) = &payload.expected_reservations { let mut expected = expected.clone(); expected.sort(); if expected != actual { return Err(Nest2dRefusal::new("mutation.conflict", "reservations changed", "Reservierungen wurden geändert", payload.id.clone())); } }
    check_delete(current, payload.expected.as_ref(), payload.expected_placements.as_deref(), base, Owner::Part(&payload.id), &payload.id)?;
    let mut next = base.clone();
    next.parts.retain(|part| part.id != payload.id);
    next.waiting_reservations.retain(|key| key.part_id != payload.id);
    next.placements.retain(|placement| placement.part_id != payload.id);
    Ok(next)
}
