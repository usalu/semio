//! ↩️ Inverse for `SetSlotPins` — the same mutation naming only the slots that move, with their prior pins.

use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::pinning;

pub fn inverse<Op>(payload: &super::SetSlotPins, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins>,
{
    let Ok(listed) = payload.listed(base) else {
        return Ok(Vec::new());
    };
    let tiles: std::collections::HashSet<&str> = base.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let moves = base.slots.iter().enumerate().filter(|(_, slot)| listed.get(slot.id.as_str()).is_some_and(|pin| pin.is_none_or(|tile| tiles.contains(tile) && (slot.restricted_tile_ids.is_empty() || slot.restricted_tile_ids.iter().any(|allowed| allowed == tile))) && slot.pinned_tile_id.as_deref() != *pin));
    Ok(pinning(base, moves.map(|(at, slot)| (at, slot.pinned_tile_id.as_deref()))).into_iter().collect())
}
