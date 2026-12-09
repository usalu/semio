//! 🗂️ Domain-neutral uniform spatial grid over axis-aligned rectangles: built once from a list of item bounds, queried per pointer move by a window so the cost follows the window and the items near it, never the item count.
//!
//! Items are the indices of the bounds handed to [`SpatialGrid::build`]. An item is registered in every cell its bounds touch (an item touching more than [`LONG_CELLS`] cells is kept apart and scanned by every query), and a query reports each
//! item at most once without any per-query allocation: the item is reported only from the cell holding the lower corner of the overlap of the item and the window. Everything is deterministic (ordered cells, no hashing, no randomness);
//! results are visited in cell order, so a caller that needs a stable winner orders by item index itself.
//! Checked against a brute-force scan of all bounds in `🧪️tests/🔬️unit`.

use crate::Rect;
use std::collections::BTreeMap;

/// 🧱️ The most cells an item may occupy before it is scanned by every query instead.
pub const LONG_CELLS: i64 = 64;

type Cell = (i64, i64);

/// 🗂️ A uniform grid of item bounds.
#[derive(Clone, Debug)]
pub struct SpatialGrid {
    size: f64,
    bounds: Vec<Rect>,
    cells: BTreeMap<Cell, Vec<u32>>,
    long: Vec<u32>,
}

/// 📏️ What one query touched: the items it tested against the window (the cost) and the ones that overlapped it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QueryCost {
    pub visited: usize,
    pub reported: usize,
}

impl SpatialGrid {
    /// 🏗️ Builds the grid of `bounds`; `cell` is the cell edge, or `None` to derive it from the items (the larger of the mean item extent and the edge of an even spread over the total area).
    pub fn build(bounds: Vec<Rect>, cell: Option<f64>) -> Self {
        let size = cell.filter(|size| size.is_finite() && *size > 0.0).unwrap_or_else(|| Self::derived(&bounds));
        let mut grid = Self { size, bounds, cells: BTreeMap::new(), long: Vec::new() };
        for index in 0..grid.bounds.len() {
            let ((x0, y0), (x1, y1)) = grid.range(grid.bounds[index]);
            if (x1 - x0 + 1).saturating_mul(y1 - y0 + 1) > LONG_CELLS {
                grid.long.push(index as u32);
                continue;
            }
            for x in x0..=x1 {
                for y in y0..=y1 {
                    grid.cells.entry((x, y)).or_default().push(index as u32);
                }
            }
        }
        grid
    }

    fn derived(bounds: &[Rect]) -> f64 {
        let Some(first) = bounds.first() else { return 1.0 };
        let (mut x0, mut y0, mut x1, mut y1) = (first.x0(), first.y0(), first.x1(), first.y1());
        let mut extent = 0.0;
        for rect in bounds {
            x0 = x0.min(rect.x0());
            y0 = y0.min(rect.y0());
            x1 = x1.max(rect.x1());
            y1 = y1.max(rect.y1());
            extent += rect.width().max(rect.height());
        }
        let spread = ((x1 - x0).max(1e-9) * (y1 - y0).max(1e-9) / bounds.len() as f64).sqrt();
        let size = spread.max(extent / bounds.len() as f64);
        if size.is_finite() && size > 1e-9 { size } else { 1.0 }
    }

    fn cell_of(&self, value: f64) -> i64 {
        (value / self.size).floor().clamp(-1e15, 1e15) as i64
    }

    fn range(&self, rect: Rect) -> (Cell, Cell) {
        ((self.cell_of(rect.x0()), self.cell_of(rect.y0())), (self.cell_of(rect.x1()), self.cell_of(rect.y1())))
    }

    /// 🔢️ The number of items.
    pub fn len(&self) -> usize {
        self.bounds.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bounds.is_empty()
    }

    /// 📦️ The bounds of item `index`.
    pub fn bounds(&self, index: u32) -> Rect {
        self.bounds[index as usize]
    }

    /// 🔎️ Calls `visit` once for every item whose bounds overlap `window` (touching counts) and returns what the query cost.
    pub fn query(&self, window: Rect, mut visit: impl FnMut(u32)) -> QueryCost {
        let mut cost = QueryCost::default();
        let test = |index: u32, cost: &mut QueryCost, visit: &mut dyn FnMut(u32)| {
            cost.visited += 1;
            let rect = self.bounds[index as usize];
            if rect.x0() <= window.x1() && rect.x1() >= window.x0() && rect.y0() <= window.y1() && rect.y1() >= window.y0() {
                cost.reported += 1;
                visit(index);
            }
        };
        for &index in &self.long {
            test(index, &mut cost, &mut visit);
        }
        let ((wx0, wy0), (wx1, wy1)) = self.range(window);
        let spans = (wx1 - wx0 + 1).saturating_mul(wy1 - wy0 + 1);
        let owner = |index: u32, cell: Cell| {
            let ((ix0, iy0), _) = self.range(self.bounds[index as usize]);
            cell == (ix0.max(wx0), iy0.max(wy0))
        };
        if spans as usize > self.cells.len() {
            for (&cell, items) in &self.cells {
                if cell.0 < wx0 || cell.0 > wx1 || cell.1 < wy0 || cell.1 > wy1 {
                    continue;
                }
                for &index in items.iter().filter(|index| owner(**index, cell)) {
                    test(index, &mut cost, &mut visit);
                }
            }
            return cost;
        }
        for x in wx0..=wx1 {
            for (cell, items) in self.cells.range((x, wy0)..=(x, wy1)) {
                for &index in items.iter().filter(|index| owner(**index, *cell)) {
                    test(index, &mut cost, &mut visit);
                }
            }
        }
        cost
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
