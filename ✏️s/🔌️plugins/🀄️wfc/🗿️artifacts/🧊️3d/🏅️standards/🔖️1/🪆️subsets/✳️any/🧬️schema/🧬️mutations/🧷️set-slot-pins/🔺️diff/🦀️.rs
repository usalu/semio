//! 🔺️ Sparse diff builder for `SetSlotPins` — one patch per slot whose pin really moves. A slot that no longer takes its
//! pin is skipped and counted; a payload stored by position for another slot or tile list changes nothing.

use crate::diff::{Wfc3dDiff, Wfc3dOptionalText, Wfc3dSlotPatch, Wfc3dSlotsDelta, Wfc3dSlotsModification};
use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::pin_slot::skipped_notice;
use std::collections::HashSet;

pub fn diff(payload: &super::SetSlotPins, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    let mut pending = match payload.listed(base) {
        Ok(listed) => listed,
        Err(super::Unreadable::Layout) => return protocol::MutationOutcome::empty().warning("mutation.partial", "These pins were too many to name and are stored by position; slots or tiles were added or removed since, so none was applied. Solve or select again. / Diese Anheftungen waren zu viele zum Benennen und sind nach Position gespeichert; seither wurden Slots oder Kacheln hinzugefügt oder entfernt, deshalb wurde keine übernommen. Erneut lösen oder auswählen.".to_string()),
        Err(super::Unreadable::Payload) => return protocol::MutationOutcome::fatal("mutation.invariant", "The pins do not hold one tile per named slot. / Die Anheftungen enthalten nicht eine Kachel je benanntem Slot.".to_string(), Vec::<String>::new()),
    };
    let total = pending.len();
    let tiles: HashSet<&str> = base.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let mut modified = Vec::new();
    for slot in &base.slots {
        let Some(pin) = pending.get(slot.id.as_str()).copied() else {
            continue;
        };
        if pin.is_some_and(|tile| !tiles.contains(tile) || (!slot.restricted_tile_ids.is_empty() && !slot.restricted_tile_ids.iter().any(|allowed| allowed == tile))) {
            continue;
        }
        pending.remove(slot.id.as_str());
        if slot.pinned_tile_id.as_deref() != pin {
            modified.push(Wfc3dSlotsModification { id: slot.id.clone(), patch: Wfc3dSlotPatch { pinned_tile_id: Some(Wfc3dOptionalText { value: pin.map(str::to_string) }), ..Default::default() } });
        }
    }
    let unchanged = modified.is_empty();
    let outcome = if unchanged { protocol::MutationOutcome::empty() } else { protocol::MutationOutcome::new(Wfc3dDiff { slots: Wfc3dSlotsDelta { modified, ..Default::default() }, ..Default::default() }) };
    if !pending.is_empty() {
        outcome.absorb_messages([skipped_notice(pending.into_keys(), total)])
    } else if unchanged {
        outcome.warning("mutation.no-op", "Every named slot already has that pin.".to_string())
    } else {
        outcome
    }
}
