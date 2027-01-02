//! 🧭️ Retained compilation of one part's usable orientations across stock kinds.

use super::{candidate_angles, grain_aligned, rotation_allowed, same_angle, stock_usable, transform, Oriented, Part, PlanarProblem, Rotation};
use std::sync::Arc;
use crate::shape::{Circle, EdgePolygonPreparation, PolePreparation};
use semio_s_plugin_nest_foundation::trig;

const SAMPLE_BATCH: usize = 128;
const EDGE_BATCH: usize = 64;
const COMPARISON_BATCH: usize = 64;

enum Candidate {
    Compare { angle: f64, next: usize },
    Map { angle: f64, sin: f64, cos: f64, polygon: EdgePolygonPreparation },
}

struct Row {
    candidates: Option<Vec<f64>>,
    index: usize,
    mirrored: bool,
    mirror_start: usize,
    orientations: Vec<Arc<Oriented>>,
    candidate: Option<Candidate>,
}

impl Row {
    fn continue_candidate(&mut self, part: &mut Part, prior: Option<&Part>) {
        match self.candidate.take().expect("orientation candidate") {
            Candidate::Compare { angle, next } => {
                let end = (next + COMPARISON_BATCH).min(self.orientations.len());
                if self.orientations[next..end].iter().any(|known| same_angle(known.angle, angle)) { return; }
                if end < self.orientations.len() {
                    self.candidate = Some(Candidate::Compare { angle, next: end });
                    return;
                }
                let key = (angle.to_bits(), self.mirrored);
                let known = part.orientations_by_key.get(&key)
                    .or_else(|| prior.and_then(|part| part.orientations_by_key.get(&key))).cloned();
                if let Some(known) = known {
                    part.orientations_by_key.entry(key).or_insert_with(|| known.clone());
                    self.orientations.push(known);
                } else {
                    let (sin, cos) = trig::sin_cos(angle);
                    self.candidate = Some(Candidate::Map { angle, sin, cos, polygon: EdgePolygonPreparation::new(part.base.polygon.from.len()) });
                }
            }
            Candidate::Map { angle, sin, cos, mut polygon } => {
                let base = &part.base;
                let mirrored = self.mirrored;
                let map = |point| transform(point, sin, cos, mirrored);
                if !polygon.advance(EDGE_BATCH, |index| (map(base.polygon.from[index]), map(base.polygon.to[index]))) {
                    self.candidate = Some(Candidate::Map { angle, sin, cos, polygon });
                    return;
                }
                let polygon = polygon.finish().expect("completed orientation geometry");
                let poles = base.poles.iter().map(|disc| Circle { centre: map(disc.centre), radius: disc.radius }).collect();
                let result = Arc::new(Oriented { angle, mirrored, bounds: polygon.aabb(), polygon, poles });
                part.orientations_by_key.insert((angle.to_bits(), mirrored), result.clone());
                self.orientations.push(result);
            }
        }
    }
}

/// 🪢️ Holds partial orientation work without publishing an incomplete part.
pub(super) struct PartPreparation {
    pub(super) part: Part,
    pub(super) prior_part: Option<usize>,
    poles: Option<PolePreparation>,
    row: Option<Row>,
}

impl PartPreparation {
    pub(super) fn new(part: Part, prior_part: Option<usize>, poles: Option<PolePreparation>) -> Self {
        Self { part, prior_part, poles, row: None }
    }

    /// ⏱️ Advances base sampling, one orientation candidate or a stock transition.
    pub(super) fn advance(&mut self, problem: &PlanarProblem, part: usize, prior: Option<&Part>) -> bool {
        if let Some(poles) = &mut self.poles {
            if poles.advance(&self.part.base.polygon, SAMPLE_BATCH) {
                let base = Arc::get_mut(&mut self.part.base).expect("sampling owns new geometry");
                base.poles = self.poles.take().unwrap().finish().expect("completed pole sampling");
            }
            return false;
        }
        let stock = self.part.orientations.len();
        if stock == problem.stock.len() { return true; }

        let grain = problem.stock[stock].grain;
        let source = &problem.parts[part];
        let Some(row) = &mut self.row else {
            if stock_usable(problem, part, stock) {
                let candidates = (!matches!(source.rotation, Rotation::List(_))).then(|| candidate_angles(source, grain));
                self.row = Some(Row { candidates, index: 0, mirrored: false, mirror_start: 0, orientations: Vec::new(), candidate: None });
            } else {
                self.part.orientations.push(Vec::new());
            }
            return false;
        };

        if row.candidate.is_some() {
            row.continue_candidate(&mut self.part, prior);
            return false;
        }
        let listed = match &source.rotation { Rotation::List(angles) => angles.as_slice(), _ => &[] };
        let candidates = row.candidates.as_deref().unwrap_or(listed);
        if let Some(&angle) = candidates.get(row.index) {
            row.index += 1;
            let mirrored = row.mirrored;
            if (row.candidates.is_none() || rotation_allowed(source, angle)) && grain_aligned(source, grain, angle, mirrored) {
                row.candidate = Some(Candidate::Compare { angle, next: row.mirror_start });
            }
        } else if source.mirrorable && !row.mirrored {
            row.mirrored = true;
            row.mirror_start = row.orientations.len();
            row.index = 0;
        } else {
            self.part.orientations.push(self.row.take().unwrap().orientations);
        }
        false
    }

    /// 🧹️ Retires one retained reference or completed row after cancellation.
    pub(super) fn retire_one(&mut self) -> bool {
        if self.poles.take().is_some() { return true; }
        if let Some(row) = &mut self.row {
            if row.orientations.pop().is_some() { return true; }
            self.row = None;
            return true;
        }
        if let Some(row) = self.part.orientations.last_mut() {
            if row.pop().is_none() { self.part.orientations.pop(); }
            return true;
        }
        self.part.orientations_by_key.pop_first().is_some()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
