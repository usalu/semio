//! 🔺️ Sparse diff builder for `PinSlot` — one id-keyed replacement at the slot's OWN index.

use crate::diff::{Wfc3dDiff, Wfc3dOptionalText, Wfc3dSlotPatch, Wfc3dSlotsDelta, Wfc3dSlotsModification};
use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::pin_slot::skipped_notice;

pub fn diff(payload: &super::PinSlot, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    let Some(index) = base.slots.iter().position(|slot| slot.id == payload.id) else {
        return protocol::MutationOutcome::empty().absorb_messages([skipped_notice([payload.id.as_str()], 1)]);
    };
    if !base.tiles.iter().any(|tile| tile.id == payload.tile_id) {
        return protocol::MutationOutcome::empty().absorb_messages([skipped_notice([payload.id.as_str()], 1)]);
    }
    let slot = &base.slots[index];
    if slot.pinned_tile_id.as_deref() == Some(payload.tile_id.as_str()) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Slot \"{}\" is already pinned to \"{}\".", payload.id, payload.tile_id));
    }
    if !slot.restricted_tile_ids.is_empty() && !slot.restricted_tile_ids.contains(&payload.tile_id) {
        return protocol::MutationOutcome::empty().absorb_messages([skipped_notice([payload.id.as_str()], 1)]);
    }
    protocol::MutationOutcome::new(Wfc3dDiff { slots: Wfc3dSlotsDelta { modified: vec![Wfc3dSlotsModification { id: slot.id.clone(), patch: Wfc3dSlotPatch { pinned_tile_id: Some(Wfc3dOptionalText { value: Some(payload.tile_id.clone()) }), ..Default::default() } }], ..Default::default() }, ..Default::default() })
}
