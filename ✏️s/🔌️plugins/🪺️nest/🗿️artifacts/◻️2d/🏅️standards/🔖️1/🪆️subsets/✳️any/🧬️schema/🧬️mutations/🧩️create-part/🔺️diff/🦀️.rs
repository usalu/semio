//! 🔺️ Sparse diff builder of `create-part`.

use crate::mutations::kind_restore::{restore_rows, Owner};
use crate::schema::snapshot::{validate_part, Nest2dRefusal, part, Nest2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::support::{duplicate, insert_part};

/// 🔮️ The document after the mutation, or the typed refusal.
pub fn successor(payload: &super::CreatePart, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    validate_part(&payload.part)?;
    if part(base, &payload.part.id).is_some() {
        return Err(duplicate(&payload.part.id));
    }
    let mut next = base.clone();
    insert_part(&mut next, payload.part.clone());
    restore_rows(&mut next, Owner::Part(&payload.part.id), &payload.placements, &payload.counterpart_sources)?;
    let mut keys: std::collections::BTreeSet<_> = next.placements.iter().map(|row| row.key()).chain(next.waiting_reservations.iter().cloned()).collect();
    for key in &payload.reservations { if key.part_id != payload.part.id || key.copy >= payload.part.quantity || !keys.insert(key.clone()) { return Err(Nest2dRefusal::new("mutation.conflict", "restored reservation is unavailable", "Reservierung kann nicht wiederhergestellt werden", payload.part.id.clone())); } }
    next.waiting_reservations.extend(payload.reservations.iter().cloned()); next.waiting_reservations.sort();
    Ok(next)
}
