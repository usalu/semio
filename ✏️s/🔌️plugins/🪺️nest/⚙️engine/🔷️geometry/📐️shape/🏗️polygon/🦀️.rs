//! 🏗️ Incremental closed-ring edge and hierarchy preparation.

use super::{Aabb, Polygon, LEAF};
use crate::problem::Point;

/// 🏗️ Borrows rings and builds one edge or skips one empty ring per work credit.
pub struct PolygonPreparation<'a> {
    rings: &'a [Vec<Point>],
    ring: usize,
    edge: usize,
    polygon: Polygon,
    leaf: Aabb,
    all: Aabb,
    complete: bool,
}

impl<'a> PolygonPreparation<'a> {
    /// 🆕️ Starts without copying input rings.
    pub fn new(rings: &'a [Vec<Point>]) -> Self {
        Self { rings, ring: 0, edge: 0, polygon: Polygon::default(), leaf: Aabb::EMPTY, all: Aabb::EMPTY, complete: false }
    }

    /// 📊️ Number of prepared edges.
    pub fn edge_count(&self) -> usize { self.polygon.from.len() }

    fn finish_leaf(&mut self) {
        self.all.add(self.leaf.min);
        self.all.add(self.leaf.max);
        self.polygon.leaves.push(self.leaf);
        self.leaf = Aabb::EMPTY;
    }

    /// ⏭️ Spends at most `budget` ring transitions, edges or finalization units.
    pub fn advance(&mut self, budget: usize) -> bool {
        for _ in 0..budget {
            if self.complete { break; }
            let Some(ring) = self.rings.get(self.ring) else {
                if self.polygon.from.len() % LEAF != 0 { self.finish_leaf(); }
                self.polygon.bounds = (!self.polygon.from.is_empty()).then_some(self.all);
                self.complete = true;
                continue;
            };
            if ring.is_empty() { self.ring += 1; continue; }
            let from = ring[self.edge];
            let to = ring[(self.edge + 1) % ring.len()];
            self.polygon.from.push(from);
            self.polygon.to.push(to);
            self.leaf.add(from);
            self.leaf.add(to);
            if self.polygon.from.len() % LEAF == 0 { self.finish_leaf(); }
            self.edge += 1;
            if self.edge == ring.len() { self.ring += 1; self.edge = 0; }
        }
        self.complete
    }

    /// 📤️ Takes a finished polygon without joining its output vectors.
    pub fn finish(self) -> Option<Polygon> { self.complete.then_some(self.polygon) }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
