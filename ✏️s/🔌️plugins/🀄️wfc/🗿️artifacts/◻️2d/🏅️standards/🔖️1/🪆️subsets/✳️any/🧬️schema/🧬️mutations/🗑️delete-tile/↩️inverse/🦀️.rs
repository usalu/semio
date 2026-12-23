//! ↩️ Inverse for `DeleteTile` — built from a real BASE lookup, so a target the base never held
//! yields an empty inverse (nothing to undo) rather than a fabricated one. A few released pins and narrowed restrictions
//! come back as single-slot steps, more as one packed step each, so the undo of a widely used tile stays within one edit. Restrictions come back before pins,
//! since a slot takes no pin its restriction excludes.

use crate::standards::v1::subsets::any::schema::mutations::create_rule::create_rule;
use crate::standards::v1::subsets::any::schema::mutations::create_tile::create_tile;
use crate::standards::v1::subsets::any::schema::mutations::pin_slot::pin_slot;
use crate::standards::v1::subsets::any::schema::mutations::restrict_slot::restrict_slot;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::pinning;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::{restricting, WFC_2D_SLOT_EDIT_LEAVES};
use crate::schema::snapshot::{Wfc2dSlot, Wfc2dSnapshot};

pub fn inverse<Op>(payload: &super::DeleteTile, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::create_rule::CreateRule> + From<crate::standards::v1::subsets::any::schema::mutations::create_tile::CreateTile> + From<crate::standards::v1::subsets::any::schema::mutations::pin_slot::PinSlot> + From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot> + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins> + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions>,
{
    let Some(tile) = base.tiles.iter().find(|tile| tile.id == payload.id) else {
        return Ok(Vec::new());
    };
    let mut restore = vec![create_tile(tile.clone())];
    for rule in &base.rules {
        if rule.tile_a_id == payload.id || rule.tile_b_id == payload.id {
            restore.push(create_rule(rule.clone()));
        }
    }
    let pinned = |slot: &&Wfc2dSlot| slot.pinned_tile_id.as_deref() == Some(payload.id.as_str());
    let narrowed = |slot: &Wfc2dSlot| slot.allowed_tile_ids.contains(&payload.id);
    let changes: usize = base.slots.iter().map(|slot| usize::from(pinned(&slot)) + usize::from(narrowed(slot))).sum();
    if changes <= WFC_2D_SLOT_EDIT_LEAVES {
        restore.extend(base.slots.iter().filter(|slot| narrowed(slot)).map(|slot| restrict_slot(slot.id.clone(), slot.allowed_tile_ids.clone())));
        restore.extend(base.slots.iter().filter(pinned).map(|slot| pin_slot(slot.id.clone(), payload.id.clone())));
    } else {
        restore.extend(restricting::<Op>(base, base.slots.iter().enumerate().filter(|(_, slot)| narrowed(slot)).map(|(at, slot)| (at, slot.allowed_tile_ids.as_slice()))));
        restore.extend(pinning::<Op>(base, base.slots.iter().enumerate().filter(|(_, slot)| pinned(slot)).map(|(at, _)| (at, Some(payload.id.as_str())))));
    }
    restore.reverse();
    Ok(restore)
}
