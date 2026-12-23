//! 🔺️ Sparse diff builder for `UnrestrictCell`.

use crate::diff::{Grid3dDiff, Grid3dRestrictedDelta};
use crate::schema::snapshot::*;

pub fn diff(payload: &super::UnrestrictCell, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    let key = cell_key(payload.x, payload.y, payload.z);
    if restricted_index(base, payload.x, payload.y, payload.z).is_none() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Cell {key} carries no restriction."), [key]);
    }
    protocol::MutationOutcome::new(Grid3dDiff { restricted: Grid3dRestrictedDelta::removal(&base.restricted, base.restricted.iter().position(|row| protocol::list_delta::Keyed::key(row) == key).unwrap_or(usize::MAX)), ..Default::default() })
}
