//! ↩️ Inverse for `RestrictSlot` — restores the slot's PRIOR restriction list and then the pin the new one released.
//! Inverses run from last to first, so the restriction returns before the pin.

use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::pin_slot::pin_slot;
use crate::standards::v1::subsets::any::schema::mutations::restrict_slot::restrict_slot;

pub fn inverse<Op>(payload: &super::RestrictSlot, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot> + From<crate::standards::v1::subsets::any::schema::mutations::pin_slot::PinSlot>,
{
    let Some(slot) = base.slots.iter().find(|slot| slot.id == payload.id) else {
        return Ok(Vec::new());
    };
    let tile_ids = super::canonical_tile_ids(payload.tile_ids.clone());
    let released = slot.pinned_tile_id.as_ref().filter(|pin| !tile_ids.is_empty() && !tile_ids.contains(pin));
    Ok(released.map(|pin| pin_slot(slot.id.clone(), pin.clone())).into_iter().chain([restrict_slot(slot.id.clone(), slot.restricted_tile_ids.clone())]).collect())
}
