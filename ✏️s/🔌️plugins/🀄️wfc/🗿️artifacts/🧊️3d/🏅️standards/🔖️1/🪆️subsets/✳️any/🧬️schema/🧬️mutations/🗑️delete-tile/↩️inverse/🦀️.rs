//! ↩️ Inverse for `DeleteTile` — recreates the tile, then every rule the delete cascaded away at its
//! own BASE position, then every pin it released and every restriction it narrowed — single-slot steps of this same
//! vocabulary for a few slots, one packed step each beyond that, so the undo of a widely used tile stays within one edit.

use crate::standards::v1::subsets::any::schema::mutations::create_rule::create_rule;
use crate::standards::v1::subsets::any::schema::mutations::create_tile::create_tile;
use crate::standards::v1::subsets::any::schema::mutations::pin_slot::pin_slot;
use crate::standards::v1::subsets::any::schema::mutations::restrict_slot::restrict_slot;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::{set_slot_pins, KEEP_PIN};
use crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::WFC_3D_SLOT_EDIT_LEAVES;
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest};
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
        for (at, slot) in base.slots.iter().enumerate() {
            if pinned(at) {
                restore.push(pin_slot(slot.id.clone(), payload.id.clone()));
            }
            if restricted(at) {
                restore.push(restrict_slot(slot.id.clone(), slot.restricted_tile_ids.clone()));
            }
        }
    } else {
        if (0..base.slots.len()).any(pinned) {
            let word = u16::try_from(index).map_err(|_| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "A tile index does not fit a slot word."))?;
            restore.push(set_slot_pins(slot_layout_digest(base), pack_slot_words(&(0..base.slots.len()).map(|at| if pinned(at) { word } else { KEEP_PIN }).collect::<Vec<_>>())));
        }
        restore.extend(crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::inverse::restoring::<Op>(base, restricted)?);
    }
    restore.reverse();
    Ok(restore)
}
