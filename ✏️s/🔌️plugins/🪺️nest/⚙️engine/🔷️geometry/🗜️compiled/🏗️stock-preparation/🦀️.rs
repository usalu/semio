//! 🧮️ Prepares one sheet's geometry in contour, sample and polygon steps.

use super::{compiled_ring::CompiledRing, Obstacle, Stock, CONTACT};
use crate::problem::{Contour, Edge, PlanarProblem, PlanarStock, Point};
use crate::shape::{Aabb, ContourSource, RingPolygonPreparation};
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

type StockRing = CompiledRing<StockRegion>;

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
                *slot = Some(StockRing::new(source, rules.tolerance, true)?);
            }
            (RegionPhase::Measure, Some(ring)) => {
                if !ring.advance()? { return Ok(None); }
                if self.region == 0 {
                    let clearance = (widest + if ring.curved() { rules.tolerance } else { 0.0 }).max(CONTACT);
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
                    let slack = if ring.curved() { rules.tolerance } else { 0.0 };
                    stock.obstacles.push(Obstacle { polygon, clearance: (border + slack).max(CONTACT), grade });
                }
            }
            (RegionPhase::Retire, Some(ring)) => {
                if !ring.retire_page() {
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
            if ring.retire_page() { return true; }
            self.ring = None;
            self.phase = RegionPhase::Measure;
            return true;
        }
        if self.stock.as_mut().is_some_and(|stock| stock.obstacles.pop().is_some()) { return true; }
        self.stock.take().is_some()
    }
}
