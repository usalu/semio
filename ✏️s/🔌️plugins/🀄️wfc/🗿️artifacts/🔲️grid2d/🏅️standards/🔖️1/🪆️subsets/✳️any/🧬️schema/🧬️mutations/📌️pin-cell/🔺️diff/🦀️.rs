//! 🔺️ Sparse diff builder for `PinCell` — a row-major upsert into `pinned`, refusing an
//! out-of-bounds cell, an unknown tile, or a cell the mask has already cut out of the problem.

use crate::diff::{Grid2dDiff, Grid2dPinnedPatch, Grid2dRow, Grid2dPinnedDelta, Grid2dPinnedModification, Grid2dRestrictedDelta};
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
    let cell = WfcPinnedCell2d { x: payload.x, y: payload.y, tile_id: payload.tile_id.clone() };
    let lifted = base.restricted.iter().position(|existing| existing.x == payload.x && existing.y == payload.y);
    let restricted = lifted.map_or_else(Grid2dRestrictedDelta::default, |index| Grid2dRestrictedDelta::removal(&base.restricted, index));
    let pinned = match base.pinned.iter().position(|existing| existing.x == payload.x && existing.y == payload.y) {
        Some(index) if base.pinned[index] == cell && lifted.is_none() => return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Cell ({}, {}) is already pinned to \"{}\".", payload.x, payload.y, payload.tile_id)),
        Some(index) if base.pinned[index] == cell => Grid2dPinnedDelta::default(),
        Some(_) => Grid2dPinnedDelta { modified: vec![Grid2dPinnedModification { id: target, patch: Grid2dPinnedPatch { tile_id: Some(payload.tile_id.clone()) } }], ..Default::default() },
        None => Grid2dPinnedDelta::insertion(Grid2dRow::insert_at(&base.pinned, &cell), cell),
    };
    let outcome = protocol::MutationOutcome::new(Grid2dDiff { pinned, restricted, ..Default::default() });
    if lifted.is_some() {
        outcome.info("mutation.cascade", format!("Pinning cell ({}, {}) also dropped its restriction.", payload.x, payload.y))
    } else {
        outcome
    }
}
