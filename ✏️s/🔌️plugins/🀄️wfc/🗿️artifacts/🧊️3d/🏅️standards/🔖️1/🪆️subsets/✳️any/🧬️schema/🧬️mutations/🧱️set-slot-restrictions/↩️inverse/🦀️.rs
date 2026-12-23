//! ↩️ Inverse for `SetSlotRestrictions` — the prior restriction of every slot that moves, then the pins the restriction
//! released. Inverses run from last to first, so restrictions return before pins.

use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::pinning;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::restricting;

pub fn inverse<Op>(payload: &super::SetSlotRestrictions, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions> + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins>,
{
    let Ok(listed) = payload.listed(base) else {
        return Ok(Vec::new());
    };
    let tiles: std::collections::HashSet<&str> = base.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let moves: Vec<(usize, &Vec<String>)> = base
        .slots
        .iter()
        .enumerate()
        .filter_map(|(at, slot)| listed.get(slot.id.as_str()).filter(|tile_ids| tile_ids.iter().all(|tile| tiles.contains(tile.as_str())) && &slot.restricted_tile_ids != *tile_ids).map(|tile_ids| (at, tile_ids)))
        .collect();
    let released = moves.iter().filter_map(|(at, tile_ids)| base.slots[*at].pinned_tile_id.as_deref().filter(|pin| !tile_ids.is_empty() && !tile_ids.iter().any(|tile| tile == pin)).map(|pin| (*at, Some(pin))));
    let pins: Option<Op> = pinning(base, released);
    let restrictions: Option<Op> = restricting(base, moves.iter().map(|(at, _)| (*at, base.slots[*at].restricted_tile_ids.as_slice())));
    Ok(pins.into_iter().chain(restrictions).collect())
}
