//! 🔺️ Sparse diff builder for `ResizeGrid` — the two extent lanes PLUS the cascade: every pinned,
//! masked and restricted cell that falls outside the new extent is removed in the same atomic delta.

use crate::diff::{Grid2dDiff, Grid2dMaskedDelta, Grid2dPinnedDelta, Grid2dRestrictedDelta};
use crate::schema::snapshot::Grid2dSnapshot;

pub fn diff(payload: &super::ResizeGrid, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
    if payload.width == 0 || payload.height == 0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Grid extent must be positive, got {}×{}.", payload.width, payload.height), ["grid".to_string()]);
    }
    if payload.width > crate::schema::snapshot::WFC_GRID2D_MAX_EXTENT || payload.height > crate::schema::snapshot::WFC_GRID2D_MAX_EXTENT {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Grid extent may not exceed {max}×{max} cells, got {}×{}.", payload.width, payload.height, max = crate::schema::snapshot::WFC_GRID2D_MAX_EXTENT), ["grid".to_string()]);
    }
    if base.width == payload.width && base.height == payload.height {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Grid is already {}×{}.", payload.width, payload.height));
    }
    let outside = |x: u32, y: u32| x >= payload.width || y >= payload.height;
    let pinned_removed: Vec<usize> = base.pinned.iter().enumerate().filter(|(_, cell)| outside(cell.x, cell.y)).map(|(index, _)| index).collect();
    let masked_removed: Vec<usize> = base.masked.iter().enumerate().filter(|(_, cell)| outside(cell.x, cell.y)).map(|(index, _)| index).collect();
    let restricted_removed: Vec<usize> = base.restricted.iter().enumerate().filter(|(_, cell)| outside(cell.x, cell.y)).map(|(index, _)| index).collect();
    let dropped = pinned_removed.len() + masked_removed.len() + restricted_removed.len();
    let outcome = protocol::MutationOutcome::new(Grid2dDiff { width: Some(payload.width), height: Some(payload.height), pinned: Grid2dPinnedDelta::removals(&base.pinned, &pinned_removed), masked: Grid2dMaskedDelta::removals(&base.masked, &masked_removed), restricted: Grid2dRestrictedDelta::removals(&base.restricted, &restricted_removed), ..Default::default() });
    if dropped == 0 {
        outcome
    } else {
        outcome.info("mutation.cascade", format!("Resizing to {}×{} also dropped {dropped} cell state(s) outside the new extent.", payload.width, payload.height))
    }
}
