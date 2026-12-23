//! 🔺️ Sparse diff builder for `PinCell` — a row-major upsert into `pinned`, refusing an
//! out-of-bounds cell, an unknown tile, a masked cell or a tile the cell's restriction excludes.

use crate::diff::{Grid2dDiff, Grid2dPinnedPatch, Grid2dRow, Grid2dPinnedDelta, Grid2dPinnedModification};
use crate::schema::snapshot::{in_bounds, Grid2dSnapshot, WfcPinnedCell2d};

pub fn diff(payload: &super::PinCell, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
    let target = format!("{},{}", payload.x, payload.y);
    if !in_bounds(base, payload.x, payload.y) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell ({}, {}) is outside the {}×{} grid.", payload.x, payload.y, base.width, base.height), [target]);
    }
    if !base.tiles.iter().any(|tile| tile.id == payload.tile_id) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell ({}, {}) pins unknown tile \"{}\".", payload.x, payload.y, payload.tile_id), [payload.tile_id.clone()]);
    }
    if base.masked.iter().any(|cell| cell.x == payload.x && cell.y == payload.y) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell ({}, {}) is masked and cannot be pinned.", payload.x, payload.y), [target]);
    }
    if base.restricted.iter().any(|cell| cell.x == payload.x && cell.y == payload.y && !cell.tile_ids.contains(&payload.tile_id)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell ({}, {}) does not allow tile \"{}\"; release it before pinning.", payload.x, payload.y, payload.tile_id), [target]);
    }
    let cell = WfcPinnedCell2d { x: payload.x, y: payload.y, tile_id: payload.tile_id.clone() };
    let pinned = match base.pinned.iter().position(|existing| existing.x == payload.x && existing.y == payload.y) {
        Some(index) if base.pinned[index] == cell => return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Cell ({}, {}) is already pinned to \"{}\".", payload.x, payload.y, payload.tile_id)),
        Some(_) => Grid2dPinnedDelta { modified: vec![Grid2dPinnedModification { id: target, patch: Grid2dPinnedPatch { tile_id: Some(payload.tile_id.clone()) } }], ..Default::default() },
        None => Grid2dPinnedDelta::insertion(Grid2dRow::insert_at(&base.pinned, &cell), cell),
    };
    protocol::MutationOutcome::new(Grid2dDiff { pinned, ..Default::default() })
}
