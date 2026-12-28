//! 🧳️ Original source and output custody for a measured UTF-16 transcode.

use super::{Utf16Order, Utf16Write};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedUtf8Buffer, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneClose};
use std::mem::ManuallyDrop;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Reserve, Write, Take, Taken, Closing }

/// 🧳️ Keeps both original allocations until output transfer or funded cancellation.
pub struct Utf16OwnedWork {
    source: ManuallyDrop<Option<Vec<u8>>>,
    source_close: RetainedCloneClose,
    sink: RetainedUtf8Buffer,
    writer: Utf16Write,
    phase: Phase,
}

impl Utf16OwnedWork {
    /// 🆕️ Accepts an already measured output extent and returns source custody on refusal.
    pub fn new(source: Vec<u8>, order: Utf16Order, skip: usize, extent: usize) -> Result<Self, (ValueError, Vec<u8>)> {
        let writer = match Utf16Write::new(&source, order, skip) { Ok(writer) => writer, Err(error) => return Err((error, source)) };
        Ok(Self { source: ManuallyDrop::new(Some(source)), source_close: RetainedCloneClose::default(), sink: RetainedUtf8Buffer::new(extent), writer, phase: Phase::Reserve })
    }

    /// 📏️ Quotes the next reserve, byte transfer or output handoff.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        match self.phase {
            Phase::Reserve => Ok(self.sink.reserve_demand()),
            Phase::Write => self.writer.demand(&self.sink),
            Phase::Take => self.sink.take_demand(),
            _ => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "UTF-16 work has no active transfer")),
        }
    }

    /// ▶️ Performs one paid reservation or source-byte transfer.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        match self.phase {
            Phase::Reserve => {
                if !retained_clone_grant_admits(effect.grant(), self.demand()?) || !effect.performed(1)? { return Ok(Default::default()); }
                let result = self.sink.reserve(effect.grant());
                *effect.actual() = Some(match &result { Ok(progress) => progress.retained_capacity_bytes, Err(error) => error.retained_progress().retained_capacity_bytes });
                let progress = result?;
                self.phase = Phase::Write;
                Ok(progress)
            }
            Phase::Write => {
                let progress = self.writer.step(self.source.as_deref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "UTF-16 source missing"))?, &mut self.sink, effect)?;
                if self.writer.complete() { self.phase = Phase::Take; }
                Ok(progress)
            }
            _ => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "UTF-16 work is not writable")),
        }
    }

    /// 🏁️ Whether output is ready to transfer.
    pub fn ready(&self) -> bool { self.phase == Phase::Take }

    /// 📤️ Transfers the original output after a separately admitted handoff.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(String, RetainedCloneProgress)>, ValueError> {
        if self.phase != Phase::Take { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "UTF-16 output is not ready")); }
        if !retained_clone_grant_admits(effect.grant(), self.demand()?) || !effect.performed(1)? { return Ok(None); }
        let output = self.sink.take(effect.grant())?;
        if output.is_some() { self.phase = Phase::Taken; }
        Ok(output)
    }

    /// 🛑️ Starts cancellation or post-handoff retirement of both original owners.
    pub fn begin_close(&mut self) { self.phase = Phase::Closing; self.sink.begin_close(); }

    /// 📐️ Quotes the next selected original retirement.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.phase != Phase::Closing { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "UTF-16 close has not begun")); }
        if !self.sink.terminal_is_empty() { self.sink.close_demand(body) }
        else { self.source_close.next_owner_demands::<Vec<u8>>(self.source.is_some(), &None, body) }
    }

    /// ♻️ Advances one original output or source retirement under its effect.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.sink.terminal_is_empty() { return self.sink.close_step(effect); }
        if !self.source_close.is_empty() { return self.source_close.step_granted(body, effect); }
        let turn = self.source_close.begin_granted(&mut self.source, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into), work: turn.work })
    }

    /// 🧹️ Whether both original allocations have been retired or transferred.
    pub fn terminal_is_empty(&self) -> bool { self.phase == Phase::Closing && self.sink.terminal_is_empty() && self.source.is_none() && self.source_close.is_empty() }
}

impl Drop for Utf16OwnedWork {
    fn drop(&mut self) {
        let empty = self.source.is_none() && self.source_close.is_empty();
        assert!(std::thread::panicking() || empty, "UTF-16 source requires funded closure");
        if empty { unsafe { ManuallyDrop::drop(&mut self.source); } }
    }
}
