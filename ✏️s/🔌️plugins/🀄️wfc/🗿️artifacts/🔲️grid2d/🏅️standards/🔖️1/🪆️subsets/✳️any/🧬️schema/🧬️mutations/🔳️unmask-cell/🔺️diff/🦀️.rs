//! 🔺️ Sparse diff builder for `UnmaskCell` — one removal from `masked`.

use crate::diff::{cell_id, Grid2dDiff, Grid2dMaskedDelta};
use crate::schema::snapshot::Grid2dSnapshot;

pub fn diff(payload: &super::UnmaskCell, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
    if !base.masked.iter().any(|cell| cell.x == payload.x && cell.y == payload.y) {
        return protocol::MutationOutcome::empty().warning("mutation.partial", format!("Cell ({}, {}) is skipped, it is not masked. / Zelle ({}, {}) übersprungen, sie ist nicht ausgeblendet.", payload.x, payload.y, payload.x, payload.y));
    }
    protocol::MutationOutcome::new(Grid2dDiff { masked: Grid2dMaskedDelta::removal(&base.masked, base.masked.iter().position(|row| protocol::list_delta::Keyed::key(row) == cell_id(payload.x, payload.y)).unwrap_or(usize::MAX)), ..Default::default() })
}
