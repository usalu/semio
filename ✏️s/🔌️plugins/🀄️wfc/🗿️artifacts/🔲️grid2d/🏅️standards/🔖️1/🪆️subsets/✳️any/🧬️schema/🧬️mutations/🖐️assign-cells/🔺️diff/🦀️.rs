//! 🔺️ Sparse diff builder for `AssignCells` — one linear merge per lane over the row-major `pinned` and `restricted` lists,
//! refusing an out-of-bounds or repeated cell, an unknown tile, a pin on a masked cell or a pin its own restriction excludes.

use crate::diff::{cell_id, Grid2dDiff, Grid2dPinnedDelta, Grid2dPinnedInsertion, Grid2dPinnedModification, Grid2dPinnedPatch, Grid2dPinnedRemoval, Grid2dRestrictedDelta, Grid2dRestrictedInsertion, Grid2dRestrictedModification, Grid2dRestrictedPatch, Grid2dRestrictedRemoval};
use crate::schema::snapshot::{in_bounds, Grid2dSnapshot, WfcPinnedCell2d, WfcRestrictedCell2d};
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
    let masked: HashSet<(u32, u32)> = base.masked.iter().map(|cell| (cell.x, cell.y)).collect();
    let pins: HashMap<(u32, u32), usize> = base.pinned.iter().enumerate().map(|(index, cell)| ((cell.x, cell.y), index)).collect();
    let restrictions: HashMap<(u32, u32), usize> = base.restricted.iter().enumerate().map(|(index, cell)| ((cell.x, cell.y), index)).collect();
    let mut named = HashSet::with_capacity(payload.cells.len());
    let mut pinned = Grid2dPinnedDelta::default();
    let mut restricted = Grid2dRestrictedDelta::default();
    let mut new_pins = Vec::new();
    let mut new_restrictions = Vec::new();
    for cell in &payload.cells {
        let at = (cell.x, cell.y);
        let target = cell_id(cell.x, cell.y);
        if !in_bounds(base, cell.x, cell.y) {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell ({}, {}) is outside the {}×{} grid.", cell.x, cell.y, base.width, base.height), [target]);
        }
        if !named.insert(at) {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell ({}, {}) is assigned twice.", cell.x, cell.y), [target]);
        }
        if let Some(unknown) = cell.pinned.iter().chain(&cell.allowed).find(|id| !tiles.contains(id.as_str())) {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell ({}, {}) names unknown tile \"{unknown}\".", cell.x, cell.y), [unknown.clone()]);
        }
        if cell.pinned.is_some() && masked.contains(&at) {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell ({}, {}) is masked and cannot be pinned.", cell.x, cell.y), [target]);
        }
        if cell.pinned.as_ref().is_some_and(|pin| !cell.allowed.is_empty() && !cell.allowed.contains(pin)) {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell ({}, {}) is pinned to a tile its restriction excludes.", cell.x, cell.y), [target]);
        }
        let next = super::normalized(cell);
        match (pins.get(&at), next.pinned) {
            (Some(&index), None) => pinned.removed.push(Grid2dPinnedRemoval { id: target.clone(), index }),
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
    if pinned.is_empty() && restricted.is_empty() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Every named cell already holds that assignment.".to_string());
    }
    protocol::MutationOutcome::new(Grid2dDiff { pinned, restricted, ..Default::default() })
}
