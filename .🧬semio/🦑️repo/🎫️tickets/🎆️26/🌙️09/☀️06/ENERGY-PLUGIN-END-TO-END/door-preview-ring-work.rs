//! 🚪️ One paid authored or shared-derived opening vertex per turn.
use std::mem::size_of;
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_s_artifact_energy_model_native_mutations_lifecycle::plane::OpeningFrame;
use semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot;
use super::walk::{Family, SourceId};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RingTurn { Point([f64; 3]), End }

/// 🔒️ Binds a typed opening, host and mixed bay to one original request.
#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
pub struct OpeningRingWork { source: Option<SourceId>, family: u8, rank: usize, host: u32, bay: usize, count: usize, vertex: usize, finished: bool, frame: OpeningFrame }
impl OpeningRingWork {
    pub fn new(family: Family, rank: usize, host: u32, bay: usize, count: usize, frame: OpeningFrame) -> Result<Self, ValueError> {
        if count == 0 || bay >= count { return Err(ValueError::invariant("energy preview aperture bay invalid")); }
        Ok(Self { source: None, family: if family == Family::Window { 0 } else { 1 }, rank, host, bay, count, vertex: 0, finished: false, frame })
    }
    /// 🎟️ Emits one exact authored point or one shared derived bay point after its rank quote.
    pub fn step_paid(&mut self, snapshot: &EnergyModelSnapshot, cx: &mut semio_plugin::StepContext<'_>) -> Result<Option<RingTurn>, semio_plugin::__job::OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() || self.finished { return Ok(None); }
        let identity = SourceId { operation: cx.operation().0, generation: cx.generation().0, address: snapshot as *const _ as usize };
        if self.source.is_some_and(|id| id != identity) { return Err(ValueError::invariant("energy preview opening source changed").into()); }
        let model = snapshot.model.read();
        let rank_work = if self.family == 0 { model.fenestrations.rank_observation_work_demand(self.rank)? } else { model.doors.rank_observation_work_demand(self.rank)? };
        let work = rank_work.checked_add(8).ok_or_else(|| ValueError::invariant("energy preview opening work overflow"))?;
        let copy = size_of::<Self>() + size_of::<Option<RingTurn>>();
        if cx.fuel_remaining() < work || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() }) { return Ok(None); }
        let (host, area, height, sill, vertices) = if self.family == 0 {
            let row = model.fenestrations.get(self.rank).ok_or_else(|| ValueError::invariant("energy preview window missing"))?;
            (row.surface_id.0, row.area_m2, row.height_m, row.sill_height_m, row.vertices_m.get())
        } else {
            let row = model.doors.get(self.rank).ok_or_else(|| ValueError::invariant("energy preview door missing"))?;
            (row.surface_id.0, row.area_m2, row.height_m, row.sill_height_m, row.vertices_m.get())
        };
        if host != self.host || ![area,height,sill].iter().all(|v| v.is_finite()) || area <= 0.0 || height <= 0.0 || sill < 0.0 { return Err(ValueError::invariant("energy preview opening properties invalid").into()); }
        if !vertices.is_empty() && vertices.len() < 3 { return Err(ValueError::invariant("energy preview authored opening ring invalid").into()); }
        let length = if vertices.is_empty() { 4 } else { vertices.len() };
        let turn = if self.vertex == length { RingTurn::End } else if self.vertex < length {
            let point = if vertices.is_empty() { self.frame.derived(self.bay, self.count, area, height, sill, self.vertex) } else { vertices[self.vertex] };
            if point.iter().any(|v| !v.is_finite() || v.abs() > 1_000_000.0) { return Err(ValueError::invariant("energy preview opening point invalid").into()); }
            RingTurn::Point(point)
        } else { return Err(ValueError::invariant("energy preview opening cursor invalid").into()); };
        let mut next = *self;
        next.source = Some(identity);
        match turn { RingTurn::Point(_) => next.vertex = next.vertex.checked_add(1).ok_or_else(|| ValueError::invariant("energy preview vertex overflow"))?, RingTurn::End => next.finished = true }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
        *self = next;
        cx.consume_fuel(work);
        Ok(Some(turn))
    }
}
