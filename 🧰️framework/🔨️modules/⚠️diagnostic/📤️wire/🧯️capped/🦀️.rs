//! 🧯️ A fixed original fault window retains its source until funded closure.
use crate::{Fault, FaultWireCursor};
use semio_framework_value::{RetainedAllocationEffect, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::mem::{size_of, MaybeUninit};
use std::fmt::Write;

pub const CAPACITY: usize = 480;
struct Source { fault: Fault, bytes: [MaybeUninit<u8>; CAPACITY] }
struct Sink<'a> { bytes: &'a mut [MaybeUninit<u8>], len: usize }
impl std::fmt::Write for Sink<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let end = self.len.checked_add(text.len()).filter(|end| *end <= self.bytes.len()).ok_or(std::fmt::Error)?;
        for (slot, byte) in self.bytes[self.len..end].iter_mut().zip(text.bytes()) { slot.write(byte); }
        self.len = end;
        Ok(())
    }
}

/// 📦️ A stable source and bounded cursor preserve the exact fault or a capacity refusal.
pub struct CappedFaultPublication {
    source: Option<Box<Source>>,
    cursor: FaultWireCursor,
    closing: Option<ControlledRetirement<Fault>>,
    complete: bool,
    overflow: bool,
    overflow_len: usize,
}

fn fits(d: RetirementDemand, g: RetainedCloneGrant) -> bool {
    g.maximum_items > 0 && g.maximum_copy_bytes >= d.copy_bytes && g.maximum_capacity_bytes >= d.capacity_bytes && g.maximum_release_bytes >= d.release_bytes && g.maximum_depth >= d.depth
}
fn idle<T>(value: T) -> RetainedWorkOutcome<T> { RetainedWorkOutcome { result: Ok(value), work: 0 } }
fn performed(effect: &mut RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
    if effect.performed(1)? { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::WorkLimit, "capped fault close exceeds its work grant")) }
}

