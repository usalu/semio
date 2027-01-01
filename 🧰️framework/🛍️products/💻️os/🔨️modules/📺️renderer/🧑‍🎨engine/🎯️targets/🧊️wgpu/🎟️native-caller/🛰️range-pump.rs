//! 🛰️ Advances one native range job under an already admitted frame caller.

use super::NativeFrameCaller;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_plugin_guest_contract::original_actor_context::OriginalActorEntryFailure;
use semio_renderer_wgpu_native_archive::range_read_job::{
    NativeRangeJobStep, NativeRangeReadJob, NativeRangeReadRequest, NativeRangeReadSources,
};
use semio_renderer_wgpu_native_archive::range_handback::NativeRangeHandback;
use semio_renderer_wgpu_native_archive::range_recipient::{NativeRangeCompletedBody, NativeRangeRecipient};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Admit, Read, ReturnReader, Ready, Closing, Closed }

/// 🚦️ Reports what the I/O scheduler should do after a single caller step.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeRangeFrameStep {
    Advanced,
    WaitingForCredit,
    Ready,
    Unavailable,
    Cancelled,
    Closed,
}

/// 🧾️ Describes which authority refused an original native caller step.
#[derive(Debug)]
pub enum NativeRangeFrameFault {
    Context(ValueError),
    Dispatch(OriginalActorEntryFailure),
}

/// 🧷️ Owns one stable captured scope and one reader while its exclusive caller stays with the I/O scheduler.
pub struct NativeRangeFramePump<S> {
    caller_binding: u64,
    request: NativeRangeReadRequest,
    sources: S,
    source_count: usize,
    job: NativeRangeReadJob,
    phase: Phase,
}

fn context_fault(message: &'static str) -> NativeRangeFrameFault {
    NativeRangeFrameFault::Context(ValueError::literal(ValueRefusalKind::InvariantViolated, message))
}

impl<S: NativeRangeReadSources> NativeRangeFramePump<S> {
    /// 🎫️ Binds one detached range to the actual already admitted native caller and its fixed source scope.
    pub fn new(caller: &NativeFrameCaller, request: NativeRangeReadRequest, sources: S) -> Result<Self, NativeRangeFrameFault> {
        if !caller.ready() { return Err(context_fault("native range caller is not admitted")); }
        let source_count = sources.source_count();
        Ok(Self {
            caller_binding: caller.original_clock_binding(), request, sources, source_count,
            job: NativeRangeReadJob::empty(), phase: Phase::Admit,
        })
    }

    /// 🛑️ Withdraws work and body access; subsequent scheduler steps return the original owners.
    pub fn begin_close(&mut self) {
        if self.phase != Phase::Closed { self.phase = Phase::Closing; }
    }

    /// 🔏️ Borrows proof from the same resident body while its scheduler and authorization remain live.
    pub fn completed_body(&self) -> Option<NativeRangeCompletedBody<'_>> {
        if self.phase != Phase::Ready { return None; }
        self.job.completed_body()
    }

    /// 🧺️ Lends the ready owners to a caller that holds the separate publication authorization.
    pub fn with_completed_resident<T>(
        &mut self, run: impl FnOnce(&mut NativeRangeRecipient, &NativeRangeHandback) -> T,
    ) -> Option<T> {
        if self.phase != Phase::Ready { return None; }
        self.job.with_completed_resident(run)
    }

    /// 👣️ Executes at most one business or cleanup callback on the native I/O lane.
    pub fn step(&mut self, caller: &mut NativeFrameCaller, live: impl Fn() -> bool) -> Result<NativeRangeFrameStep, NativeRangeFrameFault> {
        use NativeRangeFrameStep::*;
        if caller.original_clock_binding() != self.caller_binding {
            return Err(context_fault("native range frame caller changed"));
        }
        let current = self.phase;
        if current == Phase::Closed { return Ok(Closed); }
        if current != Phase::Closing && !live() {
            self.begin_close();
            return Ok(Cancelled);
        }

        let call = match current {
            Phase::Admit => caller.dispatch_step(|cx| self.job.admit_request(self.request, self.source_count, live, cx)),
            Phase::Read => caller.dispatch_step(|cx| {
                self.job.advance(live, |index, hash, extent| self.sources.open_exact_source(index, hash, extent), cx)
            }),
            Phase::ReturnReader => caller.dispatch_cleanup_step(|cx| self.job.close_step(false, cx)),
            Phase::Closing => caller.dispatch_cleanup_step(|cx| self.job.close_step(true, cx)),
            Phase::Ready => return Ok(Ready),
            Phase::Closed => return Ok(Closed),
        };
        let observed = match call {
            Ok(call) => call.result.map_err(NativeRangeFrameFault::Dispatch),
            Err(error) => Err(NativeRangeFrameFault::Context(error)),
        };
        let step = observed.inspect_err(|_| self.begin_close())?;
        if current != Phase::Closing && step == NativeRangeJobStep::Cancelled {
            self.begin_close();
            return Ok(Cancelled);
        }

        match (current, step) {
            (Phase::Admit, NativeRangeJobStep::Advanced) => { self.phase = Phase::Read; Ok(Advanced) }
            (Phase::Read, NativeRangeJobStep::Retire) => { self.phase = Phase::ReturnReader; Ok(Advanced) }
            (Phase::ReturnReader, NativeRangeJobStep::Empty) => { self.phase = Phase::Read; Ok(Advanced) }
            (Phase::Read, NativeRangeJobStep::Ready) => { self.phase = Phase::Ready; Ok(Ready) }
            (Phase::Read, NativeRangeJobStep::Unavailable) => { self.begin_close(); Ok(Unavailable) }
            (Phase::Closing, NativeRangeJobStep::Empty) => { self.phase = Phase::Closed; Ok(Closed) }
            (_, NativeRangeJobStep::Waiting) => Ok(WaitingForCredit),
            (Phase::Read | Phase::ReturnReader | Phase::Closing, NativeRangeJobStep::Advanced) => Ok(Advanced),
            _ => { self.begin_close(); Err(context_fault("native range job reported an invalid frame transition")) }
        }
    }
}

