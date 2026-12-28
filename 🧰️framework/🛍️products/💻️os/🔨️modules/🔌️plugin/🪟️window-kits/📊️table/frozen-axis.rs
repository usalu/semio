//! 🧊 Logical fixed and scrolling bands for a windowed table axis.

use std::ops::Range;

/// ↔️ Two ordered, disjoint slices of one logical axis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrozenAxis {
    pub fixed: Range<usize>,
    pub scroll: Range<usize>,
}

impl FrozenAxis {
    /// 📐 Clips both bands to the axis and removes their overlap.
    pub fn new(total: usize, frozen: usize, offset: usize, len: usize) -> Self {
        let fixed_end = frozen.min(total);
        let scroll_start = offset.min(total).max(fixed_end);
        let scroll_end = offset.saturating_add(len).min(total).max(scroll_start);
        Self { fixed: 0..fixed_end, scroll: scroll_start..scroll_end }
    }

    /// 🔢 Returns the number of materialized entries in both bands.
    pub fn len(&self) -> usize { self.fixed.len() + self.scroll.len() }

    /// 🧭 Iterates original logical coordinates in display order.
    pub fn indices(&self) -> impl Iterator<Item = usize> + '_ { self.fixed.clone().chain(self.scroll.clone()) }
}
