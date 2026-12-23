//! 🔺️ Sparse diff builder for `RestrictSlot` — a real id-keyed delta, never a whole-snapshot capture.

use crate::diff::{Wfc2dDiff, Wfc2dSlotPatch, Wfc2dSlotsDelta, Wfc2dSlotsModification};
use crate::schema::snapshot::Wfc2dSnapshot;

pub fn diff(payload: &super::RestrictSlot, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
    let Some(slot) = base.slots.iter().find(|slot| slot.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Slot \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    let tile_ids = super::canonical_tile_ids(payload.tile_ids.clone());
    if let Some(unknown) = tile_ids.iter().find(|id| !base.tiles.iter().any(|tile| &tile.id == *id)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Tile \"{unknown}\" does not exist."), [unknown.clone()]);
    }
    if slot.allowed_tile_ids == tile_ids {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Slot \"{}\" already allows exactly these tiles.", payload.id));
    }
    protocol::MutationOutcome::new(Wfc2dDiff { slots: Wfc2dSlotsDelta { modified: vec![Wfc2dSlotsModification { id: slot.id.clone(), patch: Wfc2dSlotPatch { allowed_tile_ids: Some(tile_ids), ..Default::default() } }], ..Default::default() }, ..Default::default() })
}
