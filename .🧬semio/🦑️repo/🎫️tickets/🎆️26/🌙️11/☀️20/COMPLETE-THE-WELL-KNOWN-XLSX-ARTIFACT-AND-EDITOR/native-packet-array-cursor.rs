//! 🔲 Bounded validation of decoded native clipboard array coverage.

use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub struct Bounds { pub top: u32, pub left: u32, pub bottom: u32, pub right: u32 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure { CellCapacity, ArrayBounds, ArrayOutside, ArrayOverlap }

#[derive(Debug, PartialEq, Eq)]
pub enum Poll { Pending, Complete, Failed(Failure) }

#[derive(Clone, Copy)]
enum Phase { Count, Array, Cell, Done, Failed(Failure) }

/// 🧭 Retains one position between turns; inputs remain borrowed for the whole validation.
pub struct ArrayCursor<'a> {
    rows: &'a [usize], arrays: &'a [Bounds], max_cells: usize, phase: Phase,
    row: usize, count: usize, array: usize, y: u32, x: u32, occupied: BTreeSet<(u32, u32)>,
}

impl<'a> ArrayCursor<'a> {
    pub fn new(rows: &'a [usize], arrays: &'a [Bounds], max_cells: usize) -> Self {
        Self { rows, arrays, max_cells, phase: Phase::Count, row: 0, count: 0, array: 0, y: 0, x: 0, occupied: BTreeSet::new() }
    }

    /// ⏯️ Executes at most one row count, array admission, or covered-cell check per unit.
    pub fn advance(&mut self, units: usize) -> Poll {
        for _ in 0..units {
            match self.phase {
                Phase::Count => {
                    if let Some(length) = self.rows.get(self.row) {
                        self.count = self.count.saturating_add(*length); self.row += 1;
                    } else if self.count == 0 || self.count > self.max_cells {
                        self.phase = Phase::Failed(Failure::CellCapacity); return Poll::Failed(Failure::CellCapacity);
                    } else { self.phase = Phase::Array; }
                }
                Phase::Array => {
                    let Some(a) = self.arrays.get(self.array) else { self.phase = Phase::Done; return Poll::Complete };
                    if a.top > a.bottom || a.left > a.right { self.phase = Phase::Failed(Failure::ArrayBounds); return Poll::Failed(Failure::ArrayBounds); }
                    if a.bottom as usize >= self.rows.len() { self.phase = Phase::Failed(Failure::ArrayOutside); return Poll::Failed(Failure::ArrayOutside); }
                    self.y = a.top; self.x = a.left; self.phase = Phase::Cell;
                }
                Phase::Cell => {
                    let a = self.arrays[self.array];
                    if a.right as usize >= self.rows[self.y as usize] { self.phase = Phase::Failed(Failure::ArrayOutside); return Poll::Failed(Failure::ArrayOutside); }
                    if !self.occupied.insert((self.y, self.x)) { self.phase = Phase::Failed(Failure::ArrayOverlap); return Poll::Failed(Failure::ArrayOverlap); }
                    if self.x < a.right { self.x += 1; }
                    else if self.y < a.bottom { self.y += 1; self.x = a.left; }
                    else { self.array += 1; self.phase = Phase::Array; }
                }
                Phase::Done => return Poll::Complete,
                Phase::Failed(reason) => return Poll::Failed(reason),
            }
        }
        if matches!(self.phase, Phase::Done) { Poll::Complete } else { Poll::Pending }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_laws_match_serde_json_and_each_turn_size() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("native-packet-array-laws.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let rows: Vec<usize> = case["rows"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize).collect();
            let arrays: Vec<Bounds> = case["arrays"].as_array().unwrap().iter().map(|a| {
                let a = a.as_array().unwrap();
                let n = |i: usize| a[i].as_u64().unwrap() as u32;
                Bounds { top: n(0), left: n(1), bottom: n(2), right: n(3) }
            }).collect();
            for units in [1, 2, 19] {
                let mut cursor = ArrayCursor::new(&rows, &arrays, 16_384);
                assert_eq!(cursor.advance(0), Poll::Pending);
                let result = loop { match cursor.advance(units) { Poll::Pending => (), result => break result } };
                let expected = match case["result"].as_str().unwrap() {
                    "complete" => Poll::Complete, "capacity" => Poll::Failed(Failure::CellCapacity),
                    "bounds" => Poll::Failed(Failure::ArrayBounds), "outside" => Poll::Failed(Failure::ArrayOutside),
                    "overlap" => Poll::Failed(Failure::ArrayOverlap), _ => panic!("unknown case"),
                };
                assert_eq!(result, expected);
                assert_eq!(cursor.advance(1), expected);
            }
        }
    }
}