impl CappedFaultPublication {
    pub fn admission_demands() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Fault>() + size_of::<Option<Box<Source>>>(), capacity_bytes: size_of::<Source>(), depth: 1, ..Default::default() }
    }

    /// 🌱️ A denied admission leaves the original fault in its caller's slot.
    pub fn admit(fault: &mut Option<Fault>, grant: RetainedCloneGrant) -> RetainedWorkOutcome<Option<(Self, RetainedCloneProgress)>> {
        let demand = Self::admission_demands();
        if fault.is_none() || !fits(demand, grant) { return idle(None); }
        let source = Box::new(Source { fault: fault.take().unwrap(), bytes: [MaybeUninit::uninit(); CAPACITY] });
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() };
        RetainedWorkOutcome { result: Ok(Some((Self { source: Some(source), cursor: FaultWireCursor::new(), closing: None, complete: false, overflow: false, overflow_len: 0 }, progress))), work: 1 }
    }

    pub fn advance_demands(&self) -> Result<RetirementDemand, ValueError> {
        if self.complete { return Ok(Default::default()); }
        if self.overflow {
            return if self.cursor.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: CAPACITY + size_of::<usize>() + size_of::<bool>(), depth: 1, ..Default::default() }) } else { Ok(self.cursor.retirement_demands()) };
        }
        let source = self.source.as_ref().ok_or_else(|| ValueError::invariant("capped fault source is absent"))?;
        if self.cursor.is_complete() || self.cursor.written() == CAPACITY && self.cursor.next_byte_pending(&source.fault, &source.bytes)? {
            return Ok(RetirementDemand { copy_bytes: size_of::<bool>() * 2, depth: 1, ..Default::default() });
        }
        let mut demand = self.cursor.advance_demands(&source.fault, &source.bytes)?;
        demand.copy_bytes += size_of::<bool>();
        Ok(demand)
    }

    pub fn advance_work_demand(&self) -> u64 {
        if self.complete { 0 } else if self.overflow && self.cursor.terminal_is_empty() { CAPACITY as u64 } else { 1 }
    }

    /// ✍️ Advances one original byte or metadata unit without allocating another fault.
    pub fn advance(&mut self, grant: RetainedCloneGrant) -> RetainedWorkOutcome<RetainedCloneStep> {
        let demand = match self.advance_demands() { Ok(demand) => demand, Err(error) => return RetainedWorkOutcome { result: Err(error), work: 0 } };
        if self.complete { return idle(RetainedCloneStep::Complete(Default::default())); }
        if !fits(demand, grant) { return idle(RetainedCloneStep::Progress(Default::default())); }
        if self.overflow {
            if !self.cursor.terminal_is_empty() { return self.cursor.close_step(grant); }
            let source = self.source.as_mut().unwrap();
            let progress = source.fault.retained_progress;
            let mut sink = Sink { bytes: &mut source.bytes, len: 0 };
            let result = write!(sink, "{{\"origin\":\"framework\",\"code\":\"interactive-job.fault-capacity\",\"severity\":\"error\",\"message\":\"the typed operation fault exceeded its bounded result page\",\"scope\":{{}},\"retainedProgress\":{{\"copiedItems\":{},\"copiedBytes\":{},\"retainedCapacityBytes\":{},\"releasedBytes\":{}}},\"retryable\":false}}", progress.copied_items, progress.copied_bytes, progress.retained_capacity_bytes, progress.released_bytes);
            if result.is_err() { return RetainedWorkOutcome { result: Err(ValueError::invariant("capacity fault exceeds its fixed window")), work: 1 }; }
            self.overflow_len = sink.len;
            self.complete = true;
            return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: sink.len + size_of::<usize>() + size_of::<bool>(), ..Default::default() })), work: sink.len as u128 };
        }
        let source = self.source.as_mut().unwrap();
        let overflow = match self.cursor.next_byte_pending(&source.fault, &source.bytes) { Ok(next) => self.cursor.written() == CAPACITY && next, Err(error) => return RetainedWorkOutcome { result: Err(error), work: 0 } };
        if self.cursor.is_complete() || overflow {
            self.complete = !overflow;
            self.overflow = overflow;
            return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 };
        }
        let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - size_of::<bool>(), ..grant };
        let turn = self.cursor.advance_one(&source.fault, &mut source.bytes, child);
        match turn.result {
            Err(error) if error.kind == ValueRefusalKind::DepthLimit => {
                self.overflow = true;
                let mut progress = error.retained_progress();
                progress.copied_bytes += size_of::<bool>();
                RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(progress)), work: turn.work }
            }
            result => RetainedWorkOutcome { result, work: turn.work },
        }
    }

    pub fn bytes(&self) -> Result<Option<&[u8]>, ValueError> {
        if !self.complete { return Ok(None); }
        let source = self.source.as_ref().ok_or_else(|| ValueError::invariant("capped fault source is absent"))?;
        if self.overflow { return Ok(Some(unsafe { std::slice::from_raw_parts(source.bytes.as_ptr().cast::<u8>(), self.overflow_len) })); }
        self.cursor.buffered_bytes(&source.bytes).map(Some)
    }

    pub fn terminal_is_empty(&self) -> bool { self.source.is_none() && self.cursor.terminal_is_empty() && self.closing.is_none() }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.cursor.terminal_is_empty() { return Ok(self.cursor.retirement_demands()); }
        if self.source.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<Fault>() + size_of::<Option<Box<Source>>>() + size_of::<Option<ControlledRetirement<Fault>>>(), release_bytes: size_of::<Source>(), depth: 1, ..Default::default() }); }
        if let Some(owner) = self.closing.as_ref() {
            if owner.terminal_is_empty() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<Fault>>>(), depth: 1, ..Default::default() }); }
            return owner.next_demand(body);
        }
        Ok(Default::default())
    }

    /// ♻️ Releases cursor identity, fixed source allocation and the original fault in order.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        let grant = effect.grant();
        let demand = match self.close_demands(grant.maximum_copy_bytes) { Ok(demand) => demand, Err(error) => return RetainedWorkOutcome { result: Err(error), work: 0 } };
        if self.terminal_is_empty() { return idle(RetainedCloneStep::Complete(Default::default())); }
        if !fits(demand, grant) { return idle(RetainedCloneStep::Progress(Default::default())); }
        if !self.cursor.terminal_is_empty() {
            if let Err(error) = performed(effect) { return RetainedWorkOutcome { result: Err(error), work: effect.performed_work() }; }
            let turn = self.cursor.close_step(grant);
            return RetainedWorkOutcome { result: turn.result, work: effect.performed_work() };
        }
        if self.source.is_some() {
            if let Err(error) = performed(effect) { return RetainedWorkOutcome { result: Err(error), work: effect.performed_work() }; }
            let Source { fault, .. } = *self.source.take().unwrap();
            self.closing = Some(ControlledRetirement::retain(fault));
            return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })), work: effect.performed_work() };
        }
        let owner = self.closing.as_mut().unwrap();
        if owner.terminal_is_empty() {
            if let Err(error) = performed(effect) { return RetainedWorkOutcome { result: Err(error), work: effect.performed_work() }; }
            self.closing = None;
            return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: effect.performed_work() };
        }
        match owner.step(grant.maximum_copy_bytes, effect) {
            RetainedWorkPoll::Complete(turn) => RetainedWorkOutcome { result: turn.result.map_err(|failure| failure.into_value_error()), work: turn.work },
            RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
        }
    }
}

impl Drop for CappedFaultPublication {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "capped fault publication requires funded closure"); }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
