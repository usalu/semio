//! 🧊 Interpret SpreadsheetML frozen split positions as worksheet cell counts.

use super::{PaneState, WorksheetPaneAttributes};

/// 📐 The number of fixed logical rows and columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrozenGrid { pub rows: usize, pub columns: usize }

fn count(raw: Option<&str>, maximum: usize) -> Result<usize, &'static str> {
    let Some(raw) = raw else { return Ok(0) };
    if raw.len() > 64 { return Err("frozen pane count is too long"); }
    let value = raw.trim().parse::<f64>().map_err(|_| "frozen pane count is invalid")?;
    if !value.is_finite() || value < 0.0 || value.fract() != 0.0 || value > maximum as f64 { return Err("frozen pane count is invalid"); }
    Ok(value as usize)
}

/// 🧭 Converts frozen pane offsets to zero-based band sizes; split distances are not counts.
pub fn frozen_grid(state: PaneState, attributes: WorksheetPaneAttributes<'_>) -> Result<Option<FrozenGrid>, &'static str> {
    if state == PaneState::Split { return Ok(None); }
    Ok(Some(FrozenGrid { rows: count(attributes.y_split, 1_048_576)?, columns: count(attributes.x_split, 16_384)? }))
}
