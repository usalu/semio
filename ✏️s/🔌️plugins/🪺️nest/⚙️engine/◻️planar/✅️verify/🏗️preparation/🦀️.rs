//! 🏗️ Retained construction of an independent planar auditor.

use super::{Auditor, Bounds, Contour, PlanarProblem, ProblemSource, Ring, Shape, Sheet};
use crate::compiled::Model;
use semio_s_plugin_nest_geometry::audit::{AuditFlattenCursor, AuditRegionPreparation};
use std::sync::Arc;
use std::collections::BTreeMap;

enum Stage { PartOutline, PartHoles, StockOutline, StockHoles, StockDefects, StockZones, Done }

/// 🌱️ An auditor being built from an owned, already validated problem.
pub struct AuditorPreparation {
    problem: ProblemSource,
    shapes: Vec<Shape>,
    sheets: Vec<Sheet>,
    part_rings: Vec<Ring>,
    sheet: Option<Sheet>,
    cursor: Option<AuditFlattenCursor>,
    region: Option<AuditRegionPreparation>,
    index: usize,
    stage: Stage,
}

/// 🧹️ A stopped auditor builder retained while accumulated geometry is retired.
pub struct AuditorPreparationRetirement {
    preparation: AuditorPreparation,
}

fn retire_rings(rings: &mut Vec<Ring>) -> bool {
    let Some(ring) = rings.last_mut() else { return false; };
    if ring.pop().is_none() { rings.pop(); }
    true
}

fn retire_sheet(sheet: &mut Sheet) -> bool {
    if sheet.outline.pop().is_some() { return true; }
    if let Some(region) = sheet.holes.last_mut() {
        if !region.retire_one() { sheet.holes.pop(); }
        return true;
    }
    if let Some(region) = sheet.defects.last_mut() {
        if !region.retire_one() { sheet.defects.pop(); }
        return true;
    }
    if let Some((_, region)) = sheet.zones.last_mut() {
        if !region.retire_one() { sheet.zones.pop(); }
        return true;
    }
    false
}

impl Auditor {
    pub(crate) fn geometry_retired(&self) -> bool { self.seats.is_empty() && self.shapes.is_empty() && self.sheets.is_empty() && !matches!(self.problem, ProblemSource::Shared(_)) }

    pub(crate) fn retire_geometry_one(&mut self) -> bool {
        if let Some(mut seat) = self.seats.last_entry() {
            if !seat.get_mut().region.retire_one() { seat.remove(); }
            return true;
        }
        if let Some(shape) = self.shapes.last_mut() {
            if !retire_rings(&mut shape.rings) { self.shapes.pop(); }
            return true;
        }
        if let Some(sheet) = self.sheets.last_mut() {
            if !retire_sheet(sheet) { self.sheets.pop(); }
            return true;
        }
        self.problem.release_shared()
    }
}

impl AuditorPreparationRetirement {
    /// ⏱️ Retires up to `budget` accumulated geometry entries and releases a shared model source.
    pub fn advance_geometry(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget {
            let prep = &mut self.preparation;
            if let Some(cursor) = &mut prep.cursor {
                if !cursor.retire_one() { prep.cursor = None; }
            } else if let Some(region) = &mut prep.region {
                if !region.retire_one() { prep.region = None; }
            } else if retire_rings(&mut prep.part_rings) {
            } else if let Some(sheet) = &mut prep.sheet {
                if !retire_sheet(sheet) { prep.sheet = None; }
            } else if let Some(shape) = prep.shapes.last_mut() {
                if !retire_rings(&mut shape.rings) { prep.shapes.pop(); }
            } else if let Some(sheet) = prep.sheets.last_mut() {
                if !retire_sheet(sheet) { prep.sheets.pop(); }
            } else if !prep.problem.release_shared() { break; }
            spent += 1;
        }
        let prep = &self.preparation;
        (spent, prep.cursor.is_none() && prep.region.is_none() && prep.part_rings.is_empty() && prep.sheet.is_none() && prep.shapes.is_empty() && prep.sheets.is_empty() && !matches!(prep.problem, ProblemSource::Shared(_)))
    }
}

fn flatten_step(cursor: &mut Option<AuditFlattenCursor>, contour: &Contour, tolerance: f64) -> Option<(Ring, Bounds)> {
    if let Some(active) = cursor {
        if active.advance(contour, 1).1 { return Some(cursor.take().unwrap().into_ring_with_bounds().ok().unwrap()); }
    } else { *cursor = Some(AuditFlattenCursor::new(contour.start, tolerance)); }
    None
}

