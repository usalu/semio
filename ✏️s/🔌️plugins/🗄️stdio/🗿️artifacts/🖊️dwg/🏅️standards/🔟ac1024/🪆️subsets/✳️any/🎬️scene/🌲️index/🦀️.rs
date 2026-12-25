//! 🌲️ Hierarchical hash grid over boxes: constant-time insert and remove, sub-millisecond window queries.

use std::collections::{BTreeMap, HashMap};

use crate::scene::math::{overlaps, Rect};

type Cell = (i64, i64);

#[derive(Clone, Debug, Default)]
pub struct Grid {
    levels: BTreeMap<i32, HashMap<Cell, Vec<(u64, Rect)>>>,
}

fn level(rect: Rect) -> i32 {
    let extent = (rect[2] - rect[0]).max(rect[3] - rect[1]);
    if extent > 0.0 { (extent.log2().ceil() as i32 + 1).clamp(-10, 60) } else { -10 }
}

fn cell(level: i32, x: f64, y: f64) -> Cell {
    let size = 2f64.powi(level);
    ((x / size).floor() as i64, (y / size).floor() as i64)
}

impl Grid {
    pub fn insert(&mut self, key: u64, rect: Rect) {
        if rect[0] <= rect[2] && rect[1] <= rect[3] {
            let level = level(rect);
            self.levels.entry(level).or_default().entry(cell(level, rect[0], rect[1])).or_default().push((key, rect));
        }
    }

    pub fn remove(&mut self, key: u64, rect: Rect) {
        let level = level(rect);
        let Some(cells) = self.levels.get_mut(&level) else { return };
        let at = cell(level, rect[0], rect[1]);
        if let Some(entries) = cells.get_mut(&at) {
            entries.retain(|entry| entry.0 != key);
            if entries.is_empty() {
                cells.remove(&at);
            }
        }
        if cells.is_empty() {
            self.levels.remove(&level);
        }
    }

    /// 🔎️ Keys of every box overlapping `window`.
    pub fn query(&self, window: Rect, mut found: impl FnMut(u64)) {
        for (&level, cells) in &self.levels {
            let size = 2f64.powi(level);
            let (low, high) = (cell(level, window[0] - size, window[1] - size), cell(level, window[2], window[3]));
            let mut visit = |entries: &Vec<(u64, Rect)>| entries.iter().filter(|entry| overlaps(entry.1, window)).for_each(|entry| found(entry.0));
            let span = (high.0.saturating_sub(low.0).saturating_add(1) as u128).saturating_mul(high.1.saturating_sub(low.1).saturating_add(1) as u128);
            if span > cells.len() as u128 {
                cells.iter().filter(|(at, _)| at.0 >= low.0 && at.0 <= high.0 && at.1 >= low.1 && at.1 <= high.1).for_each(|(_, entries)| visit(entries));
            } else {
                for x in low.0..=high.0 {
                    for y in low.1..=high.1 {
                        if let Some(entries) = cells.get(&(x, y)) {
                            visit(entries);
                        }
                    }
                }
            }
        }
    }
}
