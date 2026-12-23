//! 🔺️ Sparse diff builder for `SetSlotPins` — one patch per slot whose pin really moves. Words packed for another slot or
//! tile list are refused whole.

use crate::diff::{Wfc2dDiff, Wfc2dOptionalText, Wfc2dSlotPatch, Wfc2dSlotsDelta, Wfc2dSlotsModification};
use crate::schema::snapshot::Wfc2dSnapshot;
use crate::schema::snapshot::{slot_layout_digest, unpack_slot_words};

pub fn diff(payload: &super::SetSlotPins, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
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
        if pin.as_deref().is_some_and(|tile| slot.excludes(tile)) {
            return protocol::MutationOutcome::error("mutation.invariant", "A slot does not allow the tile pinned to it; change or lift the restriction first.".to_string(), [slot.id.clone()]);
        }
        if slot.pinned_tile_id != pin {
            modified.push(Wfc2dSlotsModification { id: slot.id.clone(), patch: Wfc2dSlotPatch { pinned_tile_id: Some(Wfc2dOptionalText { value: pin }), ..Default::default() } });
        }
    }
    if modified.is_empty() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Every named slot already has that pin.".to_string());
    }
    protocol::MutationOutcome::new(Wfc2dDiff { slots: Wfc2dSlotsDelta { modified, ..Default::default() }, ..Default::default() })
}
