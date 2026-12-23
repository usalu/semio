//! ✋️ Collapsing by hand: what pinning, restricting, releasing and keeping a selection of slots does to the document. Every function returns the mutations of ONE undo step.

use crate::mutations::{pin_slot, restrict_slot, unpin_slot};
use crate::schema::mutations::set_slot_pins::pinning;
use crate::schema::mutations::set_slot_restrictions::{restricting, WFC_2D_SLOT_EDIT_LEAVES};
use crate::schema::snapshot::Wfc2dSlot;
use crate::{Wfc2dMutation, Wfc2dSnapshot};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// 🎯️ The document's slots among `ids`, in document order.
fn chosen<'a>(document: &'a Wfc2dSnapshot, ids: &'a [String]) -> impl Iterator<Item = &'a Wfc2dSlot> + 'a {
    let wanted: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
    document.slots.iter().filter(move |slot| wanted.contains(slot.id.as_str()))
}

/// 🗜️ `rows` as they are for a few slot changes, which merge between users; beyond that one packed restriction row and one packed pin row, each naming only the changed slots.
fn compact(document: &Wfc2dSnapshot, rows: Vec<Wfc2dMutation>) -> Vec<Wfc2dMutation> {
    if rows.len() <= WFC_2D_SLOT_EDIT_LEAVES {
        return rows;
    }
    let slots: HashMap<&str, usize> = document.slots.iter().enumerate().map(|(at, slot)| (slot.id.as_str(), at)).collect();
    let (mut pins, mut restrictions, mut rest) = (Vec::new(), Vec::new(), Vec::new());
    for row in rows {
        match row {
            Wfc2dMutation::PinSlot(row) => pins.push((slots[row.id.as_str()], Some(row.tile_id))),
            Wfc2dMutation::UnpinSlot(row) => pins.push((slots[row.id.as_str()], None)),
            Wfc2dMutation::RestrictSlot(row) => restrictions.push((slots[row.id.as_str()], row.tile_ids)),
            other => rest.push(other),
        }
    }
    rest.extend(pinning(document, pins.iter().map(|(at, pin)| (*at, pin.as_deref()))));
    rest.extend(restricting(document, restrictions.iter().map(|(at, tiles)| (*at, tiles.as_slice()))));
    rest
}

/// 📌️ Fixes every chosen slot to `tile`, or none when restrictions bar it: then the number of barring slots.
pub fn pin_slots(document: &Wfc2dSnapshot, ids: &[String], tile: &str) -> Result<Vec<Wfc2dMutation>, usize> {
    let barring = chosen(document, ids).filter(|slot| slot.excludes(tile)).count();
    if barring > 0 {
        return Err(barring);
    }
    let rows = chosen(document, ids).filter(|slot| slot.pinned_tile_id.as_deref() != Some(tile)).map(|slot| pin_slot(slot.id.clone(), tile.to_string())).collect();
    Ok(compact(document, rows))
}

/// ✂️ Leaves every chosen slot the tiles of `tiles`; the mutation releases a pin the restriction excludes. Naming every tile lifts it.
pub fn restrict_slots(document: &Wfc2dSnapshot, ids: &[String], tiles: &[String]) -> Vec<Wfc2dMutation> {
    let mut kept: Vec<String> = tiles.to_vec();
    kept.sort();
    kept.dedup();
    if document.tiles.iter().all(|tile| kept.binary_search(&tile.id).is_ok()) {
        kept.clear();
    }
    let rows = chosen(document, ids).filter(|slot| slot.allowed_tile_ids != kept).map(|slot| restrict_slot(slot.id.clone(), kept.clone())).collect();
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
    let tiles: BTreeSet<&str> = document.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let kept = document.slots.iter().enumerate().filter(|(_, slot)| wanted.is_empty() || wanted.contains(slot.id.as_str())).filter_map(|(at, slot)| {
        let tile = shown.get(&slot.id).filter(|tile| tiles.contains(tile.as_str()) && slot.pinned_tile_id.as_ref() != Some(*tile) && !slot.excludes(tile))?;
        Some((at, Some(tile.as_str())))
    });
    pinning(document, kept).into_iter().collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
