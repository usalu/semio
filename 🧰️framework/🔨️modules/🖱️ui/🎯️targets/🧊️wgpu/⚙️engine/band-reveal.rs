//! 🧊 Selection reveal for a fixed-plus-scrolling column band.

pub(super) fn reveal_columns_banded(total: u32, offset: u32, length: u32, fixed: u32, target: u32) -> Option<(u32, u32)> {
    let axis = ui_contract::TableBandAxis::new(fixed, offset, length as usize, total)?;
    if target >= total { return None; }
    if axis.logical_to_materialized(target).is_some() { return Some((offset, length)); }
    let scrolling = length.checked_sub(fixed)?;
    if scrolling == 0 { return None; }
    let next = target.saturating_sub(scrolling / 2).max(fixed).min(total - scrolling);
    Some((next, length))
}

