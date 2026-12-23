//! 🔺️ Sparse diff builder for `RestrictSlot` — one id-keyed patch setting the slot's whole canonical restriction list.

use crate::diff::{Wfc3dDiff, Wfc3dSlotPatch, Wfc3dSlotsDelta, Wfc3dSlotsModification};
use crate::schema::snapshot::Wfc3dSnapshot;

pub fn diff(payload: &super::RestrictSlot, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    let Some(slot) = base.slots.iter().find(|slot| slot.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Slot \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    let tile_ids = super::canonical_tile_ids(payload.tile_ids.clone());
    if let Some(unknown) = tile_ids.iter().find(|id| !base.tiles.iter().any(|tile| &tile.id == *id)) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Tile \"{unknown}\" does not exist."), [unknown.clone()]);
    }
    if slot.restricted_tile_ids == tile_ids {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Slot \"{}\" already has this restriction.", payload.id));
    }
    protocol::MutationOutcome::new(Wfc3dDiff { slots: Wfc3dSlotsDelta { modified: vec![Wfc3dSlotsModification { id: slot.id.clone(), patch: Wfc3dSlotPatch { restricted_tile_ids: Some(tile_ids), ..Default::default() } }], ..Default::default() }, ..Default::default() })
}
