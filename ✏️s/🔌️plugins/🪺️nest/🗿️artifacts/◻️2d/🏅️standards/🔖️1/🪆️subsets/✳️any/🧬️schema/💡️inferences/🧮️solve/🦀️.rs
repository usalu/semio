//! 🧮️ The computation of `s.nest.nest2d.solve`: nests a document around its pinned copies in small resumable steps.
//! Unpinned placements are ignored, so the result depends only on the problem, the pins and the seed.

use crate::schema::snapshot::*;
use crate::standards::v1::subsets::any::schema::inferences::conversion;
use crate::standards::v1::subsets::any::schema::inferences::{Nest2dMetrics, Nest2dSolveResult, NEST_2D_SOLVE_INFERENCE};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_plugin_nest_engine::planar::{Advance, NestPhase, NestRefusal, PlanarNester};
use std::sync::Arc;

/// ⚖️ Engine quanta without an improvement after which a solve settles.
pub const SOLVE_STALL_QUANTA: u32 = 64;

/// 🧮️ One solve.
pub struct Nest2dSolve {
    document: Arc<Nest2dSnapshot>,
    nester: PlanarNester,
    stalled: u32,
}

impl Nest2dSolve {
    /// 🆕️ Prepares a solve; refuses a problem the engine refuses.
    pub fn new(document: Arc<Nest2dSnapshot>) -> Result<Self, NestRefusal> {
        let pinned: Vec<Nest2dPlacement> = document.placements.iter().filter(|row| row.pinned).cloned().collect();
        let nester = PlanarNester::new(conversion::problem(&document), &conversion::engine_placements(&document, &pinned), document.rules.seed)?;
        Ok(Self { document, nester, stalled: 0 })
    }

    /// ⏭️ Works until `should_yield` answers `true`; `true` once nothing is left to do.
    pub fn step(&mut self, should_yield: &mut dyn FnMut() -> bool) -> bool {
        while !self.is_done() {
            self.stalled = if self.nester.step(&mut || true) == Advance::Improved { 0 } else { self.stalled + 1 };
            if should_yield() {
                break;
            }
        }
        self.is_done()
    }

    /// 🏁️ Whether the result is final.
    pub fn is_done(&self) -> bool {
        self.stalled >= SOLVE_STALL_QUANTA || self.nester.metrics().phase == NestPhase::Done
    }

    /// 📶️ Copies placed and copies declared.
    pub fn progress(&self) -> (u32, u32) {
        let metrics = self.nester.metrics();
        (metrics.placed, self.document.parts.iter().map(|part| part.quantity).sum())
    }

    /// 🧾️ The best layout so far with its figures and every rule it breaks.
    pub fn result(&self) -> Nest2dSolveResult {
        let best = self.nester.best();
        let metrics = self.nester.metrics();
        let cuts = self.nester.cut_plan();
        let mut placements: Vec<Nest2dPlacement> = best.placements.iter().filter_map(|placement| conversion::document_placement(&self.document, placement)).collect();
        placements.sort_by_key(Nest2dPlacement::key);
        let mut unplaced: Vec<Nest2dInstanceKey> = best.unplaced.iter().filter_map(|instance| conversion::instance_key(&self.document, *instance)).collect();
        unplaced.sort();
        Nest2dSolveResult {
            metrics: Nest2dMetrics { utilisation: metrics.utilization, used_stock_count: metrics.used_stock, used_length: metrics.used_length, placed_count: metrics.placed, unplaced_count: metrics.unplaced, cut_length: cuts.length, pierce_count: cuts.pierces },
            violations: self.nester.verify(&best.placements).iter().map(|found| conversion::violation(&self.document, found)).collect(),
            placements,
            unplaced,
        }
    }
}

/// 🏁️ Solves to the end in small steps, asking `cancelled` between them; `None` once it answers `true`.
pub fn solve(document: Arc<Nest2dSnapshot>, cancelled: &mut dyn FnMut() -> bool) -> Result<Option<Nest2dSolveResult>, NestRefusal> {
    let mut run = Nest2dSolve::new(document)?;
    loop {
        if cancelled() {
            return Ok(None);
        }
        if run.step(&mut || true) {
            return Ok(Some(run.result()));
        }
    }
}

impl protocol::Inference<Nest2dSnapshot> for Nest2dSolveResult {
    fn infer(snapshot: &Nest2dSnapshot) -> Result<Self, ValueError> {
        <Self as protocol::Inference<Nest2dSnapshot>>::infer_checkpointed(snapshot, &mut || Ok(()))
    }

    fn infer_checkpointed(snapshot: &Nest2dSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), ValueError>) -> Result<Self, ValueError> {
        let mut stopped = None;
        let solved = solve(Arc::new(snapshot.clone()), &mut || checkpoint().map_err(|error| stopped = Some(error)).is_err()).map_err(|refused| ValueError::new(ValueRefusalKind::InvalidValue, refused.to_string()))?;
        match (solved, stopped) {
            (Some(result), _) => Ok(result),
            (None, Some(error)) => Err(error),
            (None, None) => Err(ValueError::new(ValueRefusalKind::InvariantViolated, "the solve stopped without a reason")),
        }
    }
}

impl protocol::InferenceSpec<Nest2dSnapshot> for Nest2dSolveResult {
    fn inference_schema_id() -> &'static str {
        NEST_2D_SOLVE_INFERENCE
    }

    fn schema_version() -> u32 {
        1
    }

    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[protocol::InferenceFieldSpec { id: "layout", reads: &["parts", "stock", "rules", "placements"] }]
    }
}

/// 📇️ The schema leaves of the inferences the document declares.
pub fn inference_descriptors() -> &'static [::semio_framework_schema_registry::ArtifactInferenceDescriptor] {
    const DESCRIPTORS: &[::semio_framework_schema_registry::ArtifactInferenceDescriptor] = &[::semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: NEST_2D_SOLVE_INFERENCE,
        inference: ::semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("../🦀️.rs"),
            typescript: include_str!("../🟦️.ts"),
            graphql: include_str!("../🔗️.graphql"),
            json_schema: include_str!("../🔣️.json"),
            proto: include_str!("../🛰️.proto"),
        },
    }];
    DESCRIPTORS
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
