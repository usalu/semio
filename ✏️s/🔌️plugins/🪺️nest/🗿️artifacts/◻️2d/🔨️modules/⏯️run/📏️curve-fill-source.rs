//! 📏️ Original typed Curve capture as a source for incremental warm preparation.
use std::{mem::size_of, sync::Arc};
use semio_framework_tool_run::ToolRunIdentity;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value::retirement::arc_custody::ArcLease;
use crate::inferences::linear::{LinearSolvePreparation, LinearSolveSource, Nest2dLinearPlacement};
use crate::schema::snapshot::{Nest2dLinearSnapshot, Nest2dSnapshot};
use crate::nest::CapturedCurveSeed;

/// 🧳️ Holds the paid immutable authored snapshot and exact typed captured result.
#[derive(semio_framework_value::RetireOwned)]
pub struct CapturedCurveFillSource { snapshot: ArcLease<Nest2dSnapshot>, seed: CapturedCurveSeed }
impl CapturedCurveFillSource {
    /// 📏️ Quotes the snapshot alias and original seed move into this source.
    pub fn admission_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<Option<CapturedCurveSeed>>(), depth: 1, ..Default::default() } }
    /// ⏱️ Quotes the bounded identity check and snapshot alias acquisition.
    pub fn admission_work() -> u64 { 2 * size_of::<[u8; 32]>() as u64 + size_of::<ToolRunIdentity>() as u64 + 8 }
    /// 🎟️ Acquires one snapshot alias after the supplied parent and revision match the captured seed.
    /// The caller must bind the snapshot and revision to the same original command and revalidate live authority before publication.
    pub fn admit(snapshot: &Arc<Nest2dSnapshot>, parent: ToolRunIdentity, revision: [u8; 32], seed: &mut Option<CapturedCurveSeed>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let before = effect.performed_work();
        let result = (|| {
            if seed.is_none() { return Err(ValueError::invariant("captured Curve seed is absent")); }
            if effect.work_source_turn().is_none() { return Err(ValueError::invariant("Curve fill source needs original Source")); }
            let demand = Self::admission_demand(); let work = Self::admission_work();
            if effect.grant().maximum_items == 0 || effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
            if !effect.performed(work)? { return Err(ValueError::invariant("Curve fill source admission exceeded work")); }
            if parent.base_revision != revision || seed.as_ref().is_none_or(|value| value.identity != parent) { return Err(ValueError::invariant("captured Curve parent or revision changed")); }
            if snapshot.rules.linear.is_none() { return Err(ValueError::invariant("captured Curve source has no authored plan")); }
            let source = Self { snapshot: ArcLease::new(Arc::clone(snapshot)), seed: seed.take().expect("checked seed") };
            Ok(Some((source, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(before) }
    }
    /// 🪪️ Checks the original parent and revision again before any later authority handoff.
    pub fn matches_parent(&self, parent: ToolRunIdentity, revision: [u8; 32]) -> bool { self.seed.identity == parent && parent.base_revision == revision }
    /// 🔢️ The exact captured payload publication, including unnumbered replacements.
    pub fn publication(&self) -> u64 { self.seed.publication }
    /// 🏃️ Starts the existing credit-stepped warm preparation without copying seed rows.
    pub fn into_preparation(self) -> LinearSolvePreparation<Self> { LinearSolvePreparation::new(self) }
    /// 📤️ Returns both original owners for controlled retirement after preparation closes.
    pub fn into_parts(self) -> (ArcLease<Nest2dSnapshot>, CapturedCurveSeed) { (self.snapshot, self.seed) }
}
impl LinearSolveSource for CapturedCurveFillSource {
    fn plan(&self) -> &Nest2dLinearSnapshot { self.snapshot.get().expect("captured snapshot lease").rules.linear.as_ref().expect("admitted Curve plan") }
    fn accepted(&self) -> &[Nest2dLinearPlacement] { &self.seed.result.placements }
}

#[cfg(test)]
#[path = "🧪️tests/🧬️captured-curve-warm.rs"]
mod tests;
