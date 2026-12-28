//! 🌧️ Funded canonical EPW capture into bounded UTF-8 pages.

use super::{EpwCaptureBuffer, EpwSnapshot, EpwWriterPosition};
use semio_framework_value::{
    paged::{PagedUtf8, PagedUtf8AppendCursor}, retirement::controlled::ControlledRetirement,
    ErasedSnapshotRetirement, OriginalRetirementCloseLoan, OriginalRetirementFailure,
    OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress,
    RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError,
};
use std::{marker::PhantomPinned, mem::size_of, pin::Pin};

pub const EPW_CAPTURE_MAX_BYTES: usize = 8 * 1024 * 1024;
type Text = PagedUtf8<EPW_CAPTURE_MAX_BYTES>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Filling, Appending, AppendClosing, Ready, Closing }

fn demand(bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }
}
fn progress(bytes: usize) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }
}
fn turn(result: Result<RetainedCloneStep, OriginalRetirementFailure>, work: u128) -> OriginalRetirementPoll {
    RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work })
}
fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

/// 🌦️ Borrows one immutable snapshot and writer until the staged capture is transferred or retired.
pub struct EpwPagedCapture<'a> {
    snapshot: &'a EpwSnapshot,
    position: &'a mut EpwWriterPosition,
    stage: EpwCaptureBuffer,
    append: PagedUtf8AppendCursor,
    output: ControlledRetirement<Text>,
    phase: Phase,
    _pinned: PhantomPinned,
}

impl<'a> EpwPagedCapture<'a> {
    /// 📏️ Quotes the inline owner and its stable staging buffer.
    pub fn admission_demand() -> RetirementDemand { demand(size_of::<Self>()) }

    /// 🌱️ Admits a new capture before it is pinned at its operational address.
    pub fn admit(snapshot: &'a EpwSnapshot, position: &'a mut EpwWriterPosition, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        if !position.is_start(snapshot).map_err(|_| invalid("EPW capture source changed"))? { return Err(invalid("EPW capture must begin at the first token")); }
        let quote = Self::admission_demand();
        if !effect.funds(quote, 1)? || !effect.performed(1)? { return Ok(None); }
        Ok(Some((Self {
            snapshot, position, stage: EpwCaptureBuffer::default(), append: PagedUtf8AppendCursor::default(),
            output: ControlledRetirement::retain(Text::default()), phase: Phase::Filling, _pinned: PhantomPinned,
        }, progress(quote.copy_bytes))))
    }

    /// 📏️ Quotes the next fill, append or append-close action and its work.
    pub fn next_demand(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        match self.phase {
            Phase::Ready => Ok((Default::default(), 0)),
            Phase::Closing => self.close_demand(body),
            Phase::AppendClosing => {
                if self.append.terminal_is_empty() { return Ok((demand(size_of::<PagedUtf8AppendCursor>() + size_of::<usize>() + size_of::<Phase>()), 1)); }
                Ok((self.append.next_demand(body)?, self.append.next_computational_work(body)?))
            }
            Phase::Appending if self.append.complete => Ok((demand(size_of::<bool>() + size_of::<Phase>()), 1)),
            Phase::Appending => {
                let output = self.output.original().ok_or_else(|| invalid("EPW capture output is retiring"))?;
                Ok((self.append.next_advance_demand(self.stage.text(), output, body)?, self.append.next_advance_work_demand(self.stage.text(), output)?))
            }
            Phase::Filling => {
                let done = self.position.is_done(self.snapshot).map_err(|_| invalid("EPW capture source changed"))?;
                if done || self.stage.is_full() { return Ok((demand(size_of::<Phase>()), 1)); }
                let text = self.position.token(self.snapshot).map_err(|_| invalid("EPW capture source changed"))?.ok_or_else(|| invalid("EPW capture token disappeared"))?;
                let mut bytes = self.stage.remaining().min(body.max(4)).min(text.len());
                while !text.is_char_boundary(bytes) { bytes -= 1; }
                Ok((demand(4 * size_of::<usize>() + bytes), 1))
            }
        }
    }

