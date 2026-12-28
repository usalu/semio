//! 🧊 Exact correspondence between logical columns and materialized cells.

use super::FrozenAxis;

/// 🧮️ Requires a nonempty pick-ID list to match the materialized cell count.
pub(super) fn validate_id_count(cell_count: usize, id_count: Option<usize>) -> Result<(), &'static str> {
    if id_count.is_some_and(|count| count != cell_count) { return Err("table-window.cell-id-count"); }
    Ok(())
}

/// 🔗️ Binds each cell to its logical column and refuses incomplete or ambiguous input.
pub(super) fn indexed_cells<T>(columns: &FrozenAxis, cells: impl IntoIterator<Item = T>, id_count: Option<usize>, limit: usize) -> Result<Vec<(usize, T)>, &'static str> {
    if columns.fixed.start != 0 || columns.fixed.end > columns.scroll.start || columns.scroll.start > columns.scroll.end || columns.len() > limit { return Err("table-window.indexed-columns"); }
    validate_id_count(columns.len(), id_count)?;
    let mut cells = cells.into_iter();
    let mut pairs = Vec::with_capacity(columns.len());
    for column in columns.indices() { pairs.push((column, cells.next().ok_or("table-window.indexed-cell-count")?)); }
    if cells.next().is_some() { return Err("table-window.indexed-cell-count"); }
    Ok(pairs)
}
