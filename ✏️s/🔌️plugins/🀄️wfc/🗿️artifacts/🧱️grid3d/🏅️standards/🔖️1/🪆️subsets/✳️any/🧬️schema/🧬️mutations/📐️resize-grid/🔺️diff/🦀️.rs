//! 🔺️ Sparse diff builder for `ResizeGrid` — an id-keyed delta over `Grid3dSnapshot`, never a
//! whole-snapshot capture.

use crate::diff::{Grid3dAxisPatch, Grid3dDiff};
use crate::schema::snapshot::*;

pub fn diff(payload: &super::ResizeGrid, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    if payload.width == 0 || payload.height == 0 || payload.depth == 0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A grid axis cannot be empty. / Eine Rasterachse darf nicht leer sein.", ["grid".to_string()]);
    }
    if cell_count(payload.width, payload.height, payload.depth) > MAX_GRID3D_CELLS as u64 {
        let cells = cell_count(payload.width, payload.height, payload.depth);
        return protocol::MutationOutcome::fatal("mutation.limit", format!("A grid of {0}×{1}×{2} has {cells} cells; at most {MAX_GRID3D_CELLS} are allowed. / Ein Raster von {0}×{1}×{2} hat {cells} Zellen; höchstens {MAX_GRID3D_CELLS} sind erlaubt.", payload.width, payload.height, payload.depth), ["grid".to_string()]);
    }
    if (base.width, base.height, base.depth) == (payload.width, payload.height, payload.depth) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The grid is already {0}×{1}×{2}. / Das Raster ist bereits {0}×{1}×{2}.", payload.width, payload.height, payload.depth));
    }
    if let Some(cell) = base.pinned.iter().find(|cell| cell.x >= payload.width || cell.y >= payload.height || cell.z >= payload.depth) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Pinned cell {0} would fall outside the resized grid. / Die angeheftete Zelle {0} läge außerhalb des neuen Rasters.", cell_key(cell.x, cell.y, cell.z)), [cell_key(cell.x, cell.y, cell.z)]);
    }
    if let Some(cell) = base.masked.iter().find(|cell| cell.x >= payload.width || cell.y >= payload.height || cell.z >= payload.depth) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Masked cell {0} would fall outside the resized grid. / Die ausgeblendete Zelle {0} läge außerhalb des neuen Rasters.", cell_key(cell.x, cell.y, cell.z)), [cell_key(cell.x, cell.y, cell.z)]);
    }
    if let Some(cell) = base.restricted.iter().find(|cell| cell.x >= payload.width || cell.y >= payload.height || cell.z >= payload.depth) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Restricted cell {0} would fall outside the resized grid. / Die eingeschränkte Zelle {0} läge außerhalb des neuen Rasters.", cell_key(cell.x, cell.y, cell.z)), [cell_key(cell.x, cell.y, cell.z)]);
    }
    protocol::MutationOutcome::new(Grid3dDiff {
        width: Some(payload.width),
        height: Some(payload.height),
        depth: Some(payload.depth),
        cell_sizes_x: Some(Grid3dAxisPatch::resizing(&base.cell_sizes_x, payload.width)).filter(|patch| !patch.is_empty()),
        cell_sizes_y: Some(Grid3dAxisPatch::resizing(&base.cell_sizes_y, payload.height)).filter(|patch| !patch.is_empty()),
        cell_sizes_z: Some(Grid3dAxisPatch::resizing(&base.cell_sizes_z, payload.depth)).filter(|patch| !patch.is_empty()),
        ..Default::default()
    })
}
