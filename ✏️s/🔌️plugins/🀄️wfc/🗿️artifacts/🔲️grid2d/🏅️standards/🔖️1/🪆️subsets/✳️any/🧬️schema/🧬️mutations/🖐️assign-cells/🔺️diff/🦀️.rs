//! 🔺️ Sparse diff builder for `AssignCells` — one linear merge per lane over the row-major `pinned` and `restricted` lists,
//! refusing an out-of-bounds or repeated cell, an unknown tile, a pin on a masked cell or a pin its own restriction excludes.

use crate::diff::{cell_id, Grid2dDiff, Grid2dMaskedDelta, Grid2dMaskedInsertion, Grid2dMaskedRemoval, Grid2dPinnedDelta, Grid2dPinnedInsertion, Grid2dPinnedModification, Grid2dPinnedPatch, Grid2dPinnedRemoval, Grid2dRestrictedDelta, Grid2dRestrictedInsertion, Grid2dRestrictedModification, Grid2dRestrictedPatch, Grid2dRestrictedRemoval};
use crate::schema::snapshot::{Grid2dSnapshot, WfcCell2d, WfcPinnedCell2d, WfcRestrictedCell2d};
use std::collections::{HashMap, HashSet};

/// 🪜️ The after-list index of every row in `new` (sorted row-major) once it is merged with the rows of `base` that stay.
fn after_indices(survivors: impl Iterator<Item = (u32, u32)>, new: &[(u32, u32)]) -> Vec<usize> {
    let mut survivors = survivors.peekable();
    let mut passed = 0;
    new.iter()
        .enumerate()
        .map(|(rank, &(x, y))| {
            while survivors.peek().is_some_and(|&(held_x, held_y)| (held_y, held_x) < (y, x)) {
                survivors.next();
                passed += 1;
            }
            passed + rank
        })
        .collect()
}

