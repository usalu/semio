//! ✋️ Collapsing by hand: what pinning, restricting, releasing and keeping a selection of slots does to the document. Every function returns the mutations of ONE undo step.

use crate::mutations::{pin_slot, restrict_slot, set_slot_pins, set_slot_restrictions, unpin_slot};
use crate::schema::mutations::set_slot_pins::{KEEP_PIN, UNPIN};
use crate::schema::mutations::set_slot_restrictions::{pack_tile_sets, KEEP_RESTRICTION, WFC_2D_SLOT_EDIT_LEAVES};
use crate::schema::snapshot::{pack_slot_words, slot_layout_digest, Wfc2dSlot};
use crate::{Wfc2dMutation, Wfc2dSnapshot};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// 🎯️ The document's slots among `ids`, in document order.
fn chosen<'a>(document: &'a Wfc2dSnapshot, ids: &'a [String]) -> impl Iterator<Item = &'a Wfc2dSlot> + 'a {
    let wanted: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
    document.slots.iter().filter(move |slot| wanted.contains(slot.id.as_str()))
}

/// 🗜️ `rows` as they are for a few slot changes, which merge between users; beyond that one packed restriction row and one packed pin row.
fn compact(document: &Wfc2dSnapshot, rows: Vec<Wfc2dMutation>) -> Vec<Wfc2dMutation> {
    if rows.len() <= WFC_2D_SLOT_EDIT_LEAVES {
        return rows;
    }
    let slots: HashMap<&str, usize> = document.slots.iter().enumerate().map(|(at, slot)| (slot.id.as_str(), at)).collect();
    let tiles: HashMap<&str, u16> = document.tiles.iter().zip(0..UNPIN).map(|(tile, index)| (tile.id.as_str(), index)).collect();
    let mut pins = vec![KEEP_PIN; document.slots.len()];
    let mut words = vec![KEEP_RESTRICTION; document.slots.len()];
    let mut palette: HashMap<Vec<String>, u16> = HashMap::new();
    let mut sets: Vec<Vec<u16>> = Vec::new();
    let mut rest = Vec::new();
    for row in rows {
        match row {
            Wfc2dMutation::PinSlot(row) => pins[slots[row.id.as_str()]] = tiles[row.tile_id.as_str()],
            Wfc2dMutation::UnpinSlot(row) => pins[slots[row.id.as_str()]] = UNPIN,
            Wfc2dMutation::RestrictSlot(row) => {
                words[slots[row.id.as_str()]] = *palette.entry(row.tile_ids).or_insert_with_key(|ids| {
                    sets.push(ids.iter().map(|id| tiles[id.as_str()]).collect());
                    (sets.len() - 1) as u16
                });
            }
            other => rest.push(other),
        }
    }
    let layout = slot_layout_digest(document);
    if !sets.is_empty() {
        rest.push(set_slot_restrictions(layout.clone(), pack_tile_sets(&sets), pack_slot_words(&words)));
    }
    if pins.iter().any(|word| *word != KEEP_PIN) {
        rest.push(set_slot_pins(layout, pack_slot_words(&pins)));
    }
    rest
}

/// 📌️ Fixes every chosen slot to `tile` and lifts a restriction that rules the tile out.
pub fn pin_slots(document: &Wfc2dSnapshot, ids: &[String], tile: &str) -> Vec<Wfc2dMutation> {
    let rows = chosen(document, ids)
        .flat_map(|slot| {
            let barred = !slot.allowed_tile_ids.is_empty() && !slot.allowed_tile_ids.iter().any(|allowed| allowed == tile);
            let lift = barred.then(|| restrict_slot(slot.id.clone(), Vec::new()));
            let pin = (slot.pinned_tile_id.as_deref() != Some(tile)).then(|| pin_slot(slot.id.clone(), tile.to_string()));
            lift.into_iter().chain(pin)
        })
        .collect();
    compact(document, rows)
}

/// ✂️ Leaves every chosen slot the tiles of `tiles` and drops a pin that would hide the restriction. Naming every tile lifts it.
pub fn restrict_slots(document: &Wfc2dSnapshot, ids: &[String], tiles: &[String]) -> Vec<Wfc2dMutation> {
    let mut kept: Vec<String> = tiles.to_vec();
    kept.sort();
    kept.dedup();
    if document.tiles.iter().all(|tile| kept.binary_search(&tile.id).is_ok()) {
        kept.clear();
    }
    let rows = chosen(document, ids)
        .flat_map(|slot| {
            let unpin = slot.pinned_tile_id.is_some().then(|| unpin_slot(slot.id.clone()));
            let restrict = (slot.allowed_tile_ids != kept).then(|| restrict_slot(slot.id.clone(), kept.clone()));
            unpin.into_iter().chain(restrict)
        })
        .collect();
    compact(document, rows)
}

/// 🔓️ Drops the pins and restrictions of the chosen slots.
pub fn release_slots(document: &Wfc2dSnapshot, ids: &[String]) -> Vec<Wfc2dMutation> {
    let rows = chosen(document, ids)
        .flat_map(|slot| {
            let unpin = slot.pinned_tile_id.is_some().then(|| unpin_slot(slot.id.clone()));
            let lift = (!slot.allowed_tile_ids.is_empty()).then(|| restrict_slot(slot.id.clone(), Vec::new()));
            unpin.into_iter().chain(lift)
        })
        .collect();
    compact(document, rows)
}

/// 🧷️ Pins every chosen slot (every slot when none is chosen) to the tile `shown` has for it, as one packed mutation.
pub fn keep_slots(document: &Wfc2dSnapshot, ids: &[String], shown: &BTreeMap<String, String>) -> Vec<Wfc2dMutation> {
    let wanted: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
    let index: BTreeMap<&str, u16> = document.tiles.iter().zip(0..UNPIN).map(|(tile, index)| (tile.id.as_str(), index)).collect();
    let words: Vec<u16> = document
        .slots
        .iter()
        .map(|slot| shown.get(&slot.id).filter(|tile| (wanted.is_empty() || wanted.contains(slot.id.as_str())) && slot.pinned_tile_id.as_ref() != Some(*tile)).and_then(|tile| index.get(tile.as_str()).copied()).unwrap_or(KEEP_PIN))
        .collect();
    if words.iter().all(|word| *word == KEEP_PIN) {
        return Vec::new();
    }
    vec![set_slot_pins(slot_layout_digest(document), pack_slot_words(&words))]
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
