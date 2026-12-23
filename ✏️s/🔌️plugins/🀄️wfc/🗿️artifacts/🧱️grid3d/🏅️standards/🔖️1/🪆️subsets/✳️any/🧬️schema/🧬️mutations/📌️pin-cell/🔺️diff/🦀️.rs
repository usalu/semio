//! 🔺️ Sparse diff builder for `PinCell` — an id-keyed delta over `Grid3dSnapshot`, never a
//! whole-snapshot capture.

use crate::diff::{skipped_cell, Grid3dDiff, Grid3dPinnedPatch, Grid3dRow, Grid3dPinnedDelta, Grid3dPinnedModification};
use crate::schema::snapshot::*;

pub fn diff(payload: &super::PinCell, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    let key = cell_key(payload.pinned.x, payload.pinned.y, payload.pinned.z);
    if !cell_in_grid(base, payload.pinned.x, payload.pinned.y, payload.pinned.z) {
        return skipped_cell(key.clone(), &format!("Cell {key} is outside the grid."), &format!("Die Zelle {key} liegt außerhalb des Rasters."));
    }
    let tile = &payload.pinned.tile_id;
    if !base.tiles.iter().any(|candidate| &candidate.id == tile) {
        return skipped_cell(key.clone(), &format!("Cell {key} pins unknown tile \"{tile}\"."), &format!("Die Zelle {key} heftet die unbekannte Kachel „{tile}“ an."));
    }
    if masked_index(base, payload.pinned.x, payload.pinned.y, payload.pinned.z).is_some() {
        return skipped_cell(key.clone(), &format!("Cell {key} is masked out and cannot be pinned."), &format!("Die Zelle {key} ist ausgeblendet und kann nicht angeheftet werden."));
    }
    if restricted_index(base, payload.pinned.x, payload.pinned.y, payload.pinned.z).is_some_and(|index| !base.restricted[index].tile_ids.contains(tile)) {
        return skipped_cell(key.clone(), &format!("Cell {key} does not allow tile \"{tile}\"; release it before pinning."), &format!("Die Zelle {key} erlaubt die Kachel „{tile}“ nicht; vor dem Anheften die Einschränkung aufheben."));
    }
    if base.pinned.iter().any(|cell| cell == &payload.pinned) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Cell {key} already carries that pin. / Die Zelle {key} ist bereits so angeheftet."));
    }
    match pinned_index(base, payload.pinned.x, payload.pinned.y, payload.pinned.z) {
        Some(_) => protocol::MutationOutcome::new(Grid3dDiff { pinned: Grid3dPinnedDelta { modified: vec![Grid3dPinnedModification { id: key, patch: Grid3dPinnedPatch { tile_id: Some(payload.pinned.tile_id.clone()) } }], ..Default::default() }, ..Default::default() }),
        None => protocol::MutationOutcome::new(Grid3dDiff { pinned: Grid3dPinnedDelta::insertion(Grid3dRow::insert_at(&base.pinned, &payload.pinned), payload.pinned.clone()), ..Default::default() }),
    }
}
