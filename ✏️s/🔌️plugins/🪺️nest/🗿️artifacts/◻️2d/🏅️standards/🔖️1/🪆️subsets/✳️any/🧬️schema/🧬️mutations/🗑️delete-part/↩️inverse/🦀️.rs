//! ↩️ An atomic restoration of the deleted kind and its placements.

use crate::mutations::{create_part::CreatePart, kind_restore::Owner, support::missing_part};
use crate::schema::snapshot::{part, Nest2dRefusal, Nest2dSnapshot};

pub(super) fn leaf(payload: &super::DeletePart, base: &Nest2dSnapshot) -> Result<CreatePart, Nest2dRefusal> {
    let part = part(base, &payload.id).ok_or_else(|| missing_part(&payload.id))?.clone();
    let owner = Owner::Part(&payload.id);
    let placements = owner.rows(base);
    let counterpart_sources = owner.counterpart_sources(base, &placements)?;
    let reservations = base.waiting_reservations.iter().filter(|key| key.part_id == payload.id).cloned().collect();
    Ok(CreatePart { part, placements, reservations, counterpart_sources })
}