impl AuditorPreparation {
    /// 🛑️ Stops construction and retains the partial builder for geometry retirement.
    pub fn into_retirement(self) -> AuditorPreparationRetirement { AuditorPreparationRetirement { preparation: self } }

    /// 🆕️ Retains the validated problem without cloning its geometry.
    pub fn new(problem: PlanarProblem) -> Self {
        Self::from_source(ProblemSource::Owned(problem))
    }

    pub(crate) fn from_model(model: Arc<Model>) -> Self {
        Self::from_source(ProblemSource::Shared(model))
    }

    fn from_source(problem: ProblemSource) -> Self {
        Self { problem, shapes: Vec::new(), sheets: Vec::new(), part_rings: Vec::new(), sheet: None, cursor: None, region: None, index: 0, stage: Stage::PartOutline }
    }

    /// ⏱️ Advances at most `budget` contour samples or construction transitions.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        let tolerance = self.problem.rules.tolerance.max(1e-4);
        while spent < budget && !matches!(self.stage, Stage::Done) {
            match self.stage {
                Stage::PartOutline => {
                    if let Some(part) = self.problem.parts.get(self.shapes.len()) {
                        if let Some((ring, _)) = flatten_step(&mut self.cursor, &part.outline, tolerance) { self.part_rings.push(ring); self.index = 0; self.stage = Stage::PartHoles; }
                    } else { self.stage = Stage::StockOutline; }
                }
                Stage::PartHoles => {
                    let part = &self.problem.parts[self.shapes.len()];
                    if self.problem.rules.part_in_hole && self.index < part.holes.len() {
                        if let Some((ring, _)) = flatten_step(&mut self.cursor, &part.holes[self.index], tolerance) { self.part_rings.push(ring); self.index += 1; }
                    } else {
                        self.shapes.push(Shape { rings: std::mem::take(&mut self.part_rings) });
                        self.stage = Stage::PartOutline;
                    }
                }
                Stage::StockOutline => {
                    if let Some(stock) = self.problem.stock.get(self.sheets.len()) {
                        if let Some((outline, bounds)) = flatten_step(&mut self.cursor, &stock.outline, tolerance) {
                            let boxed = outline.len() == 4 && outline.iter().all(|p| (p[0] == bounds.low[0] || p[0] == bounds.high[0]) && (p[1] == bounds.low[1] || p[1] == bounds.high[1]));
                            self.sheet = Some(Sheet { rectangle: boxed.then_some(bounds), holes: Vec::new(), defects: Vec::new(), zones: Vec::new(), outline });
                            self.index = 0;
                            self.stage = Stage::StockHoles;
                        }
                    } else { self.stage = Stage::Done; }
                }
                Stage::StockHoles | Stage::StockDefects | Stage::StockZones => {
                    let stock = &self.problem.stock[self.sheets.len()];
                    let contour = match self.stage {
                        Stage::StockHoles => stock.holes.get(self.index),
                        Stage::StockDefects => stock.defects.get(self.index),
                        Stage::StockZones => stock.zones.get(self.index).map(|zone| &zone.contour),
                        _ => unreachable!(),
                    };
                    if let Some(contour) = contour {
                        if let Some(builder) = &mut self.region {
                            if !builder.advance(1).1 { spent += 1; continue; }
                            let region = self.region.take().unwrap().into_region().ok().unwrap();
                            let sheet = self.sheet.as_mut().unwrap();
                            match self.stage {
                                Stage::StockHoles => sheet.holes.push(region),
                                Stage::StockDefects => sheet.defects.push(region),
                                Stage::StockZones => sheet.zones.push((stock.zones[self.index].grade, region)),
                                _ => unreachable!(),
                            }
                            self.index += 1;
                        } else if let Some((ring, bounds)) = flatten_step(&mut self.cursor, contour, tolerance) {
                            self.region = Some(AuditRegionPreparation::new(vec![ring], bounds));
                        }
                    } else {
                        self.index = 0;
                        self.stage = match self.stage {
                            Stage::StockHoles => Stage::StockDefects,
                            Stage::StockDefects => Stage::StockZones,
                            Stage::StockZones => { self.sheets.push(self.sheet.take().unwrap()); Stage::StockOutline },
                            _ => unreachable!(),
                        };
                    }
                }
                Stage::Done => unreachable!(),
            }
            spent += 1;
        }
        (spent, matches!(self.stage, Stage::Done))
    }

    /// 📤️ Transfers a completed auditor or returns the unfinished preparation.
    pub fn into_auditor(self) -> Result<Auditor, Self> {
        if !matches!(self.stage, Stage::Done) { return Err(self); }
        Ok(Auditor { problem: self.problem, shapes: self.shapes, sheets: self.sheets, seats: BTreeMap::new() })
    }
}
