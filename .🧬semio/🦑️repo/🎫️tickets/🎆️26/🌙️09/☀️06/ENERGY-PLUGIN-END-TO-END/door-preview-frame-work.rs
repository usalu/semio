//! 🧭️ Paid host-frame scan using the mixed-opening proof's shared placement.
use std::mem::size_of;
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_s_artifact_energy_model_native_mutations_lifecycle::plane::{OpeningFrame, OpeningFrameScan, OpeningSpatialRing};
use semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot;
use super::walk::SourceId;

struct HostRing<'a>(&'a [[f64; 3]]);
impl OpeningSpatialRing for HostRing<'_> {
    type Error = ValueError;
    fn len(&self) -> Result<usize, ValueError> { Ok(self.0.len()) }
    fn point(&self, index: usize) -> Result<[f64; 3], ValueError> { self.0.get(index).copied().ok_or_else(|| ValueError::invariant("energy preview host vertex missing")) }
}

/// 🔒️ One source-bound frame scans at most one edge or vertex per paid turn.
#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
pub struct FrameWork { host_rank: usize, source: Option<SourceId>, scan: OpeningFrameScan }
impl FrameWork {
    pub fn new(host_rank: usize) -> Self { Self { host_rank, source: None, scan: OpeningFrameScan::new() } }
    pub fn frame(&self) -> Option<OpeningFrame> { self.scan.frame() }
    pub fn step_paid(&mut self, snapshot: &EnergyModelSnapshot, cx: &mut semio_plugin::StepContext<'_>) -> Result<Option<bool>, semio_plugin::__job::OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
        let identity = SourceId { operation: cx.operation().0, generation: cx.generation().0, address: snapshot as *const _ as usize };
        if self.source.is_some_and(|id| id != identity) { return Err(ValueError::invariant("energy preview frame source changed").into()); }
        let model = snapshot.model.read();
        let work = model.surfaces.rank_observation_work_demand(self.host_rank)?.checked_mul(4).and_then(|n| n.checked_add(32)).ok_or_else(|| ValueError::invariant("energy preview frame work overflow"))?;
        let copy = size_of::<Self>() + size_of::<Option<bool>>();
        if cx.fuel_remaining() < work || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() }) { return Ok(None); }
        let surface = model.surfaces.get(self.host_rank).ok_or_else(|| ValueError::invariant("energy preview host missing"))?;
        let before = *self;
        self.source = Some(identity);
        let result = match self.scan.advance_with(&HostRing(surface.vertices_m.get()), semio_s_plugin_energy_engine_geometry::surface_triangle_area_m2) { Ok(result) => result, Err(error) => { *self = before; return Err(error.into()); } };
        if let Err(error) = cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }) { *self = before; return Err(error.into()); }
        cx.consume_fuel(work);
        Ok(result)
    }
}
