//! 📊️ Funded uniqueness admission for one immutable source stream.
use semio_framework_value::{PagedList, PagedListReservationFailure, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::sort::{HeapSortCursor, HeapSortWork};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaStream;
use std::mem::size_of;

const CONTROL: usize = 96;
type Index = PagedList<u32, { usize::MAX }>;
fn invalid() -> ValueError { ValueError::invariant("frame index admission lost its immutable source or frontier") }
fn demand(copy: usize, depth: usize) -> RetirementDemand { RetirementDemand { copy_bytes: CONTROL + copy, depth: depth + 1, ..Default::default() } }
fn receipt(d: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() } }
fn reservation_error(error: PagedListReservationFailure) -> ValueError {
    match error { PagedListReservationFailure::Work(error) => error, PagedListReservationFailure::Allocation { error, copied_bytes } => ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason).with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() }) }
}
fn parent_error(error: ValueError) -> ValueError {
    let mut progress = error.retained_progress();
    progress.copied_items = 1;
    progress.copied_bytes = progress.copied_bytes.saturating_add(CONTROL);
    error.with_retained_progress(progress)
}

/// 🧳️ Holds only paid fixed state and, on disorder, an independently retired paged index.
#[derive(semio_framework_value::RetireOwned)]
pub struct FrameIndexAdmission {
    source: usize,
    length: usize,
    position: usize,
    previous: Option<u32>,
    duplicate: Option<u32>,
    order: Index,
    sort: [u64; 8],
    phase: u8,
}
impl FrameIndexAdmission {
    pub fn admit_demand() -> RetirementDemand { demand(size_of::<Option<Self>>() * 2, 1) }
    pub const fn admit_work_demand() -> u64 { 1 }
    /// 📥️ Binds to the original immutable frame slice; its owner must remain live until retirement.
    pub fn admit(stream: &MediaStream, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if output.is_some() { return Err(invalid()); }
            let d = Self::admit_demand();
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid()); }
            *output = Some(Self { source: stream.frames.as_ptr() as usize, length: stream.frames.len(), position: 0, previous: None, duplicate: None, order: Index::new(), sort: HeapSortCursor::new(0).snapshot(), phase: 0 });
            Ok(Some(receipt(d)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("frame index admission receipt") }
    }
    pub fn complete(&self) -> bool { self.phase >= 4 }
    pub fn duplicate(&self) -> Option<u32> { self.duplicate }
    fn cursor(&self) -> Result<HeapSortCursor, ValueError> { HeapSortCursor::from_snapshot(self.sort).map_err(|_| invalid()) }
    fn check(&self, stream: &MediaStream) -> Result<(), ValueError> {
        if self.source != stream.frames.as_ptr() as usize || self.length != stream.frames.len() { return Err(invalid()); }
        Ok(())
    }
    /// 📏️ Quotes the next bounded comparison, page reservation, insertion or heap action.
    pub fn next_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if self.complete() { return Ok((RetirementDemand::default(), 0)); }
        if self.phase == 1 && self.position < self.length && !self.order.has_reserved_slot() {
            return Ok((RetirementDemand { copy_bytes: CONTROL + self.order.next_reserve_copy_byte_demand().map_err(|_| invalid())?, capacity_bytes: self.order.next_allocation_bytes().map_err(|_| invalid())?, depth: self.order.next_reserve_depth_demand().map_err(|_| invalid())? + 1, ..Default::default() }, 1 + self.order.reserve_one_work_demand().map_err(|_| invalid())?));
        }
        if self.phase == 1 && self.position < self.length {
            let child = self.order.push_reserved_source_demand().map_err(|_| invalid())?;
            return Ok((demand(child.copy_bytes, child.depth), 1 + self.order.push_reserved_source_work_demand().map_err(|_| invalid())?));
        }
        if self.phase == 2 {
            match self.cursor()?.next() {
                HeapSortWork::Compare { left, right } | HeapSortWork::Swap { left, right } => {
                    let depth = self.order.next_get_depth_demand(left).map_err(|_| invalid())? + self.order.next_get_depth_demand(right).map_err(|_| invalid())?;
                    let work = self.order.get_source_work_demand(left).map_err(|_| invalid())? + self.order.get_source_work_demand(right).map_err(|_| invalid())? + 2;
                    return Ok((demand(4 * size_of::<u32>() + size_of::<[u64; 8]>(), depth), work));
                }
                _ => {}
            }
        }
        if self.phase == 3 && self.position < self.length {
            let a = self.position - 1;
            let depth = self.order.next_get_depth_demand(a).map_err(|_| invalid())? + self.order.next_get_depth_demand(self.position).map_err(|_| invalid())?;
            let work = self.order.get_source_work_demand(a).map_err(|_| invalid())? + self.order.get_source_work_demand(self.position).map_err(|_| invalid())? + 1;
            return Ok((demand(2 * size_of::<u32>(), depth), work));
        }
        Ok((demand(2 * size_of::<u32>(), 1), 1))
    }
    /// ⏱️ Advances one paid turn; ordered streams avoid allocating an index.
    pub fn step(&mut self, stream: &MediaStream, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(bool, RetainedCloneProgress)> {
        let before = effect.performed_boundary();
        let mut charged = false;
        let result = (|| {
            self.check(stream)?;
            if self.complete() { return Ok((true, RetainedCloneProgress::default())); }
            let (d, work) = self.next_demand()?;
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < work { return Ok((false, RetainedCloneProgress::default())); }
            if !effect.performed(1)? { return Err(invalid()); }
            charged = true;
            if self.phase == 1 && self.position < self.length && !self.order.has_reserved_slot() {
                let mut child = effect.grant();
                child.maximum_copy_bytes -= CONTROL;
                child.maximum_depth -= 1;
                let turn = self.order.reserve_one_funded(&mut effect.nested(child));
                let progress = match turn.result.map_err(reservation_error)? {
                    PagedListReservationOutcome::Denied => RetainedCloneProgress::default(),
                    PagedListReservationOutcome::Ready(progress) => progress,
                };
                return Ok((false, RetainedCloneProgress { copied_items: 1, copied_bytes: progress.copied_bytes + CONTROL, retained_capacity_bytes: progress.retained_capacity_bytes, released_bytes: progress.released_bytes }));
            }
            if self.phase == 1 && self.position < self.length {
                let mut child = effect.grant();
                child.maximum_copy_bytes -= CONTROL;
                child.maximum_depth -= 1;
                let mut value = Some(stream.frames[self.position].index);
                let turn = self.order.push_reserved_effect(&mut value, &mut effect.nested(child));
                let progress = match turn.result? {
                    RetainedCloneStep::Complete(progress) => { self.position += 1; progress },
                    RetainedCloneStep::Progress(progress) => progress,
                };
                return Ok((false, RetainedCloneProgress { copied_items: 1, copied_bytes: progress.copied_bytes + CONTROL, retained_capacity_bytes: progress.retained_capacity_bytes, released_bytes: progress.released_bytes }));
            }
            if work > 1 && !effect.performed(work - 1)? { return Err(invalid()); }
            match self.phase {
                0 if self.position == self.length => self.phase = 4,
                0 => {
                    let value = stream.frames[self.position].index;
                    if let Some(previous) = self.previous {
                        if previous == value { self.duplicate = Some(value); self.phase = 5; }
                        else if previous > value { self.position = 0; self.phase = 1; }
                    }
                    if self.phase == 0 { self.previous = Some(value); self.position += 1; }
                }
                1 if self.position == self.length => { self.sort = HeapSortCursor::new(self.length).snapshot(); self.phase = 2; }
                2 => {
                    let mut cursor = self.cursor()?;
                    match cursor.next() {
                        HeapSortWork::Compare { left, right } => cursor.advance(Some(self.order.get(left).ok_or_else(invalid)?.cmp(self.order.get(right).ok_or_else(invalid)?))).map_err(|_| invalid())?,
                        HeapSortWork::Swap { left, right } => { cursor.advance(None).map_err(|_| invalid())?; self.order.swap(left, right); }
                        HeapSortWork::Advance => cursor.advance(None).map_err(|_| invalid())?,
                        HeapSortWork::Complete => { self.position = 1; self.phase = 3; }
                    }
                    self.sort = cursor.snapshot();
                }
                3 if self.position == self.length => self.phase = 4,
                3 => {
                    let left = self.order.get(self.position - 1).ok_or_else(invalid)?;
                    let right = self.order.get(self.position).ok_or_else(invalid)?;
                    if left == right { self.duplicate = Some(*right); self.phase = 5; } else { self.position += 1; }
                }
                _ => return Err(invalid()),
            }
            Ok((self.complete(), receipt(d)))
        })();
        let result = result.map_err(|error| if charged { parent_error(error) } else { error });
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("frame index turn receipt") }
    }
}