pub fn diff(payload: &super::AssignCells, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
    if payload.cells.is_empty() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "No cell was named.".to_string());
    }
    let tiles: HashSet<&str> = base.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let masked: HashMap<(u32, u32), usize> = base.masked.iter().enumerate().map(|(index, cell)| ((cell.x, cell.y), index)).collect();
    let pins: HashMap<(u32, u32), usize> = base.pinned.iter().enumerate().map(|(index, cell)| ((cell.x, cell.y), index)).collect();
    let restrictions: HashMap<(u32, u32), usize> = base.restricted.iter().enumerate().map(|(index, cell)| ((cell.x, cell.y), index)).collect();
    let mut named = HashSet::with_capacity(payload.cells.len());
    let mut pinned = Grid2dPinnedDelta::default();
    let mut restricted = Grid2dRestrictedDelta::default();
    let mut new_pins = Vec::new();
    let mut new_restrictions = Vec::new();
    let mut holes = Grid2dMaskedDelta::default();
    let mut new_holes = Vec::new();
    let mut displaced = 0usize;
    let holes_held: HashSet<(u32, u32)> = masked.keys().copied().collect();
    let mut skipped: Vec<String> = Vec::new();
    for cell in &payload.cells {
        let at = (cell.x, cell.y);
        let target = cell_id(cell.x, cell.y);
        if !named.insert(at) {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell ({}, {}) is assigned twice.", cell.x, cell.y), [target]);
        }
        if cell.pinned.as_ref().is_some_and(|pin| !cell.allowed.is_empty() && !cell.allowed.contains(pin)) {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell ({}, {}) is pinned to a tile its restriction excludes.", cell.x, cell.y), [target]);
        }
        let Some(cell) = super::applicable(base, &tiles, &holes_held, cell) else {
            skipped.push(target);
            continue;
        };
        let cell = &cell;
        match (masked.get(&at), cell.masked) {
            (Some(&index), Some(false)) => holes.removed.push(Grid2dMaskedRemoval { id: target.clone(), index }),
            (None, Some(true)) => new_holes.push(WfcCell2d { x: cell.x, y: cell.y }),
            _ => {}
        }
        let next = super::normalized(cell);
        match (pins.get(&at), next.pinned) {
            (Some(&index), None) => {
                displaced += usize::from(!next.allowed.is_empty() || cell.masked == Some(true));
                pinned.removed.push(Grid2dPinnedRemoval { id: target.clone(), index });
            }
            (Some(&index), Some(tile_id)) if base.pinned[index].tile_id != tile_id => pinned.modified.push(Grid2dPinnedModification { id: target.clone(), patch: Grid2dPinnedPatch { tile_id: Some(tile_id) } }),
            (None, Some(tile_id)) => new_pins.push(WfcPinnedCell2d { x: cell.x, y: cell.y, tile_id }),
            _ => {}
        }
        match (restrictions.get(&at), next.allowed.is_empty()) {
            (Some(&index), true) => restricted.removed.push(Grid2dRestrictedRemoval { id: target, index }),
            (Some(&index), false) if base.restricted[index].tile_ids != next.allowed => restricted.modified.push(Grid2dRestrictedModification { id: target, patch: Grid2dRestrictedPatch { tile_ids: Some(next.allowed) } }),
            (None, false) => new_restrictions.push(WfcRestrictedCell2d { x: cell.x, y: cell.y, tile_ids: next.allowed }),
            _ => {}
        }
    }
    pinned.removed.sort_by_key(|entry| entry.index);
    pinned.modified.sort_by(|left, right| left.id.cmp(&right.id));
    restricted.removed.sort_by_key(|entry| entry.index);
    restricted.modified.sort_by(|left, right| left.id.cmp(&right.id));
    new_pins.sort_by_key(|cell| (cell.y, cell.x));
    new_restrictions.sort_by_key(|cell| (cell.y, cell.x));
    let released: HashSet<usize> = pinned.removed.iter().map(|entry| entry.index).collect();
    let keys: Vec<(u32, u32)> = new_pins.iter().map(|cell| (cell.x, cell.y)).collect();
    let indices = after_indices(base.pinned.iter().enumerate().filter(|(index, _)| !released.contains(index)).map(|(_, cell)| (cell.x, cell.y)), &keys);
    pinned.inserted = indices.into_iter().zip(new_pins).map(|(index, row)| Grid2dPinnedInsertion { index, row }).collect();
    let lifted: HashSet<usize> = restricted.removed.iter().map(|entry| entry.index).collect();
    let keys: Vec<(u32, u32)> = new_restrictions.iter().map(|cell| (cell.x, cell.y)).collect();
    let indices = after_indices(base.restricted.iter().enumerate().filter(|(index, _)| !lifted.contains(index)).map(|(_, cell)| (cell.x, cell.y)), &keys);
    restricted.inserted = indices.into_iter().zip(new_restrictions).map(|(index, row)| Grid2dRestrictedInsertion { index, row }).collect();
    holes.removed.sort_by_key(|entry| entry.index);
    new_holes.sort_by_key(|cell| (cell.y, cell.x));
    let opened: HashSet<usize> = holes.removed.iter().map(|entry| entry.index).collect();
    let keys: Vec<(u32, u32)> = new_holes.iter().map(|cell| (cell.x, cell.y)).collect();
    let indices = after_indices(base.masked.iter().enumerate().filter(|(index, _)| !opened.contains(index)).map(|(_, cell)| (cell.x, cell.y)), &keys);
    holes.inserted = indices.into_iter().zip(new_holes).map(|(index, row)| Grid2dMaskedInsertion { index, row }).collect();
    let partial = (!skipped.is_empty()).then(|| {
        let (lost, all) = (skipped.len(), payload.cells.len());
        let first = skipped.iter().take(3).map(|cell| format!("({cell})")).collect::<Vec<_>>().join(", ");
        protocol::MutationMessage::warning("mutation.partial", format!("{lost} of {all} cell(s) skipped, they no longer fit: {first} / {lost} von {all} Zelle(n) übersprungen, sie passen nicht mehr: {first}")).at(skipped)
    });
    if pinned.is_empty() && restricted.is_empty() && holes.is_empty() {
        return match partial {
            Some(partial) => protocol::MutationOutcome::new(Grid2dDiff::default()).absorb_messages([partial]),
            None => protocol::MutationOutcome::empty().warning("mutation.no-op", "Every named cell already holds that assignment.".to_string()),
        };
    }
    let outcome = protocol::MutationOutcome::new(Grid2dDiff { pinned, restricted, masked: holes, ..Default::default() });
    let outcome = if displaced == 0 { outcome } else { outcome.info("mutation.cascade", format!("Restricting or masking also dropped {displaced} pin(s).")) };
    outcome.absorb_messages(partial)
}
