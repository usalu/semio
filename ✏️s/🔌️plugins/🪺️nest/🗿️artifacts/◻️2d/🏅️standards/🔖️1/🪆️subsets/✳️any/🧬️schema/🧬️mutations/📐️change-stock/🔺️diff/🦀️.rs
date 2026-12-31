//! 🔺️ Sparse diff builder of `change-stock`.

use crate::diff::{Nest2dDiff, Nest2dStockDelta, Nest2dStockPatch};
use crate::schema::snapshot::{stock, validate_stock, Nest2dRefusal, Nest2dSnapshot, Nest2dStock};
use crate::schema::mutations::support::{missing_stock, sparse_outcome};
use super::StockFieldEdit;

pub(super) fn changed(payload: &super::ChangeStock, current: &Nest2dStock) -> Result<Nest2dStock, Nest2dRefusal> {
    let mut updated = current.clone();
    macro_rules! field {
        ($($name:ident).+, $expected:expr, $replacement:expr) => {{
            if &current.$($name).+ != $expected {
                return Err(Nest2dRefusal::new("mutation.conflict", "stock field changed", "Materialfeld wurde geändert", &payload.id));
            }
            updated.$($name).+ = $replacement.clone();
        }};
    }
    match &payload.edit {
        StockFieldEdit::Label { expected, replacement } => field!(label, expected, replacement),
        StockFieldEdit::Outline { expected, replacement } => field!(outline, expected, replacement),
        StockFieldEdit::Holes { expected, replacement } => field!(holes, expected, replacement),
        StockFieldEdit::Zones { expected, replacement } => field!(zones, expected, replacement),
        StockFieldEdit::Cost { expected, replacement } => field!(cost, expected, replacement),
        StockFieldEdit::Material { expected, replacement } => field!(material, expected, replacement),
        StockFieldEdit::Thickness { expected, replacement } => field!(thickness, expected, replacement),
        StockFieldEdit::GrainDegrees { expected, replacement } => field!(grain_degrees, expected, replacement),
        StockFieldEdit::Remnant { expected, replacement } => field!(remnant, expected, replacement),
        StockFieldEdit::MarginLeft { expected, replacement } => field!(margin.left, expected, replacement),
        StockFieldEdit::MarginRight { expected, replacement } => field!(margin.right, expected, replacement),
        StockFieldEdit::MarginTop { expected, replacement } => field!(margin.top, expected, replacement),
        StockFieldEdit::MarginBottom { expected, replacement } => field!(margin.bottom, expected, replacement),
    }
    validate_stock(&updated)?;
    Ok(updated)
}

/// 🔺️ Builds a row delta independent of other stock and placement rows.
pub fn diff(payload: &super::ChangeStock, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
    let projected = stock(base, &payload.id).ok_or_else(|| missing_stock(&payload.id)).and_then(|current| {
        let next = changed(payload, current)?;
        Ok((next != *current).then(|| Nest2dDiff {
            stock: Nest2dStockDelta::modification(payload.id.clone(), Nest2dStockPatch::between(current, &next)),
            ..Default::default()
        }))
    });
    sparse_outcome(projected)
}
