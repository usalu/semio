//! 🔺️ Sparse diff builder for `UnpinSlot` — a real id-keyed delta, never a whole-snapshot capture.

use crate::diff::{Wfc2dDiff, Wfc2dOptionalText, Wfc2dSlotPatch, Wfc2dSlotsDelta, Wfc2dSlotsModification};
use crate::schema::snapshot::Wfc2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::skipped_notice;

pub fn diff(payload: &super::UnpinSlot, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
    let Some(index) = base.slots.iter().position(|slot| slot.id == payload.id) else {
        return protocol::MutationOutcome::empty().absorb_messages([skipped_notice([payload.id.as_str()], 1)]);
    };
    let slot = &base.slots[index];
    if slot.pinned_tile_id.is_none() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Slot \"{}\" carries no pin.", payload.id));
    }
    protocol::MutationOutcome::new(Wfc2dDiff { slots: Wfc2dSlotsDelta { modified: vec![Wfc2dSlotsModification { id: slot.id.clone(), patch: Wfc2dSlotPatch { pinned_tile_id: Some(Wfc2dOptionalText { value: None }), ..Default::default() } }], ..Default::default() }, ..Default::default() })
}
