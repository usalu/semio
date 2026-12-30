//! 🧮️ Incremental word alignment using two rolling score rows and one traceback direction per cell.

use std::num::NonZeroUsize;

/// 🧭️ A retained alignment step in the original document order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordDirection { Pair, Add, Remove }

/// 📑️ A word alignment building its traceback in bounded turns.
pub struct WordAlignment<'a> {
    earlier: &'a [&'a str],
    current: &'a [&'a str],
    transpose: bool,
    columns: usize,
    cells: usize,
    previous: Vec<u32>,
    next: Vec<u32>,
    directions: Vec<WordDirection>,
}

impl<'a> WordAlignment<'a> {
    /// 📏️ Bounds the traceback allocation before holding the two source ranges.
    pub fn new(earlier: &'a [&'a str], current: &'a [&'a str], maximum_cells: usize) -> Option<Self> {
        let cells = earlier.len().checked_mul(current.len())?;
        if cells > maximum_cells || earlier.len().min(current.len()) > u32::MAX as usize { return None; }
        let transpose = current.len() > earlier.len();
        let columns = earlier.len().min(current.len());
        let width = columns.checked_add(1)?;
        let mut directions = Vec::new();
        directions.try_reserve_exact(cells).ok()?;
        let previous = vec![0; width];
        let next = vec![0; width];
        Some(Self { earlier, current, transpose, columns, cells, previous, next, directions })
    }

    /// 📊️ Written direction cells and the total needed for traceback.
    pub fn work_state(&self) -> (usize, usize) { (self.directions.len(), self.cells) }

    /// 📐️ The length of each score row.
    pub fn retained_row_width(&self) -> usize { self.previous.len() }

    /// ▶️ Writes at most the allotted cells and returns whether traceback is available.
    pub fn fill(&mut self, budget: NonZeroUsize) -> bool {
        let (done, total) = self.work_state();
        let end = done.saturating_add(budget.get()).min(total);
        for at in done..end {
            let index = total - at - 1;
            let (row, column) = (index / self.columns, index % self.columns);
            let (old, new, remove, add) = if self.transpose {
                (column, row, self.next[column + 1], self.previous[column])
            } else {
                (row, column, self.previous[column], self.next[column + 1])
            };
            let (score, direction) = if self.earlier[old] == self.current[new] {
                (self.previous[column + 1] + 1, WordDirection::Pair)
            } else if remove >= add {
                (remove, WordDirection::Remove)
            } else {
                (add, WordDirection::Add)
            };
            self.next[column] = score;
            self.directions.push(direction);
            if column == 0 { std::mem::swap(&mut self.previous, &mut self.next); }
        }
        end == total
    }

    /// 🧭️ Resolves the next direction from a completed trace in original document order.
    pub fn direction(&self, earlier: usize, current: usize) -> Option<WordDirection> {
        let (early_end, current_end) = (self.earlier.len(), self.current.len());
        if self.directions.len() != self.cells || earlier > early_end || current > current_end { return None; }
        match (earlier == early_end, current == current_end) {
            (true, true) => None,
            (true, false) => Some(WordDirection::Add),
            (false, true) => Some(WordDirection::Remove),
            (false, false) => {
                let (row, column) = if self.transpose { (current, earlier) } else { (earlier, current) };
                Some(self.directions[self.cells - (row * self.columns + column) - 1])
            }
        }
    }
}
