//! 🫧️ Staged inscribed-disc sampling for large contours.

use super::{point_segment_squared, Circle, Polygon, LEAF};
use crate::problem::Point;

const RESOLUTION: usize = 40;
const PROBES: usize = RESOLUTION * RESOLUTION;

#[derive(Clone, Copy)]
enum Probe {
    Contain { leaf: usize, inside: bool },
    Distance { edge: usize, squared: f64 },
}

pub(crate) struct PolePreparation {
    min: Point,
    cell: Point,
    index: usize,
    probe: Probe,
    samples: Vec<Circle>,
    population: Option<usize>,
    chosen: Vec<Circle>,
    limit: usize,
    done: bool,
}

impl PolePreparation {
    pub(crate) fn new(polygon: &Polygon, limit: usize) -> Self {
        let bounds = polygon.aabb();
        Self {
            min: bounds.min, cell: [bounds.width() / RESOLUTION as f64, bounds.height() / RESOLUTION as f64],
            index: 0, probe: Probe::Contain { leaf: 0, inside: false }, samples: Vec::new(), population: None, chosen: Vec::new(),
            limit, done: limit == 0 || polygon.from.is_empty(),
        }
    }

    fn next_probe(&mut self) {
        self.index += 1;
        self.probe = Probe::Contain { leaf: 0, inside: false };
    }

    fn probe(&mut self, polygon: &Polygon) {
        let point = [
            self.min[0] + ((self.index % RESOLUTION) as f64 + 0.5) * self.cell[0],
            self.min[1] + ((self.index / RESOLUTION) as f64 + 0.5) * self.cell[1],
        ];
        match self.probe {
            Probe::Contain { leaf, inside } if leaf < polygon.leaves.len() => {
                self.probe = Probe::Contain { leaf: leaf + 1, inside: inside ^ polygon.crosses_ray_in_leaf(leaf, point) };
            }
            Probe::Contain { inside: true, .. } => self.probe = Probe::Distance { edge: 0, squared: f64::INFINITY },
            Probe::Contain { inside: false, .. } => self.next_probe(),
            Probe::Distance { edge, mut squared } => {
                let end = (edge + LEAF).min(polygon.from.len());
                for index in edge..end {
                    squared = squared.min(point_segment_squared(point, polygon.from[index], polygon.to[index]));
                }
                if end == polygon.from.len() {
                    self.samples.push(Circle { centre: point, radius: squared.sqrt() });
                    self.next_probe();
                } else {
                    self.probe = Probe::Distance { edge: end, squared };
                }
            }
        }
    }

    /// ⏱️ Spends work on one indexed edge leaf or one bounded sample selection per credit.
    pub(crate) fn advance(&mut self, polygon: &Polygon, budget: usize) -> bool {
        for _ in 0..budget {
            if self.done { break; }
            if self.index < PROBES {
                self.probe(polygon);
            } else if self.chosen.len() == self.limit || self.samples.is_empty() {
                self.done = true;
            } else {
                let total = *self.population.get_or_insert(self.samples.len());
                let mut best = self.samples[0];
                for &sample in &self.samples {
                    if sample.radius > best.radius { best = sample; }
                }
                self.chosen.push(best);
                self.samples.retain(|sample| {
                    (sample.centre[0] - best.centre[0]).powi(2) + (sample.centre[1] - best.centre[1]).powi(2) > best.radius * best.radius
                });
                self.done = self.samples.len() * 50 < total;
            }
        }
        self.done
    }

    pub(crate) fn finish(self) -> Option<Vec<Circle>> { self.done.then_some(self.chosen) }
}

/// 🫧️ Largest inscribed discs, greedily covering the material of the polygon.
pub fn poles(polygon: &Polygon, limit: usize) -> Vec<Circle> {
    let mut preparation = PolePreparation::new(polygon, limit);
    while !preparation.advance(polygon, usize::MAX) {}
    preparation.finish().expect("pole sampling completed")
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
