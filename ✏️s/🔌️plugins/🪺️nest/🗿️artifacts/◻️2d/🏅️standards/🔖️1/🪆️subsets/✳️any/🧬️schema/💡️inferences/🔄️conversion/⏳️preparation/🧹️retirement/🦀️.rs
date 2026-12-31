//! 🧹️ Logical retirement of an unfinished planar problem conversion.

use super::{Contour, PartOptions, PlanarPart, PlanarStock, ProblemPreparation, Rotation, RowGeometry, Zone};

fn retire_contour(contour: &mut Option<Contour>) -> bool {
    let Some(value) = contour else { return false; };
    if value.edges.pop().is_none() { *contour = None; }
    true
}

fn retire_contours(contours: &mut Vec<Contour>) -> bool {
    let Some(contour) = contours.last_mut() else { return false; };
    if contour.edges.pop().is_none() { contours.pop(); }
    true
}

fn retire_zones(zones: &mut Vec<Zone>) -> bool {
    let Some(zone) = zones.last_mut() else { return false; };
    if zone.contour.edges.pop().is_none() { zones.pop(); }
    true
}

fn retire_rotation(rotation: &mut Option<Rotation>) -> bool {
    if let Some(Rotation::List(angles)) = rotation {
        if angles.pop().is_some() { return true; }
    }
    rotation.take().is_some()
}

fn retire_geometry(geometry: &mut RowGeometry) -> bool {
    retire_contour(&mut geometry.contour) || retire_contour(&mut geometry.outline) || retire_contours(&mut geometry.holes) || retire_contours(&mut geometry.defects) || retire_zones(&mut geometry.zones)
}

fn retire_options(options: &mut PartOptions) -> bool {
    retire_rotation(&mut options.orientation) || options.angles.pop().is_some() || options.allowed.pop_first().is_some() || options.ordered.pop().is_some()
}

fn retire_part(part: &mut PlanarPart) -> bool {
    if part.outline.edges.pop().is_some() || retire_contours(&mut part.holes) { return true; }
    if let Rotation::List(angles) = &mut part.rotation {
        if angles.pop().is_some() { return true; }
    }
    if let Some(allowed) = &mut part.allowed_stock {
        if allowed.pop().is_some() { return true; }
        part.allowed_stock = None;
        return true;
    }
    part.material.take().is_some()
}

fn retire_stock(stock: &mut PlanarStock) -> bool {
    stock.outline.edges.pop().is_some() || retire_contours(&mut stock.holes) || retire_contours(&mut stock.defects) || retire_zones(&mut stock.zones) || stock.material.take().is_some()
}

/// 🧹️ A stopped conversion retaining its source and remaining allocation ownership.
pub struct ProblemPreparationRetirement<S> {
    preparation: ProblemPreparation<S>,
    done: bool,
}

impl<S> ProblemPreparation<S> {
    /// 🛑️ Stops conversion and retains its state for logical retirement.
    pub fn into_retirement(self) -> ProblemPreparationRetirement<S> {
        ProblemPreparationRetirement { preparation: self, done: false }
    }
}

impl<S> ProblemPreparationRetirement<S> {
    /// 🪢️ The immutable source owner remains retained throughout retirement.
    pub fn source(&self) -> &S { &self.preparation.source }

    /// ⏱️ Retires up to `budget` contour, option, row or index entries.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget && !self.done {
            let prep = &mut self.preparation;
            if retire_geometry(&mut prep.geometry) || retire_options(&mut prep.part_options) {
            } else if let Some(part) = prep.parts.last_mut() {
                if !retire_part(part) { prep.parts.pop(); }
            } else if let Some(stock) = prep.stock.last_mut() {
                if !retire_stock(stock) { prep.stock.pop(); }
            } else if prep.stock_indices.pop_first().is_some() || prep.groups.pop_first().is_some() {
            } else {
                self.done = true;
                break;
            }
            spent += 1;
        }
        (spent, self.done)
    }
}
