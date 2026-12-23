//! 🔺️ Sparse diff builder for `SetCellPins` — one pinned row per cell whose pin really moves. A pin outside its cell's
//! restriction, a masked cell and words packed for another grid or tile list are refused whole. Its cost is one pass over the row and the lists.

use crate::diff::{Grid3dDiff, Grid3dPinnedDelta, Grid3dPinnedInsertion, Grid3dPinnedModification, Grid3dPinnedPatch};
use crate::schema::snapshot::*;
use std::collections::{BTreeMap, BTreeSet};

pub fn diff(payload: &super::SetCellPins, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    if payload.layout != super::cell_layout(base) {
        return protocol::MutationOutcome::error("mutation.target-missing", "The grid size or tiles changed after these pins were packed.".to_string(), Vec::<String>::new());
    }
    let total = cell_count(base.width, base.height, base.depth);
    let Some(words) = super::unpack_words(&payload.pins).filter(|words| u64::from(payload.first) + words.len() as u64 <= total) else {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The pins do not fit the grid.", ["grid".to_string()]);
    };
    let held: BTreeMap<(u32, u32, u32), usize> = base.pinned.iter().enumerate().map(|(index, cell)| ((cell.x, cell.y, cell.z), index)).collect();
    let masked: BTreeSet<(u32, u32, u32)> = base.masked.iter().map(|cell| (cell.x, cell.y, cell.z)).collect();
    let restricted: BTreeMap<(u32, u32, u32), &[String]> = base.restricted.iter().map(|cell| ((cell.x, cell.y, cell.z), cell.tile_ids.as_slice())).collect();
    let (width, height) = (base.width as usize, base.height as usize);
    let (mut removed, mut modified, mut added) = (Vec::new(), Vec::new(), Vec::new());
    for (offset, word) in words.into_iter().enumerate() {
        if word == super::KEEP_PIN {
            continue;
        }
        let at = payload.first as usize + offset;
        let (x, y, z) = ((at % width) as u32, (at / width % height) as u32, (at / (width * height)) as u32);
        if word == super::UNPIN {
            removed.extend(held.get(&(x, y, z)).copied());
            continue;
        }
        let key = cell_key(x, y, z);
        let Some(tile) = base.tiles.get(usize::from(word)) else {
            return protocol::MutationOutcome::fatal("mutation.invariant", "The pins name a tile the document does not have.", [key]);
        };
        if masked.contains(&(x, y, z)) {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell {key} is masked out and cannot be pinned."), [key]);
        }
        if restricted.get(&(x, y, z)).is_some_and(|allowed| !allowed.contains(&tile.id)) {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell {key} does not allow tile \"{}\"; release it before pinning.", tile.id), [key]);
        }
        match held.get(&(x, y, z)) {
            Some(&index) if base.pinned[index].tile_id == tile.id => {}
            Some(_) => modified.push(Grid3dPinnedModification { id: key, patch: Grid3dPinnedPatch { tile_id: Some(tile.id.clone()) } }),
            None => added.push(Grid3dPinnedCell { x, y, z, tile_id: tile.id.clone() }),
        }
    }
    if removed.is_empty() && modified.is_empty() && added.is_empty() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Every named cell already has that pin.".to_string());
    }
    removed.sort_unstable();
    added.sort_by_cached_key(|cell| cell_key(cell.x, cell.y, cell.z));
    modified.sort_by(|left: &Grid3dPinnedModification, right| left.id.cmp(&right.id));
    let mut pinned = Grid3dPinnedDelta::removals(&base.pinned, &removed);
    pinned.modified = modified;
    let gone: BTreeSet<usize> = removed.into_iter().collect();
    let mut kept = base.pinned.iter().enumerate().filter(|(index, _)| !gone.contains(index)).map(|(_, cell)| cell_key(cell.x, cell.y, cell.z)).peekable();
    let mut passed = 0;
    pinned.inserted = added.into_iter().enumerate().map(|(before, cell)| {
        let key = cell_key(cell.x, cell.y, cell.z);
        while kept.peek().is_some_and(|held| *held < key) {
            kept.next();
            passed += 1;
        }
        Grid3dPinnedInsertion { index: passed + before, row: cell }
    }).collect();
    protocol::MutationOutcome::new(Grid3dDiff { pinned, ..Default::default() })
}
