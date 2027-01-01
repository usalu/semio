//! 🏗️ Incremental closed-ring edge and hierarchy preparation.

use super::{Aabb, Polygon, LEAF};
use crate::problem::Point;

struct EdgeBuilder {
    polygon: Polygon,
    leaf: Aabb,
    all: Aabb,
}

impl EdgeBuilder {
    fn new(capacity: usize) -> Self {
        Self { polygon: Polygon { from: Vec::with_capacity(capacity), to: Vec::with_capacity(capacity), leaves: Vec::with_capacity(capacity.div_ceil(LEAF)), bounds: None }, leaf: Aabb::EMPTY, all: Aabb::EMPTY }
    }

    fn finish_leaf(&mut self) {
        self.all.add(self.leaf.min);
        self.all.add(self.leaf.max);
        self.polygon.leaves.push(self.leaf);
        self.leaf = Aabb::EMPTY;
    }

    fn push(&mut self, from: Point, to: Point) {
        self.polygon.from.push(from);
        self.polygon.to.push(to);
        self.leaf.add(from);
        self.leaf.add(to);
        if self.polygon.from.len() % LEAF == 0 { self.finish_leaf(); }
    }

    fn finish(&mut self) {
        if self.polygon.from.len() % LEAF != 0 { self.finish_leaf(); }
        self.polygon.bounds = (!self.polygon.from.is_empty()).then_some(self.all);
    }
}

/// 🏗️ Borrows rings and builds one edge or skips one empty ring per work credit.
pub struct PolygonPreparation<'a> {
    rings: &'a [Vec<Point>],
    ring: usize,
    edge: usize,
    builder: EdgeBuilder,
    complete: bool,
}

impl<'a> PolygonPreparation<'a> {
    /// 🆕️ Starts without copying input rings.
    pub fn new(rings: &'a [Vec<Point>]) -> Self {
        Self { rings, ring: 0, edge: 0, builder: EdgeBuilder::new(0), complete: false }
    }

    /// 📊️ Number of prepared edges.
    pub fn edge_count(&self) -> usize { self.builder.polygon.from.len() }

    /// ⏭️ Spends at most `budget` ring transitions, edges or finalization units.
    pub fn advance(&mut self, budget: usize) -> bool {
        for _ in 0..budget {
            if self.complete { break; }
            let Some(ring) = self.rings.get(self.ring) else {
                self.builder.finish();
                self.complete = true;
                continue;
            };
            if ring.is_empty() { self.ring += 1; continue; }
            let from = ring[self.edge];
            let to = ring[(self.edge + 1) % ring.len()];
            self.builder.push(from, to);
            self.edge += 1;
            if self.edge == ring.len() { self.ring += 1; self.edge = 0; }
        }
        self.complete
    }

    /// 📤️ Takes a finished polygon without joining its output vectors.
    pub fn finish(self) -> Option<Polygon> { self.complete.then_some(self.builder.polygon) }
}

/// 🧱️ Builds a single ring from an indexed source without borrowing it between advances.
pub struct RingPolygonPreparation(EdgePolygonPreparation);

impl RingPolygonPreparation {
    /// 🆕️ Reserves the output vectors for a ring with `count` points.
    pub fn new(count: usize) -> Self { Self(EdgePolygonPreparation::new(count)) }

    /// 📊️ Number of prepared edges.
    pub fn edge_count(&self) -> usize { self.0.edge_count() }

    /// ⏭️ Spends at most `budget` edges or finalization units using a stable indexed source.
    pub fn advance(&mut self, budget: usize, mut point: impl FnMut(usize) -> Point) -> bool {
        let count = self.0.count;
        self.0.advance(budget, |edge| (point(edge), point((edge + 1) % count)))
    }

    /// 📤️ Takes a finished polygon without copying the output vectors.
    pub fn finish(self) -> Option<Polygon> { self.0.finish() }
}

pub(crate) struct EdgePolygonPreparation {
    count: usize,
    edge: usize,
    builder: EdgeBuilder,
    complete: bool,
}

impl EdgePolygonPreparation {
    pub(crate) fn new(count: usize) -> Self {
        Self { count, edge: 0, builder: EdgeBuilder::new(count), complete: false }
    }

    pub(crate) fn edge_count(&self) -> usize { self.edge }

    pub(crate) fn advance(&mut self, budget: usize, mut edge: impl FnMut(usize) -> (Point, Point)) -> bool {
        for _ in 0..budget {
            if self.complete { break; }
            if self.edge == self.count {
                self.builder.finish();
                self.complete = true;
            } else {
                let (from, to) = edge(self.edge);
                self.builder.push(from, to);
                self.edge += 1;
            }
        }
        self.complete
    }

    pub(crate) fn finish(self) -> Option<Polygon> { self.complete.then_some(self.builder.polygon) }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
