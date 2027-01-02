//! 🏗️ Prepares a part outline, holes and edge index without traversing a full ring in one turn.

use super::{compiled_ring::CompiledRing, Oriented};
use crate::problem::{Contour, Edge, PlanarProblem, Point};
use crate::shape::{ContourSource, EdgePolygonPreparation};
use std::sync::Arc;

#[derive(Clone)]
struct PartRegion {
    problem: Arc<PlanarProblem>,
    part: usize,
    ring: usize,
}

impl PartRegion {
    fn contour(&self) -> &Contour {
        let part = &self.problem.parts[self.part];
        if self.ring == 0 { &part.outline } else { &part.holes[self.ring - 1] }
    }
}

impl ContourSource for PartRegion {
    fn start(&self) -> Point { self.contour().start }
    fn edge(&self, index: usize) -> Option<Edge> { self.contour().edges.get(index).copied() }
}

enum Stage {
    Read,
    Measure(CompiledRing<PartRegion>),
    Collect { ring: CompiledRing<PartRegion>, points: Vec<Point>, length: f64 },
    Clear(CompiledRing<PartRegion>),
    Polygon { builder: EdgePolygonPreparation, ring: usize, edge: usize },
}

pub(super) struct PartGeometry {
    pub(super) rings: Arc<[Vec<Point>]>,
    pub(super) area: f64,
    pub(super) cut_length: f64,
    pub(super) slack: f64,
    pub(super) base: Arc<Oriented>,
}

pub(super) struct PartBasePreparation {
    part: usize,
    stage: Stage,
    rings: Vec<Vec<Point>>,
    area: f64,
    cut_length: f64,
    curved: bool,
    polygon_edges: usize,
}

impl PartBasePreparation {
    pub(super) fn new(part: usize) -> Self {
        Self { part, stage: Stage::Read, rings: Vec::new(), area: 0.0, cut_length: 0.0, curved: false, polygon_edges: 0 }
    }

    /// ⏱️ Advances one contour, collection, retirement or polygon-edge step.
    pub(super) fn advance(&mut self, problem: &Arc<PlanarProblem>) -> Result<Option<PartGeometry>, &'static str> {
        let rules = &problem.rules;
        match &mut self.stage {
            Stage::Read => {
                let index = self.rings.len();
                if index > problem.parts[self.part].holes.len() {
                    if self.area <= 0.0 { return Err("holes-exceed-outline"); }
                    self.stage = Stage::Polygon { builder: EdgePolygonPreparation::new(self.polygon_edges), ring: 0, edge: 0 };
                } else {
                    let source = PartRegion { problem: Arc::clone(problem), part: self.part, ring: index };
                    self.stage = Stage::Measure(CompiledRing::new(source, rules.tolerance, index == 0)?);
                }
            }
            Stage::Measure(ring) => {
                if ring.advance()? {
                    let capacity = ring.count();
                    let Stage::Measure(ring) = std::mem::replace(&mut self.stage, Stage::Read) else { unreachable!() };
                    self.stage = Stage::Collect { ring, points: Vec::with_capacity(capacity), length: 0.0 };
                }
            }
            Stage::Collect { ring, points, length } => {
                let index = points.len();
                if index < ring.count() {
                    let from = ring.point(index);
                    let to = ring.point((index + 1) % ring.count());
                    *length += ((to[0] - from[0]).powi(2) + (to[1] - from[1]).powi(2)).sqrt();
                    points.push(from);
                } else {
                    self.curved |= ring.curved();
                    self.area += ring.area();
                    self.cut_length += *length;
                    if rules.part_in_hole || self.rings.is_empty() { self.polygon_edges += points.len(); }
                    let Stage::Collect { ring, points, .. } = std::mem::replace(&mut self.stage, Stage::Read) else { unreachable!() };
                    self.rings.push(points);
                    self.stage = Stage::Clear(ring);
                }
            }
            Stage::Clear(ring) => {
                if !ring.retire_page() { self.stage = Stage::Read; }
            }
            Stage::Polygon { builder, ring, edge } => {
                let rings = &self.rings;
                if !builder.advance(1, |_| {
                    let points = &rings[*ring];
                    let from = points[*edge];
                    *edge += 1;
                    if *edge != points.len() { return (from, points[*edge]); }
                    *edge = 0;
                    *ring += 1;
                    (from, points[0])
                }) { return Ok(None); }
                let Stage::Polygon { builder, .. } = std::mem::replace(&mut self.stage, Stage::Read) else { unreachable!() };
                let polygon = builder.finish().expect("completed part polygon");
                let base = Arc::new(Oriented { angle: 0.0, mirrored: false, bounds: polygon.aabb(), poles: Vec::new(), polygon });
                return Ok(Some(PartGeometry {
                    rings: Arc::from(std::mem::take(&mut self.rings)), area: self.area, cut_length: self.cut_length,
                    slack: if self.curved { rules.tolerance } else { 0.0 }, base,
                }));
            }
        }
        Ok(None)
    }

    /// 🧹️ Retires one point page or owned ring before releasing the source.
    pub(super) fn retire_one(&mut self) -> bool {
        let ring = match &mut self.stage {
            Stage::Measure(ring) | Stage::Collect { ring, .. } | Stage::Clear(ring) => Some(ring),
            _ => None,
        };
        if let Some(ring) = ring {
            if ring.retire_page() { return true; }
        }
        if !matches!(self.stage, Stage::Read) {
            self.stage = Stage::Read;
            return true;
        }
        self.rings.pop().is_some()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
