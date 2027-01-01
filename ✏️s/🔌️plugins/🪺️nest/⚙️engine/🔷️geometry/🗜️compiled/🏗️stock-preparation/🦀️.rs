//! 🧮️ Prepares one sheet's geometry in contour, sample and polygon steps.

use super::{finite_edge, finite_point, Obstacle, Stock, CONTACT};
use crate::problem::{Contour, Edge, PlanarProblem, PlanarStock, Point};
use crate::shape::{Aabb, ContourSource, FlattenCursor, FlattenStatus, RingPolygonPreparation};
use std::sync::Arc;

#[derive(Clone)]
struct StockRegion {
    problem: Arc<PlanarProblem>,
    sheet: usize,
    region: usize,
}

impl StockRegion {
    fn contour(&self) -> &Contour {
        let sheet = &self.problem.stock[self.sheet];
        let region = self.region;
        if region == 0 { return &sheet.outline; }
        let index = region - 1;
        if let Some(hole) = sheet.holes.get(index) { return hole; }
        let index = index - sheet.holes.len();
        if let Some(defect) = sheet.defects.get(index) { return defect; }
        &sheet.zones[index - sheet.defects.len()].contour
    }
}

impl ContourSource for StockRegion {
    fn start(&self) -> Point { self.contour().start }
    fn edge(&self, index: usize) -> Option<Edge> { self.contour().edges.get(index).copied() }
}

struct StockRing {
    source: StockRegion,
    flatten: FlattenCursor<StockRegion>,
    validation: Option<usize>,
    measure: usize,
    bounds: Aabb,
    twice_area: f64,
    reversed: bool,
}

impl StockRing {
    fn new(source: StockRegion, tolerance: f64) -> Result<Self, &'static str> {
        if !finite_point(source.start()) { return Err("coordinates"); }
        let flatten = FlattenCursor::checked(source.clone(), tolerance);
        Ok(Self { source, flatten, validation: Some(0), measure: 0, bounds: Aabb::EMPTY, twice_area: 0.0, reversed: false })
    }

    fn count(&self) -> usize { self.flatten.point_count() }

    fn point(&self, index: usize) -> Point {
        self.flatten.point(if self.reversed { self.count() - 1 - index } else { index })
    }

    fn area(&self) -> f64 { self.twice_area * 0.5 }

    fn advance(&mut self) -> Result<bool, &'static str> {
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
        if !self.reversed && self.area() <= 0.0 {
            self.reversed = true;
            self.measure = 0;
            self.twice_area = 0.0;
            return Ok(false);
        }
        Ok(true)
    }

    fn rectangle(&self) -> bool {
        !self.flatten.curved() && self.count() == 4 && (0..4).all(|i| {
            let p = self.point(i);
            (p[0] == self.bounds.min[0] || p[0] == self.bounds.max[0])
                && (p[1] == self.bounds.min[1] || p[1] == self.bounds.max[1])
        })
    }
}

enum RegionPhase {
    Measure,
    Polygon(RingPolygonPreparation),
    Retire,
}

pub(super) struct StockPreparation {
    problem: Arc<PlanarProblem>,
    sheet: usize,
    region: usize,
    ring: Option<StockRing>,
    phase: RegionPhase,
    stock: Option<Stock>,
}

impl StockPreparation {
    pub(super) fn new(problem: Arc<PlanarProblem>, sheet: usize) -> Self {
        Self { problem, sheet, region: 0, ring: None, phase: RegionPhase::Measure, stock: None }
    }

    fn outline(sheet: &PlanarStock, ring: &StockRing, guillotine: bool, clearance: f64) -> Result<Stock, &'static str> {
        let bounds = ring.bounds;
        let rectangle = ring.rectangle();
        let margins = sheet.margins;
        let inner = if rectangle {
            Aabb { min: [bounds.min[0] + margins.left, bounds.min[1] + margins.bottom], max: [bounds.max[0] - margins.right, bounds.max[1] - margins.top] }
        } else { bounds };
        if inner.width() <= 0.0 || inner.height() <= 0.0 { return Err("margins-leave-nothing"); }
        if guillotine && !rectangle { return Err("guillotine-needs-rectangle"); }
        Ok(Stock {
            inner, border: None, border_clearance: clearance,
            obstacles: Vec::with_capacity(sheet.holes.len() + sheet.defects.len() + sheet.zones.len()),
            area: ring.area(), bounds,
        })
    }

    pub(super) fn advance(&mut self) -> Result<Option<Stock>, &'static str> {
        let sheet = &self.problem.stock[self.sheet];
        let rules = &self.problem.rules;
        let margins = sheet.margins;
        let widest = margins.left.max(margins.right).max(margins.bottom).max(margins.top);
        let zone_start = 1 + sheet.holes.len() + sheet.defects.len();
        if self.region == zone_start + sheet.zones.len() {
            let mut stock = self.stock.take().expect("outline prepared before regions");
            stock.area = stock.area.max(0.0);
            return Ok(Some(stock));
        }
        match (&mut self.phase, &mut self.ring) {
            (RegionPhase::Measure, slot @ None) => {
                let source = StockRegion { problem: self.problem.clone(), sheet: self.sheet, region: self.region };
                *slot = Some(StockRing::new(source, rules.tolerance)?);
            }
            (RegionPhase::Measure, Some(ring)) => {
                if !ring.advance()? { return Ok(None); }
                if self.region == 0 {
                    let clearance = (widest + if ring.flatten.curved() { rules.tolerance } else { 0.0 }).max(CONTACT);
                    self.stock = Some(Self::outline(sheet, ring, rules.guillotine, clearance)?);
                    if ring.rectangle() {
                        self.phase = RegionPhase::Retire;
                        return Ok(None);
                    }
                }
                self.phase = RegionPhase::Polygon(RingPolygonPreparation::new(ring.count()));
            }
            (RegionPhase::Polygon(builder), Some(ring)) => {
                if !builder.advance(1, |i| ring.point(i)) { return Ok(None); }
                let RegionPhase::Polygon(builder) = std::mem::replace(&mut self.phase, RegionPhase::Retire) else { unreachable!() };
                let polygon = builder.finish().expect("completed stock polygon");
                let stock = self.stock.as_mut().expect("outline prepared before polygons");
                if self.region == 0 { stock.border = Some(polygon); }
                else {
                    let grade = self.region.checked_sub(zone_start).map(|zone| sheet.zones[zone].grade);
                    if grade.is_none() { stock.area -= ring.area(); }
                    let border = if self.region <= sheet.holes.len() { widest } else { 0.0 };
                    let slack = if ring.flatten.curved() { rules.tolerance } else { 0.0 };
                    stock.obstacles.push(Obstacle { polygon, clearance: (border + slack).max(CONTACT), grade });
                }
            }
            (RegionPhase::Retire, Some(ring)) => {
                if !ring.flatten.retire_page() {
                    self.ring = None;
                    self.region += 1;
                    self.phase = RegionPhase::Measure;
                }
            }
            _ => unreachable!("a prepared region retains its points"),
        }
        Ok(None)
    }

    pub(super) fn retire_one(&mut self) -> bool {
        if let Some(ring) = &mut self.ring {
            if ring.flatten.retire_page() { return true; }
            self.ring = None;
            self.phase = RegionPhase::Measure;
            return true;
        }
        if self.stock.as_mut().is_some_and(|stock| stock.obstacles.pop().is_some()) { return true; }
        self.stock.take().is_some()
    }
}
