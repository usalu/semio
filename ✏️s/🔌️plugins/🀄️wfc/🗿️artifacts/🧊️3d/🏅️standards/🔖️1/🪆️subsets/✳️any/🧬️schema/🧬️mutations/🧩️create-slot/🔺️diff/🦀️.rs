//! 🔺️ Sparse diff builder for `CreateSlot` — a real id-keyed upsert into `slots`.

use crate::diff::{Wfc3dDiff, Wfc3dRow, Wfc3dSlotsDelta};
use crate::schema::snapshot::Wfc3dSnapshot;

pub fn diff(payload: &super::CreateSlot, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    if base.slots.iter().any(|slot| slot.id == payload.slot.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("A slot with id \"{}\" already exists.", payload.slot.id), [payload.slot.id.clone()]);
    }
    if payload.slot.width <= 0.0 || payload.slot.height <= 0.0 || payload.slot.depth <= 0.0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Slot \"{}\" must have a positive width, height and depth.", payload.slot.id), [payload.slot.id.clone()]);
    }
    if let Some(pinned) = &payload.slot.pinned_tile_id {
        if !base.tiles.iter().any(|tile| &tile.id == pinned) {
            return protocol::MutationOutcome::error("mutation.target-missing", format!("Slot \"{}\" pins unknown tile \"{}\".", payload.slot.id, pinned), [pinned.clone()]);
        }
    }
    if !payload.slot.restricted_tile_ids.windows(2).all(|pair| pair[0] < pair[1]) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Slot \"{}\" must list its restricted tiles sorted and unique.", payload.slot.id), [payload.slot.id.clone()]);
    }
    if let Some(unknown) = payload.slot.restricted_tile_ids.iter().find(|id| !base.tiles.iter().any(|tile| &tile.id == *id)) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Slot \"{}\" is restricted to unknown tile \"{}\".", payload.slot.id, unknown), [unknown.clone()]);
    }
    let canonical = crate::schema::snapshot::canonical_slot_index(base, &payload.slot.id);
    if payload.index != canonical {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Slot \"{}\" must be inserted at its canonical position {canonical}, not {}.", payload.slot.id, payload.index), [payload.slot.id.clone()]);
    }
    protocol::MutationOutcome::new(Wfc3dDiff { slots: Wfc3dSlotsDelta::insertion(Wfc3dRow::insert_at(&base.slots, &payload.slot), payload.slot.clone()), ..Default::default() })
}
