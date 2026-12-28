//! 🧊️ Bounded fixed and scrolling worksheet coordinates.

use std::ops::Range;

/// 📏️ Zero-based leading fixed and disjoint scrolling ranges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetAxisBands {
    pub fixed_end: usize,
    pub scroll_start: usize,
    pub scroll_end: usize,
}

impl WorksheetAxisBands {
    /// 📐️ Number of coordinates in both ranges after admission.
    pub fn len(self) -> usize { self.fixed_end.saturating_add(self.scroll_end.saturating_sub(self.scroll_start)) }
    /// 🎯️ Tests membership in either admitted range.
    pub fn contains(self, index: usize) -> bool { index < self.fixed_end || (self.scroll_start..self.scroll_end).contains(&index) }
    /// 🪟️ Returns the fixed range followed by the scrolling range.
    pub fn ranges(self) -> [Range<usize>; 2] { [0..self.fixed_end, self.scroll_start..self.scroll_end] }
    fn valid(self, limit: usize) -> bool { self.fixed_end <= self.scroll_start && self.scroll_start <= self.scroll_end && self.scroll_end <= limit }
}

/// 🧮️ Admitted worksheet bands with a bounded coordinate product.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetBandPlan { rows: WorksheetAxisBands, columns: WorksheetAxisBands }

impl WorksheetBandPlan {
    /// ✅️ Admits disjoint worksheet ranges whose Cartesian product fits the caller's budget.
    pub fn new(rows: WorksheetAxisBands, columns: WorksheetAxisBands, row_limit: usize, column_limit: usize, max_cells: usize) -> Option<Self> {
        if !rows.valid(row_limit) || !columns.valid(column_limit) || rows.len().checked_mul(columns.len())? > max_cells { return None; }
        Some(Self { rows, columns })
    }
    /// ↕️ Admitted row ranges.
    pub fn rows(self) -> WorksheetAxisBands { self.rows }
    /// ↔️ Admitted column ranges.
    pub fn columns(self) -> WorksheetAxisBands { self.columns }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_admits_only_disjoint_budgeted_coordinates() {
        for line in include_str!("bands-fixture.tsv").lines() {
            let fields: Vec<_> = line.split('\t').collect();
            let n = |index: usize| fields[index].parse::<usize>().unwrap();
            let rows = WorksheetAxisBands { fixed_end: n(0), scroll_start: n(1), scroll_end: n(2) };
            let columns = WorksheetAxisBands { fixed_end: n(3), scroll_start: n(4), scroll_end: n(5) };
            let plan = WorksheetBandPlan::new(rows, columns, 1_048_576, 16_384, n(6));
            assert_eq!(plan.is_some(), n(7) == 1);
            if let Some(plan) = plan {
                let expected = |index: usize| if fields[index] == "-" { vec![] } else { fields[index].split(',').map(|value| value.parse::<usize>().unwrap()).collect() };
                for (axis, values) in [(plan.rows(), expected(8)), (plan.columns(), expected(9))] {
                    let actual: Vec<_> = axis.ranges().into_iter().flatten().collect();
                    assert_eq!(actual, values);
                    assert!((0..40).all(|value| axis.contains(value) == values.contains(&value)));
                }
            }
        }
        let huge = WorksheetAxisBands { fixed_end: usize::MAX, scroll_start: usize::MAX, scroll_end: usize::MAX };
        assert!(WorksheetBandPlan::new(huge, huge, usize::MAX, usize::MAX, usize::MAX).is_none());
    }
}
