//! 🧊 Logical gaps around a fixed-plus-scrolling table window.

/// 📏 Returns the row counts between and after the two materialized bands.
pub(super) fn band_spacers(total: u32, offset: u32, materialized: usize, fixed: u32) -> Option<(u32, u32)> {
    let materialized = u32::try_from(materialized).ok()?;
    let scrolling = materialized.checked_sub(fixed)?;
    let lead = offset.checked_sub(fixed)?;
    let trail = total.checked_sub(offset.checked_add(scrolling)?)?;
    Some((lead, trail))
}
