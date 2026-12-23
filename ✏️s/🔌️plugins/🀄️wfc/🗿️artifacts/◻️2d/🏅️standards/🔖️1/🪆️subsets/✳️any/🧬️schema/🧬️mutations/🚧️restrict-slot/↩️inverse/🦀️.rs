//! ↩️ Inverse for `RestrictSlot` — built from a real BASE lookup, so a target the base never held
//! yields an empty inverse (nothing to undo) rather than a fabricated one.

use crate::schema::snapshot::Wfc2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::pin_slot::pin_slot;
use crate::standards::v1::subsets::any::schema::mutations::restrict_slot::restrict_slot;

pub fn inverse<Op>(payload: &super::RestrictSlot, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot> + From<crate::standards::v1::subsets::any::schema::mutations::pin_slot::PinSlot>,
{
    let tile_ids = super::canonical_tile_ids(payload.tile_ids.clone());
    let Some(slot) = base.slots.iter().find(|slot| slot.id == payload.id && tile_ids.iter().all(|id| base.tiles.iter().any(|tile| &tile.id == id))) else {
        return Ok(Vec::new());
    };
    let released = slot.pinned_tile_id.as_ref().filter(|pin| !tile_ids.is_empty() && !tile_ids.contains(pin));
    Ok(released.map(|pin| pin_slot(slot.id.clone(), pin.clone())).into_iter().chain([restrict_slot(slot.id.clone(), slot.allowed_tile_ids.clone())]).collect())
}
