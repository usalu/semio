//! 🔺️ Sparse diff builder for `SetSlotPins` — one patch per slot whose pin really moves. Words packed for another slot or
//! tile list are refused whole.

use crate::diff::{Wfc3dDiff, Wfc3dOptionalText, Wfc3dSlotPatch, Wfc3dSlotsDelta, Wfc3dSlotsModification};
use crate::schema::snapshot::Wfc3dSnapshot;
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{slot_layout_digest, unpack_slot_words};

pub fn diff(payload: &super::SetSlotPins, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    if payload.layout != slot_layout_digest(base) {
        return protocol::MutationOutcome::error("mutation.target-missing", "The slots or tiles changed after these pins were packed.".to_string(), Vec::<String>::new());
    }
    let Some(words) = unpack_slot_words(&payload.pins, base.slots.len()) else {
        return protocol::MutationOutcome::error("mutation.invariant", "The pins do not hold one word per slot.".to_string(), Vec::<String>::new());
    };
    let mut modified = Vec::new();
    for (slot, word) in base.slots.iter().zip(words) {
        let pin = match word {
            super::KEEP_PIN => continue,
            super::UNPIN => None,
            index => match base.tiles.get(usize::from(index)) {
                Some(tile) => Some(tile.id.clone()),
                None => return protocol::MutationOutcome::error("mutation.invariant", "The pins name a tile the document does not have.".to_string(), Vec::<String>::new()),
            },
        };
        if slot.pinned_tile_id != pin {
            modified.push(Wfc3dSlotsModification { id: slot.id.clone(), patch: Wfc3dSlotPatch { pinned_tile_id: Some(Wfc3dOptionalText { value: pin }), ..Default::default() } });
        }
    }
    if modified.is_empty() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Every named slot already has that pin.".to_string());
    }
    protocol::MutationOutcome::new(Wfc3dDiff { slots: Wfc3dSlotsDelta { modified, ..Default::default() }, ..Default::default() })
}
