//! 🔺️ Sparse diff builder for `SetSlotRestrictions` — one patch per slot whose restriction really moves, releasing a pin
//! it excludes. A slot or tile that is gone is skipped and counted; a payload stored by position for another slot or tile
//! list changes nothing.

use crate::diff::{Wfc3dDiff, Wfc3dOptionalText, Wfc3dSlotPatch, Wfc3dSlotsDelta, Wfc3dSlotsModification};
use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::{released_notice, Unreadable};
use crate::standards::v1::subsets::any::schema::mutations::pin_slot::skipped_notice;
use std::collections::HashSet;

pub fn diff(payload: &super::SetSlotRestrictions, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    let mut pending = match payload.listed(base) {
        Ok(listed) => listed,
        Err(Unreadable::Layout) => return protocol::MutationOutcome::empty().warning("mutation.partial", "These restrictions were too many to name and are stored by position; slots or tiles were added or removed since, so none was applied. Solve or select again. / Diese Einschränkungen waren zu viele zum Benennen und sind nach Position gespeichert; seither wurden Slots oder Kacheln hinzugefügt oder entfernt, deshalb wurde keine übernommen. Erneut lösen oder auswählen.".to_string()),
        Err(Unreadable::Payload) => return protocol::MutationOutcome::fatal("mutation.invariant", "The restrictions do not hold one whole tile set per named slot. / Die Einschränkungen enthalten nicht eine ganze Kachelmenge je benanntem Slot.".to_string(), Vec::<String>::new()),
    };
    let total = pending.len();
    let tiles: HashSet<&str> = base.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let mut modified = Vec::new();
    let mut released = Vec::new();
    for slot in &base.slots {
        if !pending.get(slot.id.as_str()).is_some_and(|tile_ids| tile_ids.iter().all(|tile| tiles.contains(tile.as_str()))) {
            continue;
        }
        let Some(tile_ids) = pending.remove(slot.id.as_str()) else {
            continue;
        };
        if slot.restricted_tile_ids == tile_ids {
            continue;
        }
        let releases = !tile_ids.is_empty() && slot.pinned_tile_id.as_ref().is_some_and(|pin| !tile_ids.contains(pin));
        if releases {
            released.push(slot.id.as_str());
        }
        modified.push(Wfc3dSlotsModification { id: slot.id.clone(), patch: Wfc3dSlotPatch { restricted_tile_ids: Some(tile_ids), pinned_tile_id: releases.then_some(Wfc3dOptionalText { value: None }), ..Default::default() } });
    }
    let unchanged = modified.is_empty();
    let mut outcome = if unchanged { protocol::MutationOutcome::empty() } else { protocol::MutationOutcome::new(Wfc3dDiff { slots: Wfc3dSlotsDelta { modified, ..Default::default() }, ..Default::default() }) };
    if !released.is_empty() {
        outcome = outcome.absorb_messages([released_notice(released)]);
    }
    if !pending.is_empty() {
        outcome.absorb_messages([skipped_notice(pending.into_keys(), total)])
    } else if unchanged {
        outcome.warning("mutation.no-op", "Every named slot already has that restriction.".to_string())
    } else {
        outcome
    }
}
