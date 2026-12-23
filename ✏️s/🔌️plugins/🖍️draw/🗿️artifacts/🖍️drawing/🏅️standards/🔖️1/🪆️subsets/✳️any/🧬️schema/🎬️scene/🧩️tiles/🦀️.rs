//! 🧩️ The order in which a large drawing is painted: canvas tiles with their nodes in paint order, the visible tiles
//! first, produced a bounded step at a time, and tiles with an unchanged key reused.

use std::collections::BTreeMap;

/// 🔢️ A node spanning more tiles than this is wide: it joins every tile instead of being binned.
pub const WIDE_TILES: f64 = 64.0;

/// 📦️ The painted bounds `[x0, y0, x1, y1]` of one node and the key of everything that changes its pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileItem {
    pub bounds: [f64; 4],
    pub key: u64,
}

/// 🧱️ One tile: its column and row, its nodes in paint order, the key of their sequence and whether it is unchanged.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub at: [i64; 2],
    pub members: Vec<usize>,
    pub key: u64,
    pub visible: bool,
    pub reused: bool,
}

/// ⏭️ The outcome of one step.
#[derive(Clone, Debug, PartialEq)]
pub enum TileStep {
    Working,
    Tile(Tile),
    Done,
}

/// 🗓️ A resumable schedule over one list of items.
#[derive(Debug)]
pub struct TileSchedule {
    size: f64,
    viewport: [f64; 4],
    previous: BTreeMap<[i64; 2], u64>,
    bins: BTreeMap<[i64; 2], Vec<usize>>,
    wide: Vec<usize>,
    order: Vec<[i64; 2]>,
    binned: usize,
    emitted: usize,
    ordered: bool,
}

impl TileSchedule {
    /// 🌱️ A schedule of square tiles of `size` document units for `viewport`, against the keys of the last picture.
    pub fn new(size: f64, viewport: [f64; 4], previous: BTreeMap<[i64; 2], u64>) -> Self {
        Self { size: size.max(1e-6), viewport, previous, bins: BTreeMap::new(), wide: Vec::new(), order: Vec::new(), binned: 0, emitted: 0, ordered: false }
    }

    fn span(&self, bounds: [f64; 4]) -> [i64; 4] {
        bounds.map(|value| (value / self.size).floor() as i64)
    }

    fn visible(&self, [x, y]: [i64; 2]) -> bool {
        let [x0, y0, x1, y1] = self.viewport;
        (x as f64) * self.size < x1 && (x as f64 + 1.0) * self.size > x0 && (y as f64) * self.size < y1 && (y as f64 + 1.0) * self.size > y0
    }

    fn bin(&mut self, index: usize, bounds: [f64; 4]) {
        if !bounds.iter().all(|value| value.is_finite()) {
            return;
        }
        let [x0, y0, x1, y1] = self.span(bounds);
        if (x1 as f64 - x0 as f64 + 1.0) * (y1 as f64 - y0 as f64 + 1.0) > WIDE_TILES {
            self.wide.push(index);
            return;
        }
        for x in x0..=x1 {
            for y in y0..=y1 {
                self.bins.entry([x, y]).or_default().push(index);
            }
        }
    }

    fn arrange(&mut self) {
        if !self.wide.is_empty() {
            let [x0, y0, x1, y1] = self.span(self.viewport);
            for x in x0..=x1 {
                for y in y0..=y1 {
                    if self.visible([x, y]) {
                        self.bins.entry([x, y]).or_default();
                    }
                }
            }
        }
        let [x0, y0, x1, y1] = self.viewport;
        let centre = [(x0 + x1) / 2.0 / self.size, (y0 + y1) / 2.0 / self.size];
        let distance = |[x, y]: [i64; 2]| (x as f64 + 0.5 - centre[0]).powi(2) + (y as f64 + 0.5 - centre[1]).powi(2);
        let mut order: Vec<[i64; 2]> = self.bins.keys().copied().collect();
        order.sort_by(|&a, &b| self.visible(b).cmp(&self.visible(a)).then(distance(a).total_cmp(&distance(b))).then([a[1], a[0]].cmp(&[b[1], b[0]])));
        self.order = order;
        self.ordered = true;
    }

    /// 🏃️ Bins at most `budget` items, then arranges the tiles once, then returns one tile per call.
    pub fn step(&mut self, items: &[TileItem], budget: usize) -> TileStep {
        if self.binned < items.len() {
            let end = items.len().min(self.binned + budget.max(1));
            for index in self.binned..end {
                self.bin(index, items[index].bounds);
            }
            self.binned = end;
            return TileStep::Working;
        }
        if !self.ordered {
            self.arrange();
            return TileStep::Working;
        }
        let Some(&at) = self.order.get(self.emitted) else { return TileStep::Done };
        self.emitted += 1;
        let mut members = self.bins.get(&at).cloned().unwrap_or_default();
        members.extend_from_slice(&self.wide);
        members.sort_unstable();
        let key = members.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, &index| (hash ^ items[index].key).wrapping_mul(0x0000_0100_0000_01b3));
        TileStep::Tile(Tile { at, members, key, visible: self.visible(at), reused: self.previous.get(&at) == Some(&key) })
    }

    /// 🗑️ Tiles of the last picture that hold nothing any more, once the schedule is arranged.
    pub fn dropped(&self) -> Vec<[i64; 2]> {
        self.previous.keys().filter(|at| self.ordered && !self.bins.contains_key(*at)).copied().collect()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
