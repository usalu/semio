//! 🔺️ Sparse diff builder for `RestrictCell`; the stored tile list is sorted and free of duplicates.

use crate::diff::{Grid3dDiff, Grid3dRestrictedDelta, Grid3dRestrictedModification, Grid3dRestrictedPatch, Grid3dRow};
use crate::schema::snapshot::*;

pub fn diff(payload: &super::RestrictCell, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    let mut row = payload.restricted.clone();
    row.tile_ids.sort();
    row.tile_ids.dedup();
    let key = cell_key(row.x, row.y, row.z);
    if !cell_in_grid(base, row.x, row.y, row.z) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell {key} is outside the grid."), [key]);
    }
    if row.tile_ids.is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell {key} needs at least one allowed tile."), [key]);
    }
    if let Some(unknown) = row.tile_ids.iter().find(|id| tile_index(base, id).is_none()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell {key} allows unknown tile \"{unknown}\"."), [unknown.clone()]);
    }
    if masked_index(base, row.x, row.y, row.z).is_some() {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell {key} is masked out and cannot be restricted."), [key]);
    }
    if pinned_index(base, row.x, row.y, row.z).is_some_and(|index| !row.tile_ids.contains(&base.pinned[index].tile_id)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell {key} is pinned to a tile these exclude; unpin it first."), [key]);
    }
    match restricted_index(base, row.x, row.y, row.z) {
        Some(index) if base.restricted[index] == row => protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Cell {key} already allows exactly those tiles.")),
        Some(_) => protocol::MutationOutcome::new(Grid3dDiff { restricted: Grid3dRestrictedDelta { modified: vec![Grid3dRestrictedModification { id: key, patch: Grid3dRestrictedPatch { tile_ids: Some(row.tile_ids) } }], ..Default::default() }, ..Default::default() }),
        None => protocol::MutationOutcome::new(Grid3dDiff { restricted: Grid3dRestrictedDelta::insertion(Grid3dRow::insert_at(&base.restricted, &row), row), ..Default::default() }),
    }
}
