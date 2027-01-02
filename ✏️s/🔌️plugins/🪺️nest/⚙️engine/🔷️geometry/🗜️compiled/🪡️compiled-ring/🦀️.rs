//! 🪡️ Validates, samples and normalizes one contour without joining the point pages.

use super::{finite_edge, finite_point};
use crate::problem::{Contour, PlanarPart, Point};
use crate::shape::{Aabb, ContourSource, FlattenCursor, FlattenStatus};

pub(super) struct CompiledRing<S: ContourSource> {
    source: S,
    flatten: FlattenCursor<S>,
    validation: Option<usize>,
    measure: usize,
    pub(super) bounds: Aabb,
    counter_clockwise: bool,
    twice_area: f64,
    reversed: bool,
}

impl<S: ContourSource + Clone> CompiledRing<S> {
    pub(super) fn new(source: S, tolerance: f64, counter_clockwise: bool) -> Result<Self, &'static str> {
        if !finite_point(source.start()) { return Err("coordinates"); }
        let flatten = FlattenCursor::checked(source.clone(), tolerance);
        Ok(Self { source, flatten, validation: Some(0), measure: 0, bounds: Aabb::EMPTY, counter_clockwise, twice_area: 0.0, reversed: false })
    }

    pub(super) fn count(&self) -> usize { self.flatten.point_count() }

    pub(super) fn point(&self, index: usize) -> Point {
        self.flatten.point(if self.reversed { self.count() - 1 - index } else { index })
    }

    pub(super) fn area(&self) -> f64 { self.twice_area * 0.5 }

    pub(super) fn advance(&mut self) -> Result<bool, &'static str> {
        if let Some(index) = self.validation {
            self.validation = match self.source.edge(index) {
                Some(edge) if !finite_edge(edge) => return Err("coordinates"),
                Some(_) => Some(index + 1),
                None => None,
            };
            return Ok(false);
        }
        if self.flatten.status() == FlattenStatus::Pending {
            if self.flatten.advance(1) == FlattenStatus::Refused { return Err("curve-tolerance-budget"); }
            return Ok(false);
        }
        let count = self.count();
        if self.measure < count {
            let from = self.point(self.measure);
            let to = self.point((self.measure + 1) % count);
            self.bounds.add(from);
            self.twice_area += from[0] * to[1] - to[0] * from[1];
            self.measure += 1;
            return Ok(false);
        }
        if count < 3 || (!self.reversed && self.area().abs() < 1e-6) { return Err("degenerate-contour"); }
        if !self.reversed && (self.area() > 0.0) != self.counter_clockwise {
            self.reversed = true;
            self.measure = 0;
            self.twice_area = 0.0;
            return Ok(false);
        }
        Ok(true)
    }

    pub(super) fn curved(&self) -> bool { self.flatten.curved() }

    pub(super) fn retire_page(&mut self) -> bool { self.flatten.retire_page() }

    pub(super) fn rectangle(&self) -> bool {
        !self.flatten.curved() && self.count() == 4 && (0..4).all(|i| {
            let p = self.point(i);
            (p[0] == self.bounds.min[0] || p[0] == self.bounds.max[0])
                && (p[1] == self.bounds.min[1] || p[1] == self.bounds.max[1])
        })
    }
}


/// ♻️ Compares immutable source contours without scanning the full edge list in one turn.
#[derive(Default)]
pub(super) struct ContourComparison {
    next: Option<usize>,
}

impl ContourComparison {
    pub(super) fn at_start(&self) -> bool { self.next.is_none() }

    pub(super) fn advance(&mut self, old: &Contour, new: &Contour) -> Option<bool> {
        match self.next {
            None => {
                if old.start != new.start || old.edges.len() != new.edges.len() { return Some(false); }
                self.next = Some(0);
                None
            }
            Some(edge) if edge == old.edges.len() => {
                self.next = None;
                Some(true)
            }
            Some(edge) => {
                if old.edges[edge] != new.edges[edge] { return Some(false); }
                self.next = Some(edge + 1);
                None
            }
        }
    }

}

/// 📐️ Compares one part outline and its holes in authored order.
#[derive(Default)]
pub(super) struct PartComparison {
    ring: usize,
    contour: ContourComparison,
}

impl PartComparison {
    pub(super) fn advance(&mut self, old: &PlanarPart, new: &PlanarPart) -> Option<bool> {
        if old.holes.len() != new.holes.len() { return Some(false); }
        if self.ring > old.holes.len() { return Some(true); }

        let (old, new) = if self.ring == 0 { (&old.outline, &new.outline) }
            else { (&old.holes[self.ring - 1], &new.holes[self.ring - 1]) };
        if let Some(equal) = self.contour.advance(old, new) {
            if !equal { return Some(false); }
            self.ring += 1;
        }
        None
    }
}
