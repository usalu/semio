//! 🔺️ Sparse diff builder for `CreateSlot` — a real id-keyed delta, never a whole-snapshot capture.

use crate::diff::{Wfc2dDiff, Wfc2dRow, Wfc2dSlotsDelta};
use crate::schema::snapshot::{Wfc2dSlot, Wfc2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::restrict_slot::canonical_tile_ids;

pub fn diff(payload: &super::CreateSlot, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
    if base.slots.iter().any(|slot| slot.id == payload.slot.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("A slot with id \"{}\" already exists.", payload.slot.id), [payload.slot.id.clone()]);
    }
    if payload.slot.width <= 0.0 || payload.slot.height <= 0.0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Slot \"{}\" must have a positive width and height.", payload.slot.id), [payload.slot.id.clone()]);
    }
    if let Some(pinned) = &payload.slot.pinned_tile_id {
        if !base.tiles.iter().any(|tile| &tile.id == pinned) {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("Slot \"{}\" pins unknown tile \"{}\".", payload.slot.id, pinned), [pinned.clone()]);
        }
    }
    if let Some(unknown) = payload.slot.allowed_tile_ids.iter().find(|id| !base.tiles.iter().any(|tile| &tile.id == *id)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Slot \"{}\" allows unknown tile \"{}\".", payload.slot.id, unknown), [unknown.clone()]);
    }
    let slot = Wfc2dSlot { allowed_tile_ids: canonical_tile_ids(payload.slot.allowed_tile_ids.clone()), ..payload.slot.clone() };
    protocol::MutationOutcome::new(Wfc2dDiff { slots: Wfc2dSlotsDelta::insertion(Wfc2dRow::insert_at(&base.slots, &slot), slot), ..Default::default() })
}
