//! 🔺️ Sparse diff builder for `SetCellPins` — one pinned row per cell whose pin really moves. A masked cell or one whose restriction
//! excludes the tile is skipped and counted; a row packed for another grid or tile list is skipped whole. Its cost is one pass over the row and the lists.

use crate::diff::{Grid3dDiff, Grid3dPinnedDelta, Grid3dPinnedInsertion, Grid3dPinnedModification, Grid3dPinnedPatch};
use crate::schema::snapshot::*;
use std::collections::{BTreeMap, BTreeSet};

pub fn diff(payload: &super::SetCellPins, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    if payload.layout != super::cell_layout(base) {
        let lost = payload.changes();
        return protocol::MutationOutcome::empty().warning("mutation.partial", format!("{lost} of {lost} cells skipped: the grid size or tiles changed after these pins were packed; solve or select again. / {lost} von {lost} Zellen übersprungen: Rastergröße oder Kacheln haben sich geändert, seit diese Anheftungen gepackt wurden; erneut lösen oder auswählen."));
    }
    let total = cell_count(base.width, base.height, base.depth);
    let Some(words) = super::unpack_words(&payload.pins).filter(|words| u64::from(payload.first) + words.len() as u64 <= total) else {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The pins do not fit the grid. / Die Anheftungen passen nicht in das Raster.", ["grid".to_string()]);
    };
    let held: BTreeMap<(u32, u32, u32), usize> = base.pinned.iter().enumerate().map(|(index, cell)| ((cell.x, cell.y, cell.z), index)).collect();
    let stale = super::stale_pins(base);
    let (width, height) = (base.width as usize, base.height as usize);
    let (mut removed, mut modified, mut added) = (Vec::new(), Vec::new(), Vec::new());
    let (mut named, mut skipped) = (0usize, Vec::new());
    for (offset, word) in words.into_iter().enumerate() {
        if word == super::KEEP_PIN {
            continue;
        }
        named += 1;
        let at = payload.first as usize + offset;
        let (x, y, z) = ((at % width) as u32, (at / width % height) as u32, (at / (width * height)) as u32);
        if word == super::UNPIN {
            removed.extend(held.get(&(x, y, z)).copied());
            continue;
        }
        let key = cell_key(x, y, z);
        let Some(tile) = base.tiles.get(usize::from(word)) else {
            return protocol::MutationOutcome::fatal("mutation.invariant", "The pins name a tile the document does not have. / Die Anheftungen nennen eine Kachel, die das Dokument nicht hat.", [key]);
        };
        if stale((x, y, z), &tile.id) {
            skipped.push(key);
            continue;
        }
        match held.get(&(x, y, z)) {
            Some(&index) if base.pinned[index].tile_id == tile.id => {}
            Some(_) => modified.push(Grid3dPinnedModification { id: key, patch: Grid3dPinnedPatch { tile_id: Some(tile.id.clone()) } }),
            None => added.push(Grid3dPinnedCell { x, y, z, tile_id: tile.id.clone() }),
        }
    }
    let report = format!("{0} of {named} cells skipped: masked or excluded by a restriction. / {0} von {named} Zellen übersprungen: ausgeblendet oder durch eine Einschränkung ausgeschlossen.", skipped.len());
    let partial = (!skipped.is_empty()).then(|| protocol::MutationMessage::warning("mutation.partial", report).at(skipped.into_iter().take(32)));
    if removed.is_empty() && modified.is_empty() && added.is_empty() {
        if let Some(partial) = partial {
            return protocol::MutationOutcome::empty().absorb_messages([partial]);
        }
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Every named cell already has that pin. / Jede genannte Zelle ist bereits so angeheftet.".to_string());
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
    protocol::MutationOutcome::new(Grid3dDiff { pinned, ..Default::default() }).absorb_messages(partial)
}
