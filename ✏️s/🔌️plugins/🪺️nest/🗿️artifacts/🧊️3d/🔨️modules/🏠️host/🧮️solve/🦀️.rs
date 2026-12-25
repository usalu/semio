//! 🧮️ The computation of `s.nest.nest3d.solve`: nests a document around its pinned copies in small resumable
//! steps. Unpinned placements are ignored, so the result depends only on the problem, the pins and the seed.

use crate::problem::{Nest3dProblem, Nest3dViolation};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_nest_3d_mut_any::schema::snapshot::{Nest3dSnapshot, Placement3d, PlacementKey};
use semio_s_plugin_nest_spatial::{Advance, SpatialNester};

/// 📊️ The figures of one layout; the height in millimetres, utilisation in `0..=1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest3dSolveMetrics {
    pub utilisation: f64,
    pub used_container_count: u32,
    pub height: f64,
    pub placed_count: u32,
    pub unplaced_count: u32,
}

/// 🏁️ The result of one solve.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Nest3dSolveResult {
    pub placements: Vec<Placement3d>,
    pub unplaced: Vec<PlacementKey>,
    pub metrics: Nest3dSolveMetrics,
    pub violations: Vec<Nest3dViolation>,
}

/// 🧮️ One solve.
pub struct Nest3dSolve {
    problem: Nest3dProblem,
    nester: SpatialNester,
    done: bool,
}

impl Nest3dSolve {
    /// 🆕️ Prepares a solve, or resumes `checkpoint`; refuses a problem the engine refuses.
    pub fn new(document: &Nest3dSnapshot, checkpoint: Option<&[u8]>) -> Result<Self, String> {
        let problem = Nest3dProblem::new(document).map_err(|error| format!("nest3d-document:{}", error.id()))?;
        let pinned: Vec<Placement3d> = document.placements.iter().filter(|row| row.pinned).cloned().collect();
        let nester = match checkpoint {
            Some(bytes) => SpatialNester::restore(problem.problem().clone(), bytes),
            None => SpatialNester::new(problem.problem().clone(), &problem.engine_placements(&pinned), document.rules.seed),
        }
        .map_err(|refusal| format!("nest3d-refused:{refusal}"))?;
        Ok(Self { problem, nester, done: false })
    }

    /// ⏭️ Works until `should_yield` answers `true`; `true` once nothing is left to do.
    pub fn step(&mut self, should_yield: &mut dyn FnMut() -> bool) -> bool {
        if !self.done {
            self.done = self.nester.step(should_yield) == Advance::Exhausted;
        }
        self.done
    }

    /// 📶️ Copies placed and copies declared.
    pub fn progress(&self) -> (usize, usize) {
        let best = self.nester.best();
        (best.placements.len(), best.placements.len() + best.unplaced.len())
    }

    /// 💾️ A checkpoint that continues this solve.
    pub fn encode(&self) -> Vec<u8> {
        self.nester.encode()
    }

    /// 🧾️ The best layout so far with its figures and every rule it breaks.
    pub fn result(&self) -> Nest3dSolveResult {
        let best = self.nester.best();
        let metrics = self.nester.metrics();
        let placements: Vec<Placement3d> = self.problem.rows(&best.placements).into_values().collect();
        Nest3dSolveResult {
            metrics: Nest3dSolveMetrics { utilisation: metrics.utilization, used_container_count: metrics.used_stock, height: metrics.used_length, placed_count: metrics.placed, unplaced_count: metrics.unplaced },
            violations: semio_s_plugin_nest_spatial::verify(self.problem.problem(), &best.placements).iter().map(|found| self.problem.violation(found)).collect(),
            unplaced: self.problem.keys(&best.unplaced),
            placements,
        }
    }
}

/// 🏁️ Solves to the end in small steps, asking `cancelled` between them; `None` once it answers `true`.
pub fn solve(document: &Nest3dSnapshot, cancelled: &mut dyn FnMut() -> bool) -> Result<Option<Nest3dSolveResult>, String> {
    let mut run = Nest3dSolve::new(document, None)?;
    loop {
        if cancelled() {
            return Ok(None);
        }
        if run.step(&mut || true) {
            return Ok(Some(run.result()));
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
