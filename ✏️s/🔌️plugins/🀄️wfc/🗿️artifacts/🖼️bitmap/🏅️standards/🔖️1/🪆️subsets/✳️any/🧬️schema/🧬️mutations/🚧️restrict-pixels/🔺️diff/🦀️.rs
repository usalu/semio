//! 🔺️ Validates one restriction batch and replaces the restriction rows it changes.
use crate::diff::BitmapDiff;
use crate::schema::snapshot::{pin_key, restricted_with, BitmapSnapshot};

pub fn diff(payload: &super::RestrictPixels, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
    let ordered = payload.cells.windows(2).all(|pair| (pair[0].y, pair[0].x) < (pair[1].y, pair[1].x));
    if !ordered || payload.cells.iter().any(|cell| cell.x >= base.output.width || cell.y >= base.output.height) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "Restricted cells must be unique output cells in row-major order.", ["restricted".to_string()]);
    }
    let addressed: std::collections::BTreeSet<(u32, u32)> = payload.cells.iter().map(|cell| (cell.y, cell.x)).collect();
    let rows_ordered = payload.allowed.windows(2).all(|pair| (pair[0].y, pair[0].x, pair[0].color) < (pair[1].y, pair[1].x, pair[1].color));
    if !rows_ordered {
        return protocol::MutationOutcome::fatal("mutation.invariant", "Allowed colours must be unique and ordered by cell and colour.", ["restricted".to_string()]);
    }
    if let Some(row) = payload.allowed.iter().find(|row| !addressed.contains(&(row.y, row.x)) || row.color as usize >= base.input.palette.len()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "An allowed colour must name an addressed cell and a palette colour.", [pin_key(row.x, row.y)]);
    }
    let restricted = restricted_with(&base.restricted, &payload.cells, &payload.allowed);
    if restricted == base.restricted {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The output already carries these restrictions.");
    }
    protocol::MutationOutcome::new(BitmapDiff { restricted: Some(restricted), ..Default::default() })
}