    /// ▶️ Advances one admitted action while the owner and its staged bytes stay pinned.
    pub fn advance(self: Pin<&mut Self>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let this = unsafe { self.get_unchecked_mut() };
        let before = effect.performed_work();
        if this.phase == Phase::Closing { return turn(Err(invalid("EPW capture is closing").into()), 0); }
        if this.phase == Phase::Ready { return turn(Ok(RetainedCloneStep::Complete(Default::default())), 0); }
        if this.phase == Phase::Appending && !this.append.complete {
            let Some(output) = this.output.original_mut() else { return turn(Err(invalid("EPW capture output is retiring").into()), 0); };
            let outcome = this.append.advance_funded(this.stage.text(), output, body, effect);
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: outcome.result.map_err(Into::into), work: outcome.work });
        }
        if this.phase == Phase::AppendClosing && !this.append.terminal_is_empty() { return this.append.close_step(body, effect); }
        let quote = match this.next_demand(body) { Ok((quote, _)) => quote, Err(error) => return turn(Err(error.into()), 0) };
        match effect.funds(quote, 1).and_then(|funded| if funded { effect.performed(1) } else { Ok(false) }) {
            Ok(true) => {},
            Ok(false) => return turn(Ok(RetainedCloneStep::Progress(Default::default())), effect.performed_work() - before),
            Err(error) => return turn(Err(error.into()), effect.performed_work() - before),
        }
        match this.phase {
            Phase::Filling => {
                let done = match this.position.is_done(this.snapshot) { Ok(done) => done, Err(_) => return turn(Err(invalid("EPW capture source changed").into()), effect.performed_work() - before) };
                if done || this.stage.is_full() {
                    this.phase = if this.stage.text().is_empty() { Phase::Ready } else { Phase::Appending };
                } else if this.stage.fill_bounded(this.position, this.snapshot, body.max(4)).is_err() {
                    return turn(Err(invalid("EPW capture staging failed").into()), effect.performed_work() - before);
                }
            }
            Phase::Appending => { this.append.begin_close(); this.phase = Phase::AppendClosing; }
            Phase::AppendClosing => { this.append = PagedUtf8AppendCursor::default(); this.stage.clear(); this.phase = Phase::Filling; }
            Phase::Ready | Phase::Closing => unreachable!(),
        }
        let step = if this.phase == Phase::Ready { RetainedCloneStep::Complete(progress(quote.copy_bytes)) } else { RetainedCloneStep::Progress(progress(quote.copy_bytes)) };
        turn(Ok(step), effect.performed_work() - before)
    }

    /// 📄️ Lends the completed pages without flattening them.
    pub fn output(&self) -> Option<&Text> { if self.phase == Phase::Ready { self.output.original() } else { None } }

    /// 📤️ Transfers completed pages under an admitted owner movement.
    pub fn take_demand() -> RetirementDemand { demand(size_of::<Option<Text>>()) }

    /// 📤️ Transfers completed pages under an admitted owner movement.
    pub fn take(self: Pin<&mut Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Text, RetainedCloneProgress)>, ValueError> {
        let this = unsafe { self.get_unchecked_mut() };
        if this.phase != Phase::Ready || this.output.original().is_none() { return Ok(None); }
        let quote = Self::take_demand();
        if !effect.funds(quote, 1)? || !effect.performed(1)? { return Ok(None); }
        Ok(this.output.take_original().map(|text| (text, progress(quote.copy_bytes))))
    }

    /// 🛑️ Starts cancellation or finishes the transferred capture under a funded transition.
    pub fn begin_close_demand() -> RetirementDemand { demand(size_of::<Phase>()) }

    /// 🛑️ Starts cancellation or finishes the transferred capture under a funded transition.
    pub fn begin_close(self: Pin<&mut Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let this = unsafe { self.get_unchecked_mut() };
        if this.phase == Phase::Closing { return Ok(Some(Default::default())); }
        let quote = Self::begin_close_demand();
        if !effect.funds(quote, 1)? || !effect.performed(1)? { return Ok(None); }
        this.phase = Phase::Closing;
        Ok(Some(progress(quote.copy_bytes)))
    }

    fn child(&self) -> Option<&dyn ErasedSnapshotRetirement> {
        if !self.append.close_started() { None }
        else if !self.append.terminal_is_empty() { Some(&self.append) }
        else if self.phase == Phase::Closing && !self.output.terminal_is_empty() { Some(&self.output) }
        else { None }
    }
    fn child_mut(&mut self) -> Option<&mut dyn ErasedSnapshotRetirement> {
        if !self.append.close_started() { None }
        else if !self.append.terminal_is_empty() { Some(&mut self.append) }
        else if self.phase == Phase::Closing && !self.output.terminal_is_empty() { Some(&mut self.output) }
        else { None }
    }
    /// 📏️ Quotes the next cancellation or retirement action.
    pub fn close_demand(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.phase != Phase::Closing { return Err(invalid("EPW capture close has not started")); }
        if !self.append.close_started() { return Ok((demand(size_of::<bool>()), 1)); }
        match self.child() { Some(child) => Ok((child.next_demand(body)?, child.next_computational_work(body)?)), None => Ok((Default::default(), 0)) }
    }
    pub fn requires_original_birth(&self) -> bool { self.child().is_some_and(|child| child.requires_original_birth()) }
    pub fn requires_original_control(&self) -> bool { self.child().is_some_and(|child| child.requires_original_control()) }
    pub fn close_original_birth_step(self: Pin<&mut Self>, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        let this = unsafe { self.get_unchecked_mut() };
        match this.child_mut() { Some(child) => child.close_original_birth_step(original, grant), None => turn(Err(invalid("EPW capture has no original birth").into()), 0) }
    }
    pub fn close_original_step(self: Pin<&mut Self>, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let this = unsafe { self.get_unchecked_mut() };
        if this.phase != Phase::Closing && this.phase != Phase::AppendClosing { return turn(Err(invalid("EPW capture close has not started").into()), 0); }
        match this.child_mut() { Some(child) => child.close_original_step(original, body, effect), None => turn(Err(invalid("EPW capture has no original child").into()), 0) }
    }
    /// ♻️ Closes the current append before retiring any partially captured pages.
    pub fn close_step(self: Pin<&mut Self>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let this = unsafe { self.get_unchecked_mut() };
        if this.phase != Phase::Closing { return turn(Err(invalid("EPW capture close has not started").into()), 0); }
        if !this.append.close_started() {
            let before = effect.performed_work();
            let quote = demand(size_of::<bool>());
            return match effect.funds(quote, 1).and_then(|funded| if funded { effect.performed(1) } else { Ok(false) }) {
                Ok(true) => { this.append.begin_close(); turn(Ok(RetainedCloneStep::Progress(progress(quote.copy_bytes))), effect.performed_work() - before) }
                Ok(false) => turn(Ok(RetainedCloneStep::Progress(Default::default())), effect.performed_work() - before),
                Err(error) => turn(Err(error.into()), effect.performed_work() - before),
            };
        }
        match this.child_mut() { Some(child) => child.close_step(body, effect), None => turn(Ok(RetainedCloneStep::Complete(Default::default())), 0) }
    }
    pub fn terminal_is_empty(&self) -> bool { self.phase == Phase::Closing && self.append.terminal_is_empty() && self.output.terminal_is_empty() }
}
