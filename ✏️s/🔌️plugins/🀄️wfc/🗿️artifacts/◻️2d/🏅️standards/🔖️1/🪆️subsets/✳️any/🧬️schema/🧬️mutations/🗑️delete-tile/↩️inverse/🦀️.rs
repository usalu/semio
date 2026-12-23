//! ↩️ Inverse for `DeleteTile` — built from a real BASE lookup, so a target the base never held
//! yields an empty inverse (nothing to undo) rather than a fabricated one. A few released pins and narrowed restrictions
//! come back as single-slot steps, more as one packed step each, so the undo of a widely used tile stays within one edit.

use crate::standards::v1::subsets::any::schema::mutations::create_rule::create_rule;
use crate::standards::v1::subsets::any::schema::mutations::create_tile::create_tile;
use crate::standards::v1::subsets::any::schema::mutations::pin_slot::pin_slot;
use crate::standards::v1::subsets::any::schema::mutations::restrict_slot::restrict_slot;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::{set_slot_pins, KEEP_PIN};
use crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::WFC_2D_SLOT_EDIT_LEAVES;
use crate::schema::snapshot::{pack_slot_words, slot_layout_digest};
use crate::schema::snapshot::Wfc2dSnapshot;

pub fn inverse<Op>(payload: &super::DeleteTile, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::create_rule::CreateRule> + From<crate::standards::v1::subsets::any::schema::mutations::create_tile::CreateTile> + From<crate::standards::v1::subsets::any::schema::mutations::pin_slot::PinSlot> + From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot> + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins> + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions>,
{
    let Some(index) = base.tiles.iter().position(|tile| tile.id == payload.id) else {
        return Ok(Vec::new());
    };
    let mut restore = vec![create_tile(base.tiles[index].clone())];
    for rule in &base.rules {
        if rule.tile_a_id == payload.id || rule.tile_b_id == payload.id {
            restore.push(create_rule(rule.clone()));
        }
    }
    let pinned = |at: usize| base.slots[at].pinned_tile_id.as_deref() == Some(payload.id.as_str());
    let narrowed = |at: usize| base.slots[at].allowed_tile_ids.contains(&payload.id);
    let changes: usize = (0..base.slots.len()).map(|at| usize::from(pinned(at)) + usize::from(narrowed(at))).sum();
    if changes <= WFC_2D_SLOT_EDIT_LEAVES {
        restore.extend((0..base.slots.len()).filter(|at| pinned(*at)).map(|at| pin_slot(base.slots[at].id.clone(), payload.id.clone())));
        restore.extend((0..base.slots.len()).filter(|at| narrowed(*at)).map(|at| restrict_slot(base.slots[at].id.clone(), base.slots[at].allowed_tile_ids.clone())));
    } else {
        if (0..base.slots.len()).any(pinned) {
            let word = u16::try_from(index).map_err(|_| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "A tile index does not fit a slot word."))?;
            restore.push(set_slot_pins(slot_layout_digest(base), pack_slot_words(&(0..base.slots.len()).map(|at| if pinned(at) { word } else { KEEP_PIN }).collect::<Vec<_>>())));
        }
        restore.extend(crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::inverse::restoring::<Op>(base, narrowed)?);
    }
    restore.reverse();
    Ok(restore)
}
