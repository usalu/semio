//! ↩️ Inverse for `DeleteTile` — recreates the tile, then every rule the delete cascaded away at its
//! own BASE position, then every restriction it narrowed and then every pin it released — single-slot steps of this same
//! vocabulary for a few slots, one packed step each beyond that, so the undo of a widely used tile stays within one edit.

use crate::standards::v1::subsets::any::schema::mutations::create_rule::create_rule;
use crate::standards::v1::subsets::any::schema::mutations::create_tile::create_tile;
use crate::standards::v1::subsets::any::schema::mutations::pin_slot::pin_slot;
use crate::standards::v1::subsets::any::schema::mutations::restrict_slot::restrict_slot;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::pinning;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::{restricting, WFC_3D_SLOT_EDIT_LEAVES};
use crate::schema::snapshot::Wfc3dSnapshot;

pub fn inverse<Op>(payload: &super::DeleteTile, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::create_rule::CreateRule> + From<crate::standards::v1::subsets::any::schema::mutations::create_tile::CreateTile> + From<crate::standards::v1::subsets::any::schema::mutations::pin_slot::PinSlot> + From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot> + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins> + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions>,
{
    let Some(index) = base.tiles.iter().position(|tile| tile.id == payload.id) else {
        return Ok(Vec::new());
    };
    let mut restore = vec![create_tile(index, base.tiles[index].clone())];
    for (rule_index, rule) in base.rules.iter().enumerate() {
        if rule.tile_a_id == payload.id || rule.tile_b_id == payload.id {
            restore.push(create_rule(rule_index, rule.clone()));
        }
    }
    let pinned = |at: usize| base.slots[at].pinned_tile_id.as_deref() == Some(payload.id.as_str());
    let restricted = |at: usize| base.slots[at].restricted_tile_ids.contains(&payload.id);
    let changes = (0..base.slots.len()).map(|at| usize::from(pinned(at)) + usize::from(restricted(at))).sum::<usize>();
    if changes <= WFC_3D_SLOT_EDIT_LEAVES {
        restore.extend(base.slots.iter().enumerate().filter(|(at, _)| restricted(*at)).map(|(_, slot)| restrict_slot(slot.id.clone(), slot.restricted_tile_ids.clone())));
        restore.extend(base.slots.iter().enumerate().filter(|(at, _)| pinned(*at)).map(|(_, slot)| pin_slot(slot.id.clone(), payload.id.clone())));
    } else {
        restore.extend(restricting::<Op>(base, (0..base.slots.len()).filter(|at| restricted(*at)).map(|at| (at, base.slots[at].restricted_tile_ids.as_slice()))));
        restore.extend(pinning::<Op>(base, (0..base.slots.len()).filter(|at| pinned(*at)).map(|at| (at, Some(payload.id.as_str())))));
    }
    restore.reverse();
    Ok(restore)
}
