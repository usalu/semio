//! 🔺️ Sparse diff builder for `PinCell` — a row-major upsert into `pinned`, refusing an
//! out-of-bounds cell, an unknown tile, a masked cell or a tile the cell's restriction excludes.

use crate::diff::{Grid2dDiff, Grid2dPinnedPatch, Grid2dRow, Grid2dPinnedDelta, Grid2dPinnedModification};
use crate::schema::snapshot::{in_bounds, Grid2dSnapshot, WfcPinnedCell2d};

pub fn diff(payload: &super::PinCell, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
    let target = format!("{},{}", payload.x, payload.y);
    if !in_bounds(base, payload.x, payload.y) {
        return protocol::MutationOutcome::empty().warning("mutation.partial", format!("Cell ({}, {}) is skipped, it lies outside the {}×{} grid. / Zelle ({}, {}) übersprungen, sie liegt außerhalb des {}×{}-Rasters.", payload.x, payload.y, base.width, base.height, payload.x, payload.y, base.width, base.height));
    }
    if !base.tiles.iter().any(|tile| tile.id == payload.tile_id) {
        return protocol::MutationOutcome::empty().warning("mutation.partial", format!("Cell ({}, {}) is skipped, tile \"{}\" no longer exists. / Zelle ({}, {}) übersprungen, die Kachel \"{}\" gibt es nicht mehr.", payload.x, payload.y, payload.tile_id, payload.x, payload.y, payload.tile_id));
    }
    if base.masked.iter().any(|cell| cell.x == payload.x && cell.y == payload.y) {
        return protocol::MutationOutcome::empty().warning("mutation.partial", format!("Cell ({}, {}) is skipped, it is masked. / Zelle ({}, {}) übersprungen, sie ist ausgeblendet.", payload.x, payload.y, payload.x, payload.y));
    }
    if base.restricted.iter().any(|cell| cell.x == payload.x && cell.y == payload.y && !cell.tile_ids.contains(&payload.tile_id)) {
        return protocol::MutationOutcome::empty().warning("mutation.partial", format!("Cell ({}, {}) is skipped, its restriction excludes tile \"{}\". / Zelle ({}, {}) übersprungen, ihre Einschränkung schließt die Kachel \"{}\" aus.", payload.x, payload.y, payload.tile_id, payload.x, payload.y, payload.tile_id));
    }
    let cell = WfcPinnedCell2d { x: payload.x, y: payload.y, tile_id: payload.tile_id.clone() };
    let pinned = match base.pinned.iter().position(|existing| existing.x == payload.x && existing.y == payload.y) {
        Some(index) if base.pinned[index] == cell => return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Cell ({}, {}) is already pinned to \"{}\".", payload.x, payload.y, payload.tile_id)),
        Some(_) => Grid2dPinnedDelta { modified: vec![Grid2dPinnedModification { id: target, patch: Grid2dPinnedPatch { tile_id: Some(payload.tile_id.clone()) } }], ..Default::default() },
        None => Grid2dPinnedDelta::insertion(Grid2dRow::insert_at(&base.pinned, &cell), cell),
    };
    protocol::MutationOutcome::new(Grid2dDiff { pinned, ..Default::default() })
}
