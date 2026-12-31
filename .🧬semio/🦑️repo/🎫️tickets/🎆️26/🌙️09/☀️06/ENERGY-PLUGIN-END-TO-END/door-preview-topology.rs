//! 🧭️ Fixed-state, source-bound topology census for one admitted wall set.
use super::{Grant, SourceId};
use std::mem::size_of;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TopologyEdge { pub id: u32, pub from: [f64; 3], pub to: [f64; 3] }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopologyFailure { ChangedSource, Invalid, Overflow, Source }
pub trait TopologySource {
    fn identity(&self) -> SourceId;
    fn rows(&self) -> usize;
    fn row_work(&self, rank: usize) -> Result<u64, TopologyFailure>;
    fn row(&self, rank: usize) -> Result<Option<TopologyEdge>, TopologyFailure>;
}
fn side(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Option<bool> {
    let p = (b[0] - a[0]) * (c[1] - a[1]);
    let q = (b[1] - a[1]) * (c[0] - a[0]);
    let cross = p - q;
    let uncertainty = (p.abs() + q.abs()) * f64::EPSILON * 16.0;
    (cross.is_finite() && uncertainty.is_finite() && cross.abs() > uncertainty).then_some(cross > 0.0)
}
fn compatible(a: TopologyEdge, b: TopologyEdge) -> bool {
    if a.to == b.from { return side(a.from, a.to, b.to).is_some(); }
    if b.to == a.from { return side(b.from, b.to, a.to).is_some(); }
    match (side(a.from, a.to, b.from), side(a.from, a.to, b.to), side(b.from, b.to, a.from), side(b.from, b.to, a.to)) {
        (Some(p), Some(q), Some(r), Some(s)) => !((p != q) && (r != s)),
        _ => false,
    }
}

struct SnapshotTopologySource<'a> { snapshot: &'a semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot, id: SourceId }
impl TopologySource for SnapshotTopologySource<'_> {
    fn identity(&self) -> SourceId { self.id }
    fn rows(&self) -> usize { self.snapshot.model.read().surfaces.len() }
    fn row_work(&self, rank: usize) -> Result<u64, TopologyFailure> {
        self.snapshot.model.read().surfaces.rank_observation_work_demand(rank).map_err(|_| TopologyFailure::Source)?.checked_add(32).ok_or(TopologyFailure::Overflow)
    }
    fn row(&self, rank: usize) -> Result<Option<TopologyEdge>, TopologyFailure> {
        use semio_s_plugin_energy_engine_model::SurfaceClass;
        let model = self.snapshot.model.read();
        let row = model.surfaces.get(rank).ok_or(TopologyFailure::Source)?;
        if *row.class.get() != SurfaceClass::ExteriorWall { return Ok(None); }
        let vertices = row.vertices_m.get();
        if vertices.len() != 4 || vertices.iter().flatten().any(|value| !value.is_finite()) { return Err(TopologyFailure::Invalid); }
        let [a, b, c, d] = [vertices[0], vertices[1], vertices[2], vertices[3]];
        if a[2] != b[2] || c[2] != d[2] || c[2] <= b[2] || [b[0], b[1]] != [c[0], c[1]] || [a[0], a[1]] != [d[0], d[1]] { return Err(TopologyFailure::Invalid); }
        Ok(Some(TopologyEdge { id: row.id.0, from: a, to: b }))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TopologyTurn { pub work: u64, pub copied: usize, pub complete: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TopologyCursor {
    source: Option<SourceId>, phase: u8, rank: usize, scan: usize, count: usize, visited: usize,
    anchor_rank: usize, anchor: Option<TopologyEdge>, first: Option<TopologyEdge>, candidate: Option<TopologyEdge>, incoming: usize, outgoing: usize,
}
impl Default for TopologyCursor {
    fn default() -> Self { Self { source: None, phase: 0, rank: 0, scan: 0, count: 0, visited: 0, anchor_rank: 0, anchor: None, first: None, candidate: None, incoming: 0, outgoing: 0 } }
}
impl TopologyCursor {
    /// 🎟️ Quotes and admits at most one source row per turn; only completion is exposed.
    pub fn step(&mut self, source: &impl TopologySource, grant: Grant) -> Result<TopologyTurn, TopologyFailure> {
        let none = TopologyTurn { work: 0, copied: 0, complete: false };
        if self.source.is_some_and(|id| id != source.identity()) { return Err(TopologyFailure::ChangedSource); }
        if grant.cancelled || self.phase == 5 { return Ok(none); }
        let row = match self.phase { 0 | 1 if self.rank < source.rows() => Some(self.rank), 2 | 4 if self.scan < source.rows() => Some(self.scan), _ => None };
        let work = row.map_or(Ok(1), |rank| source.row_work(rank)?.checked_add(8).ok_or(TopologyFailure::Overflow))?;
        let copied = size_of::<Self>() + size_of::<bool>();
        if grant.items == 0 || grant.fuel < work || grant.copy_bytes < copied { return Ok(none); }
        let mut next = *self;
        next.source = Some(source.identity());
        let mut complete = false;
        match next.phase {
            0 if next.rank == source.rows() => { if next.count < 3 { return Err(TopologyFailure::Invalid); } next.rank = 0; next.phase = 1; }
            0 => {
                if let Some(edge) = source.row(next.rank)? {
                    if !edge.from.iter().chain(edge.to.iter()).all(|v| v.is_finite()) || edge.from[2] != edge.to[2] || edge.from == edge.to { return Err(TopologyFailure::Invalid); }
                    next.count = next.count.checked_add(1).ok_or(TopologyFailure::Overflow)?;
                    if next.first.is_none_or(|first| edge.id < first.id) { next.first = Some(edge); }
                }
                next.rank = next.rank.checked_add(1).ok_or(TopologyFailure::Overflow)?;
            }
            1 if next.rank == source.rows() => { next.anchor = next.first; next.visited = 1; next.phase = 3; }
            1 => {
                if let Some(edge) = source.row(next.rank)? { next.anchor = Some(edge); next.anchor_rank = next.rank; next.incoming = 0; next.outgoing = 0; next.scan = 0; next.phase = 2; }
                else { next.rank = next.rank.checked_add(1).ok_or(TopologyFailure::Overflow)?; }
            }
            2 if next.scan == source.rows() => {
                if next.incoming != 1 || next.outgoing != 1 { return Err(TopologyFailure::Invalid); }
                next.rank = next.rank.checked_add(1).ok_or(TopologyFailure::Overflow)?; next.phase = 1;
            }
            2 => {
                if let Some(edge) = source.row(next.scan)? {
                    let anchor = next.anchor.ok_or(TopologyFailure::Source)?;
                    if next.scan != next.anchor_rank && edge.id == anchor.id { return Err(TopologyFailure::Invalid); }
                    if next.scan != next.anchor_rank && !compatible(anchor, edge) { return Err(TopologyFailure::Invalid); }
                    if edge.to == anchor.from { next.incoming = next.incoming.checked_add(1).ok_or(TopologyFailure::Overflow)?; }
                    if edge.from == anchor.to { next.outgoing = next.outgoing.checked_add(1).ok_or(TopologyFailure::Overflow)?; }
                    if next.incoming > 1 || next.outgoing > 1 { return Err(TopologyFailure::Invalid); }
                }
                next.scan = next.scan.checked_add(1).ok_or(TopologyFailure::Overflow)?;
            }
            3 => {
                let anchor = next.anchor.ok_or(TopologyFailure::Source)?; let first = next.first.ok_or(TopologyFailure::Source)?;
                if anchor.to == first.from { if next.visited != next.count { return Err(TopologyFailure::Invalid); } next.phase = 5; complete = true; }
                else { next.scan = 0; next.candidate = None; next.phase = 4; }
            }
            4 if next.scan == source.rows() => {
                next.anchor = Some(next.candidate.ok_or(TopologyFailure::Invalid)?); next.visited = next.visited.checked_add(1).ok_or(TopologyFailure::Overflow)?;
                if next.visited > next.count { return Err(TopologyFailure::Invalid); } next.phase = 3;
            }
            4 => {
                if let Some(edge) = source.row(next.scan)? {
                    if edge.from == next.anchor.ok_or(TopologyFailure::Source)?.to { if next.candidate.is_some() { return Err(TopologyFailure::Invalid); } next.candidate = Some(edge); }
                }
                next.scan = next.scan.checked_add(1).ok_or(TopologyFailure::Overflow)?;
            }
            _ => return Err(TopologyFailure::Source),
        }
        *self = next;
        Ok(TopologyTurn { work, copied, complete })
    }
    /// 🧱️ Observes one actual retained snapshot row under the current operation and generation.
    pub fn step_snapshot(&mut self, snapshot: &semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot, cx: &mut semio_plugin::StepContext<'_>) -> Result<Option<bool>, semio_plugin::__job::OriginalTurnFailure> {
        let id = SourceId { operation: cx.operation().0, generation: cx.generation().0, address: snapshot as *const _ as usize };
        self.step_paid(&SnapshotTopologySource { snapshot, id }, cx)
    }
    /// 🎟️ Debits the original turn before reporting a completed topology.
    pub fn step_paid(&mut self, source: &impl TopologySource, cx: &mut semio_plugin::StepContext<'_>) -> Result<Option<bool>, semio_plugin::__job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
        let id = source.identity();
        if id.operation != cx.operation().0 || id.generation != cx.generation().0 { return Err(ValueError::invariant("energy preview topology source changed").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
        let copy = size_of::<Self>() + size_of::<bool>();
        if !cx.retained_work_can_enter(RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() }) { return Ok(None); }
        let grant = cx.retained_grant(); let before = *self;
        let turn = self.step(source, Grant { fuel: cx.fuel_remaining(), copy_bytes: grant.maximum_copy_bytes, items: grant.maximum_items, cancelled: false }).map_err(|_| ValueError::invariant("energy preview topology invalid"))?;
        if turn.work == 0 { return Ok(None); }
        if let Err(error) = cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: turn.copied, ..Default::default() }) { *self = before; return Err(error.into()); }
        cx.consume_fuel(turn.work);
        Ok(turn.complete.then_some(true))
    }
}
