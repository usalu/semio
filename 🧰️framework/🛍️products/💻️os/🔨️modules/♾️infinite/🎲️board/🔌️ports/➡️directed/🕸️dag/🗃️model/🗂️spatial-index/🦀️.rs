//! 🗂️ Spatial index of the DAG model: a uniform grid over axis-aligned boxes, updated item by item, whose query cost follows the queried area and not the size of the graph. See [`super`].

use super::*;
use std::cell::Cell;

/// 📏️ Edge of one grid cell in world units.
pub const DAG_INDEX_CELL: f64 = 256.0;

/// 📦️ Most cells one item is filed under; a larger one is kept in the always-visited list.
const DAG_INDEX_ITEM_CELLS: i64 = 64;

/// 🗂️ Items are addressed by their dense index in the owner's list.
#[derive(Default)]
pub struct DagSpatialIndex {
    cells: HashMap<(i32, i32), Vec<u32>>,
    large: Vec<u32>,
    boxes: Vec<Option<[f64; 4]>>,
    visited: Cell<u64>,
}

fn cell_of(value: f64) -> i32 {
    (value / DAG_INDEX_CELL).floor().clamp(-1.0e9, 1.0e9) as i32
}

fn span(rect: [f64; 4]) -> (i32, i32, i32, i32) {
    (cell_of(rect[0]), cell_of(rect[1]), cell_of(rect[2]), cell_of(rect[3]))
}

fn cell_count((x0, y0, x1, y1): (i32, i32, i32, i32)) -> i64 {
    (i64::from(x1) - i64::from(x0) + 1).saturating_mul(i64::from(y1) - i64::from(y0) + 1)
}

fn overlaps(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] <= b[2] && a[2] >= b[0] && a[1] <= b[3] && a[3] >= b[1]
}

impl DagSpatialIndex {
    pub fn len(&self) -> usize {
        self.boxes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.boxes.is_empty()
    }

    pub fn clear(&mut self) {
        self.cells.clear();
        self.large.clear();
        self.boxes.clear();
    }

    pub fn item_box(&self, item: usize) -> Option<[f64; 4]> {
        self.boxes.get(item).copied().flatten()
    }

    /// ➕️ Files `item` under `rect` (`x0`, `y0`, `x1`, `y1`), replacing its former box.
    pub fn set(&mut self, item: usize, rect: [f64; 4]) {
        if self.item_box(item) == Some(rect) {
            return;
        }
        self.remove(item);
        if item >= self.boxes.len() {
            self.boxes.resize(item + 1, None);
        }
        self.boxes[item] = Some(rect);
        let id = item as u32;
        let cells = span(rect);
        if cell_count(cells) > DAG_INDEX_ITEM_CELLS {
            self.large.push(id);
            return;
        }
        for x in cells.0..=cells.2 {
            for y in cells.1..=cells.3 {
                self.cells.entry((x, y)).or_default().push(id);
            }
        }
    }

    pub fn remove(&mut self, item: usize) {
        let Some(rect) = self.boxes.get_mut(item).and_then(Option::take) else {
            return;
        };
        let id = item as u32;
        let cells = span(rect);
        if cell_count(cells) > DAG_INDEX_ITEM_CELLS {
            self.large.retain(|entry| *entry != id);
            return;
        }
        for x in cells.0..=cells.2 {
            for y in cells.1..=cells.3 {
                if let Some(bucket) = self.cells.get_mut(&(x, y)) {
                    bucket.retain(|entry| *entry != id);
                    if bucket.is_empty() {
                        self.cells.remove(&(x, y));
                    }
                }
            }
        }
    }

    /// 🔎️ Items whose box touches `rect`, ascending, without duplicates.
    pub fn query(&self, rect: [f64; 4], out: &mut Vec<usize>) {
        out.clear();
        let cells = span(rect);
        let consider = |bucket: &[u32], out: &mut Vec<usize>| {
            for &id in bucket {
                let item = id as usize;
                if self.item_box(item).is_some_and(|found| overlaps(found, rect)) {
                    out.push(item);
                }
            }
        };
        let mut visited = 0u64;
        if cell_count(cells) > self.cells.len() as i64 {
            for (&(x, y), bucket) in &self.cells {
                visited += 1;
                if x >= cells.0 && x <= cells.2 && y >= cells.1 && y <= cells.3 {
                    consider(bucket, out);
                }
            }
        } else {
            for x in cells.0..=cells.2 {
                for y in cells.1..=cells.3 {
                    visited += 1;
                    if let Some(bucket) = self.cells.get(&(x, y)) {
                        consider(bucket, out);
                    }
                }
            }
        }
        consider(&self.large, out);
        out.sort_unstable();
        out.dedup();
        self.visited.set(self.visited.get() + visited);
    }

    /// 🧮️ Grid cells looked at by all queries so far.
    pub fn visited_cells(&self) -> u64 {
        self.visited.get()
    }
}
