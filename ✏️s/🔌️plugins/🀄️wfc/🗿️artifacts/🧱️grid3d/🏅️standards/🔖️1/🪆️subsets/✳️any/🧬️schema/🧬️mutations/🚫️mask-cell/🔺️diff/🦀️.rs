//! 🔺️ Sparse diff builder for `MaskCell` — an id-keyed delta over `Grid3dSnapshot`, never a
//! whole-snapshot capture.

use crate::diff::{skipped_cell, Grid3dDiff, Grid3dRow, Grid3dMaskedDelta};
use crate::schema::snapshot::*;

pub fn diff(payload: &super::MaskCell, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    let key = cell_key(payload.cell.x, payload.cell.y, payload.cell.z);
    if !cell_in_grid(base, payload.cell.x, payload.cell.y, payload.cell.z) {
        return skipped_cell(key.clone(), &format!("Cell {key} is outside the grid."), &format!("Die Zelle {key} liegt außerhalb des Rasters."));
    }
    if pinned_index(base, payload.cell.x, payload.cell.y, payload.cell.z).is_some() {
        return skipped_cell(key.clone(), &format!("Cell {key} is pinned; unpin it before masking."), &format!("Die Zelle {key} ist angeheftet; vor dem Ausblenden die Anheftung lösen."));
    }
    if restricted_index(base, payload.cell.x, payload.cell.y, payload.cell.z).is_some() {
        return skipped_cell(key.clone(), &format!("Cell {key} is restricted; release it before masking."), &format!("Die Zelle {key} ist eingeschränkt; vor dem Ausblenden die Einschränkung aufheben."));
    }
    if masked_index(base, payload.cell.x, payload.cell.y, payload.cell.z).is_some() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Cell {key} is already masked. / Die Zelle {key} ist bereits ausgeblendet."));
    }
    protocol::MutationOutcome::new(Grid3dDiff { masked: Grid3dMaskedDelta::insertion(Grid3dRow::insert_at(&base.masked, &payload.cell), payload.cell), ..Default::default() })
}
