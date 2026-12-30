//! 📚️ Ticket-only candidate for the original page-index destination frontier.
use semio_framework_value::{
    PagedList, PagedListReleaseFailure, PagedListReleaseOutcome,
    PagedListReservationFailure, PagedListReservationOutcome, RetainedAllocationEffect,
    RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind,
};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Init, Fill, Ready, Retire }

pub struct PageDestinations {
    positions: PagedList<Option<u32>, { usize::MAX }>,
    count: usize,
    pick_count: usize,
    start: usize,
    next: usize,
    phase: Phase,
}

fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

impl PageDestinations {
    pub fn new(source_pages: usize, target_start: usize, pick_count: usize) -> Self {
        Self { positions: PagedList::with_page_items(64), count: source_pages, pick_count, start: target_start, next: 0, phase: Phase::Init }
    }

    pub fn ready(&self) -> bool { self.phase == Phase::Ready }
    pub fn positions(&self) -> Option<&PagedList<Option<u32>, { usize::MAX }>> {
        self.ready().then_some(&self.positions)
    }
    pub fn descriptor(picks: &[usize], offset: usize) -> Option<(usize, usize)> {
        picks.get(offset).copied().map(|source| (offset, source))
    }

    pub fn demands(&self, picks: &[usize]) -> Result<RetirementDemand, ValueError> {
        if self.phase != Phase::Retire && picks.len() != self.pick_count { return Err(invalid("picked page source changed")); }
        if self.phase == Phase::Retire { return self.close_demands(); }
        if self.phase == Phase::Init && self.positions.len() < self.count {
            if self.positions.has_reserved_slot() { return Ok(self.positions.push_reserved_source_demand()?); }
            return Ok(RetirementDemand {
                copy_bytes: self.positions.next_reserve_copy_byte_demand()?,
                capacity_bytes: self.positions.next_allocation_bytes()?,
                depth: self.positions.next_reserve_depth_demand()?,
                ..Default::default()
            });
        }
        let depth = if self.phase == Phase::Fill && self.next < picks.len() {
            self.positions.next_get_depth_demand(picks[self.next])?
        } else { 1 };
        Ok(RetirementDemand { copy_bytes: size_of::<Option<u32>>() + 2 * size_of::<usize>(), depth, ..Default::default() })
    }

    pub fn work_demand(&self, picks: &[usize]) -> Result<u64, ValueError> {
        if self.phase != Phase::Retire && picks.len() != self.pick_count { return Err(invalid("picked page source changed")); }
        if self.phase == Phase::Retire {
            return if self.positions.is_empty() { Ok(self.positions.release_empty_page_source_work_demand()?) } else { Ok(self.positions.pop_source_work_demand()?) };
        }
        if self.phase == Phase::Init && self.positions.len() < self.count {
            return if self.positions.has_reserved_slot() { Ok(self.positions.push_reserved_source_work_demand()?) } else { Ok(self.positions.reserve_one_work_demand()?) };
        }
        if self.phase == Phase::Fill && self.next < picks.len() {
            return self.positions.get_source_work_demand(picks[self.next])?.checked_add(1).ok_or_else(|| invalid("destination work overflow"));
        }
        Ok(1)
    }

    pub fn advance(&mut self, picks: &[usize], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.phase != Phase::Retire && picks.len() != self.pick_count { return Err(invalid("picked page source changed")); }
        if self.phase == Phase::Retire { return self.close_one(effect); }
        if self.phase == Phase::Ready { return Ok(Default::default()); }
        if self.phase == Phase::Init && self.positions.len() < self.count {
            if !self.positions.has_reserved_slot() {
                return match self.positions.reserve_one_funded(effect).result {
                    Ok(PagedListReservationOutcome::Denied) => Ok(Default::default()),
                    Ok(PagedListReservationOutcome::Ready(progress)) => Ok(progress),
                    Err(PagedListReservationFailure::Work(error)) => Err(error),
                    Err(PagedListReservationFailure::Allocation { error, copied_bytes }) =>
                        Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason).with_retained_progress(RetainedCloneProgress {
                            copied_items: usize::from(copied_bytes != 0 || error.allocated_bytes != 0),
                            copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default()
                        })),
                };
            }
            return Ok(match self.positions.push_reserved_effect(&mut Some(None), effect).result? {
                RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress) => progress,
            });
        }
        let demand = self.demands(picks)?;
        let work = self.work_demand(picks)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(Default::default()); }
        if !effect.performed(work)? { return Ok(Default::default()); }
        match self.phase {
            Phase::Init => self.phase = Phase::Fill,
            Phase::Fill if self.next == picks.len() => self.phase = Phase::Ready,
            Phase::Fill => {
                let pick = picks[self.next];
                let borrow = self.positions.get_mut_source_step(pick, work - 1);
                let slot = borrow.result?.ok_or_else(|| invalid("destination lookup denied after admission"))?;
                if slot.is_none() {
                    let destination = self.start.checked_add(self.next).ok_or_else(|| invalid("destination overflow"))? as u32;
                    *slot = Some(destination);
                }
                self.next += 1;
            }
            _ => {}
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    pub fn begin_close(&mut self) { self.phase = Phase::Retire; }
    pub fn terminal_is_empty(&self) -> bool { self.positions.terminal_is_empty() }
    pub fn close_demands(&self) -> Result<RetirementDemand, ValueError> {
        if self.positions.is_empty() { Ok(self.positions.next_release_demand()?) } else { Ok(self.positions.pop_source_demand()?) }
    }
    pub fn close_one(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if !self.positions.is_empty() {
            return Ok(match self.positions.pop_source_step(&mut None, effect).result? {
                RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress) => progress,
            });
        }
        match self.positions.release_empty_page_source_step(effect).result {
            Ok(PagedListReleaseOutcome::Denied) => Ok(Default::default()),
            Ok(PagedListReleaseOutcome::Ready(progress)) => Ok(RetainedCloneProgress {
                copied_items: usize::from(progress.progressed), copied_bytes: progress.placed_bytes,
                released_bytes: progress.released_allocation_bytes, ..Default::default()
            }),
            Err(PagedListReleaseFailure::Work(error)) => Err(error),
            Err(PagedListReleaseFailure::Release(error)) => Err(error.into()),
        }
    }
}
