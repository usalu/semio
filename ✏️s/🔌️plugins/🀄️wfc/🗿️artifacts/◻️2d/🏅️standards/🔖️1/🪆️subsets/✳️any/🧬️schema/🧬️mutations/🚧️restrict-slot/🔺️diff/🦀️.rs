//! 🔺️ Sparse diff builder for `RestrictSlot` — a real id-keyed delta, never a whole-snapshot capture.

use crate::diff::{Wfc2dDiff, Wfc2dOptionalText, Wfc2dSlotPatch, Wfc2dSlotsDelta, Wfc2dSlotsModification};
use crate::schema::snapshot::Wfc2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::{released_notice, skipped_notice};

pub fn diff(payload: &super::RestrictSlot, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
    let Some(slot) = base.slots.iter().find(|slot| slot.id == payload.id) else {
        return protocol::MutationOutcome::empty().absorb_messages([skipped_notice([payload.id.as_str()], 1)]);
    };
    let tile_ids = super::canonical_tile_ids(payload.tile_ids.clone());
    if let Some(unknown) = tile_ids.iter().find(|id| !base.tiles.iter().any(|tile| &tile.id == *id)) {
        return protocol::MutationOutcome::empty().absorb_messages([skipped_notice([payload.id.as_str()], 1)]);
    }
    if slot.allowed_tile_ids == tile_ids {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Slot \"{}\" already allows exactly these tiles.", payload.id));
    }
    let releases = !tile_ids.is_empty() && slot.pinned_tile_id.as_ref().is_some_and(|pin| !tile_ids.contains(pin));
    let outcome = protocol::MutationOutcome::new(Wfc2dDiff { slots: Wfc2dSlotsDelta { modified: vec![Wfc2dSlotsModification { id: slot.id.clone(), patch: Wfc2dSlotPatch { allowed_tile_ids: Some(tile_ids), pinned_tile_id: releases.then_some(Wfc2dOptionalText { value: None }), ..Default::default() } }], ..Default::default() }, ..Default::default() });
    if releases {
        outcome.absorb_messages([released_notice([slot.id.as_str()])])
    } else {
        outcome
    }
}
