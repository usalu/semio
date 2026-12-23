//! 🔺️ Sparse diff builder for `RestrictSlot` — one id-keyed patch setting the slot's whole canonical restriction list.

use crate::diff::{Wfc3dDiff, Wfc3dOptionalText, Wfc3dSlotPatch, Wfc3dSlotsDelta, Wfc3dSlotsModification};
use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::pin_slot::skipped_notice;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::released_notice;

pub fn diff(payload: &super::RestrictSlot, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    let Some(slot) = base.slots.iter().find(|slot| slot.id == payload.id) else {
        return protocol::MutationOutcome::empty().absorb_messages([skipped_notice([payload.id.as_str()], 1)]);
    };
    let tile_ids = super::canonical_tile_ids(payload.tile_ids.clone());
    if let Some(unknown) = tile_ids.iter().find(|id| !base.tiles.iter().any(|tile| &tile.id == *id)) {
        return protocol::MutationOutcome::empty().absorb_messages([skipped_notice([payload.id.as_str()], 1)]);
    }
    if slot.restricted_tile_ids == tile_ids {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Slot \"{}\" already has this restriction.", payload.id));
    }
    let releases = !tile_ids.is_empty() && slot.pinned_tile_id.as_ref().is_some_and(|pin| !tile_ids.contains(pin));
    let outcome = protocol::MutationOutcome::new(Wfc3dDiff { slots: Wfc3dSlotsDelta { modified: vec![Wfc3dSlotsModification { id: slot.id.clone(), patch: Wfc3dSlotPatch { restricted_tile_ids: Some(tile_ids), pinned_tile_id: releases.then_some(Wfc3dOptionalText { value: None }), ..Default::default() } }], ..Default::default() }, ..Default::default() });
    if releases {
        outcome.absorb_messages([released_notice([slot.id.as_str()])])
    } else {
        outcome
    }
}
