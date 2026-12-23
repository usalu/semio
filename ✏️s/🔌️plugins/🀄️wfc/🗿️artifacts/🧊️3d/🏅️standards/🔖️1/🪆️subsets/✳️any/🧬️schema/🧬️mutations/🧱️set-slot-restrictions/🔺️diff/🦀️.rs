//! 🔺️ Sparse diff builder for `SetSlotRestrictions` — one patch per slot whose restriction really moves. Words packed
//! for another slot or tile list are refused whole.

use crate::diff::{Wfc3dDiff, Wfc3dSlotPatch, Wfc3dSlotsDelta, Wfc3dSlotsModification};
use crate::schema::snapshot::Wfc3dSnapshot;
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{slot_layout_digest, unpack_slot_words};

pub fn diff(payload: &super::SetSlotRestrictions, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    let invariant = |reason: &str| protocol::MutationOutcome::error("mutation.invariant", reason.to_string(), Vec::<String>::new());
    if payload.layout != slot_layout_digest(base) {
        return protocol::MutationOutcome::error("mutation.target-missing", "The slots or tiles changed after these restrictions were packed.".to_string(), Vec::<String>::new());
    }
    let (Some(words), Some(sets)) = (unpack_slot_words(&payload.slots, base.slots.len()), super::unpack_tile_sets(&payload.tile_sets)) else {
        return invariant("The restrictions do not hold one word per slot and whole tile sets.");
    };
    let mut listed = Vec::with_capacity(sets.len());
    for set in &sets {
        let Some(ids) = set.iter().map(|index| base.tiles.get(usize::from(*index)).map(|tile| tile.id.clone())).collect::<Option<Vec<_>>>() else {
            return invariant("The restrictions name a tile the document does not have.");
        };
        listed.push(crate::standards::v1::subsets::any::schema::mutations::restrict_slot::canonical_tile_ids(ids));
    }
    let mut modified = Vec::new();
    for (slot, word) in base.slots.iter().zip(words) {
        if word == super::KEEP_RESTRICTION {
            continue;
        }
        let Some(tile_ids) = listed.get(usize::from(word)) else {
            return invariant("The restrictions name a tile set the operation does not carry.");
        };
        if &slot.restricted_tile_ids != tile_ids {
            modified.push(Wfc3dSlotsModification { id: slot.id.clone(), patch: Wfc3dSlotPatch { restricted_tile_ids: Some(tile_ids.clone()), ..Default::default() } });
        }
    }
    if modified.is_empty() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Every named slot already has that restriction.".to_string());
    }
    protocol::MutationOutcome::new(Wfc3dDiff { slots: Wfc3dSlotsDelta { modified, ..Default::default() }, ..Default::default() })
}
