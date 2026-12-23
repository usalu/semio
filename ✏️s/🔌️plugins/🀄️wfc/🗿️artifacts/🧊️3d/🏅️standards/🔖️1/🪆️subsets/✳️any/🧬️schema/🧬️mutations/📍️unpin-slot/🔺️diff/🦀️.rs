//! 🔺️ Sparse diff builder for `UnpinSlot` — one id-keyed replacement at the slot's OWN index.

use crate::diff::{Wfc3dDiff, Wfc3dOptionalText, Wfc3dSlotPatch, Wfc3dSlotsDelta, Wfc3dSlotsModification};
use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::pin_slot::skipped_notice;

pub fn diff(payload: &super::UnpinSlot, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    let Some(index) = base.slots.iter().position(|slot| slot.id == payload.id) else {
        return protocol::MutationOutcome::empty().absorb_messages([skipped_notice([payload.id.as_str()], 1)]);
    };
    let slot = &base.slots[index];
    if slot.pinned_tile_id.is_none() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Slot \"{}\" carries no pin.", payload.id));
    }
    protocol::MutationOutcome::new(Wfc3dDiff { slots: Wfc3dSlotsDelta { modified: vec![Wfc3dSlotsModification { id: slot.id.clone(), patch: Wfc3dSlotPatch { pinned_tile_id: Some(Wfc3dOptionalText { value: None }), ..Default::default() } }], ..Default::default() }, ..Default::default() })
}
