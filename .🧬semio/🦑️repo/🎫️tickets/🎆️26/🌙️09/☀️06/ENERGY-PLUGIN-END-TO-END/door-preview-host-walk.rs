//! 🚶️ One paid observation per host or hosted opening.
use std::mem::size_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family { Window, Door }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event { Host { rank: usize, id: u32, count: usize }, Opening { family: Family, rank: usize, bay: usize }, EndHost, Done }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure { ChangedSource, Overflow, Source }

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct SourceId { pub operation: u64, pub generation: u64, pub address: usize }

/// 🔒️ Metadata and quotation are constant-cost; observations occur only after admission.
pub trait Source {
    fn identity(&self) -> SourceId;
    fn hosts(&self) -> usize;
    fn openings(&self, family: Family) -> usize;
    fn host_work(&self, rank: usize) -> Result<u64, Failure>;
    fn opening_work(&self, family: Family, rank: usize) -> Result<u64, Failure>;
    fn host_id(&self, rank: usize) -> Result<u32, Failure>;
    fn opening_host(&self, family: Family, rank: usize) -> Result<u32, Failure>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grant { pub fuel: u64, pub copy_bytes: usize, pub items: usize, pub cancelled: bool }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turn { pub event: Option<Event>, pub work: u64, pub copied: usize }

/// 🎟️ The caller debits exactly the returned work and copy from its original turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct HostWalk { source: Option<SourceId>, host_rank: usize, host_id: u32, rank: usize, count: usize, bay: usize, phase: u8 }
impl Default for HostWalk {
    fn default() -> Self { Self { source: None, host_rank: 0, host_id: 0, rank: 0, count: 0, bay: 0, phase: 0 } }
}
impl HostWalk {
    /// 📏️ A denied grant or cancellation leaves both cursor and source untouched.
    pub fn step(&mut self, source: &impl Source, grant: Grant) -> Result<Turn, Failure> {
        let none = Turn { event: None, work: 0, copied: 0 };
        if self.source.is_some_and(|id| id != source.identity()) { return Err(Failure::ChangedSource); }
        if grant.cancelled { return Ok(none); }
        let work = match self.phase {
            0 if self.host_rank < source.hosts() => source.host_work(self.host_rank)?,
            1 | 3 if self.rank < source.openings(Family::Window) => source.opening_work(Family::Window, self.rank)?,
            2 | 4 if self.rank < source.openings(Family::Door) => source.opening_work(Family::Door, self.rank)?,
            _ => 1,
        }.checked_add(1).ok_or(Failure::Overflow)?;
        let copied = size_of::<Self>() + size_of::<Option<Event>>();
        if grant.items == 0 || grant.fuel < work || grant.copy_bytes < copied { return Ok(none); }
        let mut next = *self;
        if next.source.is_none() { next.source = Some(source.identity()); }
        let mut event = None;
        match next.phase {
            0 if next.host_rank == source.hosts() => { next.phase = 6; event = Some(Event::Done); }
            0 => { next.host_id = source.host_id(next.host_rank)?; next.rank = 0; next.count = 0; next.bay = 0; next.phase = 1; }
            1 | 2 => {
                let family = if next.phase == 1 { Family::Window } else { Family::Door };
                if next.rank == source.openings(family) {
                    next.rank = 0;
                    if next.phase == 1 { next.phase = 2; } else { next.phase = 3; event = Some(Event::Host { rank: next.host_rank, id: next.host_id, count: next.count }); }
                } else {
                    if source.opening_host(family, next.rank)? == next.host_id { next.count = next.count.checked_add(1).ok_or(Failure::Overflow)?; }
                    next.rank = next.rank.checked_add(1).ok_or(Failure::Overflow)?;
                }
            }
            3 | 4 => {
                let family = if next.phase == 3 { Family::Window } else { Family::Door };
                if next.rank == source.openings(family) {
                    next.rank = 0;
                    if next.phase == 3 { next.phase = 4; } else { next.phase = 5; event = Some(Event::EndHost); }
                } else {
                    if source.opening_host(family, next.rank)? == next.host_id { event = Some(Event::Opening { family, rank: next.rank, bay: next.bay }); next.bay = next.bay.checked_add(1).ok_or(Failure::Overflow)?; }
                    next.rank = next.rank.checked_add(1).ok_or(Failure::Overflow)?;
                }
            }
            5 => { next.host_rank = next.host_rank.checked_add(1).ok_or(Failure::Overflow)?; next.phase = 0; }
            6 => return Ok(none),
            _ => return Err(Failure::Source),
        }
        *self = next;
        Ok(Turn { event, work, copied })
    }
}

struct SnapshotSource<'a> { snapshot: &'a semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot, id: SourceId }
impl Source for SnapshotSource<'_> {
    fn identity(&self) -> SourceId { self.id }
    fn hosts(&self) -> usize { self.snapshot.model.read().surfaces.len() }
    fn openings(&self, family: Family) -> usize { let model = self.snapshot.model.read(); match family { Family::Window => model.fenestrations.len(), Family::Door => model.doors.len() } }
    fn host_work(&self, rank: usize) -> Result<u64, Failure> { self.snapshot.model.read().surfaces.rank_observation_work_demand(rank).map_err(|_| Failure::Source) }
    fn opening_work(&self, family: Family, rank: usize) -> Result<u64, Failure> { let model = self.snapshot.model.read(); match family { Family::Window => model.fenestrations.rank_observation_work_demand(rank), Family::Door => model.doors.rank_observation_work_demand(rank) }.map_err(|_| Failure::Source) }
    fn host_id(&self, rank: usize) -> Result<u32, Failure> { self.snapshot.model.read().surfaces.get(rank).map(|row| row.id.0).ok_or(Failure::Source) }
    fn opening_host(&self, family: Family, rank: usize) -> Result<u32, Failure> { let model = self.snapshot.model.read(); match family { Family::Window => model.fenestrations.get(rank).map(|row| row.surface_id.0), Family::Door => model.doors.get(rank).map(|row| row.surface_id.0) }.ok_or(Failure::Source) }
}

impl HostWalk {
    /// 🎟️ Quotes and debits one original retained turn before exposing its event.
    pub fn step_paid(&mut self, snapshot: &semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot, cx: &mut semio_plugin::StepContext<'_>) -> Result<Option<Event>, semio_plugin::__job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
        if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
        let copy = size_of::<Self>() + size_of::<Option<Event>>();
        if !cx.retained_work_can_enter(RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() }) { return Ok(None); }
        let grant = cx.retained_grant();
        let source = SnapshotSource { snapshot, id: SourceId { operation: cx.operation().0, generation: cx.generation().0, address: snapshot as *const _ as usize } };
        let before = *self;
        let turn = self.step(&source, Grant { fuel: cx.fuel_remaining(), copy_bytes: grant.maximum_copy_bytes, items: grant.maximum_items, cancelled: false }).map_err(|_| ValueError::invariant("energy preview host walker source or state invalid"))?;
        if turn.work == 0 { return Ok(None); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: turn.copied, ..Default::default() };
        if let Err(error) = cx.consume_retained(progress) { *self = before; return Err(error.into()); }
        cx.consume_fuel(turn.work);
        Ok(turn.event)
    }
}
