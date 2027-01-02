//! 🏃️ `ShardExecutor` — MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (P1c, one-pool-worker-runtime).
//! Owns exactly ONE [`super::ShardLoop`] and its logical actor-affinity state, scheduled as jobs onto
//! the shared, process-wide `semio_framework_async::WorkerPool` — `design-runtime.md` §2's "K shards
//! run in parallel" made real WITHOUT a dedicated OS thread per shard.
//!
//! terra-shard-grants/P1-process-shards landed this as one `ShardLoop` per DEDICATED OS thread,
//! parked on a genuinely blocking [`ThreadTransport::recv_deadline`] poll. That thread is gone: a
//! `ShardExecutor` now holds its `ShardLoop` behind a plain [`Mutex`] and is driven by
//! [`ShardExecutor::send_frame`] — every inbound frame (`ShardFrame::Grant`/`Unregister`) schedules a
//! retained single-flight handoff. Each admitted `WorkerPool` closure validates its epoch, polls one
//! nonblocking [`super::ShardLoop::drive_one`] opportunity, transfers at most one outcome, and yields
//! before resubmitting. Shard AFFINITY — an actor's
//! `wasmtime::Store` staying pinned to one shard so its guest instance state stays coherent — is now
//! a MUTUAL-EXCLUSION property (the `state` mutex, plus the single-flight scheduling protocol below)
//! rather than a thread-identity property: at most one job ever executes a given shard's turns at
//! once, but which physical `WorkerPool` worker thread that job lands on varies call to call.
//!
//! Native-only: [`ThreadTransport`] is `std::sync::mpsc`-backed (host-supplied, per the actor crate's
//! own purity rule — transports live outside that crate's pure core); this file owns BOTH ends of one
//! duplex pair internally now (see [`ShardExecutor::new`]'s doc) instead of splitting them across a
//! shard-owning thread and an external forwarder thread — the design that made a 250ms-polling
//! forwarder thread necessary in the first place (`💻️os/🖥️host/🎠️activation/🦀️.rs`'s deleted
//! `semio-os-host-kernel-shard-forward-*` threads) no longer exists.

pub use semio_plugin_host_shard::RetainedTurnInput;
use semio_plugin_host_shard::{AdmissionLimit, FixedNativeRangeCloseStep, SharedThreadTransport, DeferredAuthority, FixedOwnerRing, SHARD_DEFERRED_BYTES, SHARD_DEFERRED_ITEMS, SHARD_FRAME_MAX_BYTES, ShardDrive, ShardLoop, ShardOutcome, ShardTransports};
use semio_plugin_host_guest_runtime::{GuestInstance, GuestRuntime, GuestRuntimes};
use semio_framework_actor::{ActorId, Lane as ActorLane, ShardTransport, ThreadTransport};
use semio_framework_async::{Job as PoolJob, Lane as PoolLane, WorkerPool, WorkerSubmitErrorKind};
use std::collections::VecDeque;
use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError, Weak};
use std::task::{Context, Poll, Wake, Waker};
use std::time::{Duration, Instant};

//#region ⚖️LanePriority
/// ⚖️ `ActorLane` (0=Interactive .. 3=Maintenance) collapsed to a `WorkerPool::submit` priority rank
/// — lower is more urgent, matching `ActorLane`'s own declaration order. Sentinel [`NO_LANE`] means
/// "nothing pending" (distinct from a real, always-`<4`, rank).
fn lane_rank(lane: ActorLane) -> u8 {
    match lane {
        ActorLane::Interactive => 0,
        ActorLane::UserVisible => 1,
        ActorLane::Background => 2,
        ActorLane::Maintenance => 3,
    }
}

const NO_LANE: u8 = 4;

/// ⚖️ Best-effort inverse of [`lane_rank`] for picking WHICH `WorkerPool::Lane` a shard's next pump
/// job submits under — best-effort, not correctness-critical: see [`ShardExecutor::schedule`]'s doc
/// for why a rare race here can only mis-prioritize a submission, never drop one.
fn pool_lane_for_rank(rank: u8) -> PoolLane {
    match rank {
        0 => PoolLane::Interactive,
        1 => PoolLane::UserVisible,
        2 => PoolLane::Background,
        _ => PoolLane::Maintenance,
    }
}
//#endregion ⚖️LanePriority

//#region 📬️OutcomeSink
/// 📬️ Thread-safe collector for [`ShardOutcome`]s, shared by every [`ShardExecutor`] one
/// `NativeKernelRuntime`/`ParallelRuntime`-equivalent caller spawns. Replaces the old per-runtime
/// `mpsc::Receiver<(ShardId, Vec<u8>)>` fed by a dedicated 250ms-polling forwarder thread — a
/// [`ShardExecutor`]'s own [`ShardExecutor::run`] pool job [`OutcomeSink::push`]es directly into this
/// from whichever `WorkerPool` worker thread happened to execute that shard's turn: "completion
/// notification through the pool," no separate thread ever reads a channel to relay it.
pub struct OutcomeSink {
    state: Mutex<OutcomeSinkState>,
    ready: Condvar,
}

#[derive(Default)]
struct OutcomeSinkState {
    queue: VecDeque<ShardOutcome>,
    range_ready: bool,
}

/// 🚦 Independent notifications for an actor outcome and parked native range checkouts.
pub enum OutcomeWake {
    RangeReady,
    Outcome(ShardOutcome),
    TimedOut,
}

impl OutcomeSink {
    pub fn new() -> Arc<OutcomeSink> {
        Arc::new(OutcomeSink { state: Mutex::new(OutcomeSinkState::default()), ready: Condvar::new() })
    }

    pub fn push(&self, outcome: ShardOutcome) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.queue.push_back(outcome);
        drop(state);
        self.ready.notify_all();
    }

    fn wake_native_range(&self) {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).range_ready = true;
        self.ready.notify_all();
    }

    /// 🔔 Waits for either one ordinary outcome or a coalesced hint to scan the exact range slots.
    pub fn wait_for_turn_or_range(&self, timeout: Duration) -> OutcomeWake {
        let start = Instant::now();
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if std::mem::take(&mut state.range_ready) { return OutcomeWake::RangeReady; }
            if let Some(outcome) = state.queue.pop_front() { return OutcomeWake::Outcome(outcome); }
            let remaining = timeout.saturating_sub(start.elapsed());
            if remaining.is_zero() { return OutcomeWake::TimedOut; }
            (state, _) = self.ready.wait_timeout(state, remaining).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// 🌀️ Drains every outcome currently buffered across every shard sharing this sink — never
    /// blocks. Same contract as `NativeKernelRuntime::try_recv_outcomes`'s old channel-drain loop.
    pub fn try_recv_all(&self) -> Vec<ShardOutcome> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.queue.drain(..).collect()
    }

    /// ⏳️ Blocks the CALLING thread until either `expected` outcomes have been collected or
    /// `timeout` elapses — same contract as the old `mpsc::Receiver::recv_timeout`-based
    /// `NativeKernelRuntime::wait_for_outcomes`/`ParallelRuntime::wait_for_outcomes`. Sound to block
    /// here: this is called from a CLI/host thread root waiting on `WorkerPool` jobs to complete, not
    /// from inside a pool job itself (a pool job blocking on its own pool would deadlock a
    /// single-worker pool — nothing in this crate does that).
    pub fn wait_for(&self, expected: usize, timeout: Duration) -> Vec<ShardOutcome> {
        let deadline = Instant::now() + timeout;
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        while state.queue.len() < expected {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let (guard, timeout_result) = self.ready.wait_timeout(state, deadline - now).unwrap_or_else(PoisonError::into_inner);
            state = guard;
            if timeout_result.timed_out() && state.queue.len() < expected {
                break;
            }
        }
        state.queue.drain(..).collect()
    }
}
//#endregion 📬️OutcomeSink

struct NativeRangeFrame { bytes: Vec<u8>, actor: u64, sequence: u64, input: Option<RetainedTurnInput>, #[cfg(any(test, feature = "testkit"))] acknowledged: Option<bool> }

#[derive(Default)]
struct NativeRangeFrameSlot {
    frame: Option<NativeRangeFrame>,
    claimed: bool,
    #[cfg(any(test, feature = "testkit"))]
    fixed_receipt: Option<Result<bool, ()>>,
}

impl NativeRangeFrameSlot {
    fn offer(&mut self, bytes: Vec<u8>, actor: u64, sequence: u64, input: Option<RetainedTurnInput>) -> Result<(), Vec<u8>> {
        if self.frame.is_some() { return Err(bytes); }
        self.frame = Some(NativeRangeFrame { bytes, actor, sequence, input, #[cfg(any(test, feature = "testkit"))] acknowledged: None });
        Ok(())
    }
    fn release(&mut self) { self.claimed = false; }
    #[cfg(any(test, feature = "testkit"))]
    fn take(&mut self) -> Option<NativeRangeFrame> {
        if self.claimed { return None; }
        self.frame.take()
    }
}

/// 📏 An exclusive view of a parked native range frame. Returning or dropping the view keeps the frame parked.
pub struct NativeRangeFrameLease { executor: Arc<ShardExecutor>, residence: NativeRangeResidence, claim_live: bool }

#[derive(Clone, Copy, PartialEq, Eq)]
enum NativeRangeResidence { Executor, Shard }

/// 🔎 Borrowed range frame metadata and fixed source bytes, valid only during inspection.
pub struct NativeRangeFrameView<'a> { actor: u64, sequence: u64, input: Option<RetainedTurnInput>, wire: &'a [u8], source: &'a [u8] }

impl NativeRangeFrame {
    fn view(&self) -> Option<NativeRangeFrameView<'_>> {
        let start = self.bytes.len().checked_sub(semio_plugin_host_shard::ORIGINAL_RANGE_SOURCE_BYTES)?;
        Some(NativeRangeFrameView {
            actor: self.actor, sequence: self.sequence, input: self.input,
            wire: &self.bytes, source: &self.bytes[start..],
        })
    }
}

impl<'a> NativeRangeFrameView<'a> {
    pub fn actor(&self) -> u64 { self.actor }
    pub fn sequence(&self) -> u64 { self.sequence }
    pub fn issued_input(&self) -> Option<RetainedTurnInput> { self.input }
    pub fn wire(&self) -> &'a [u8] { self.wire }
    pub fn source(&self) -> &'a [u8] { self.source }
}

/// 🔏 Distinguishes a temporarily busy shard from an ended actor checkout.
#[derive(Debug, PartialEq, Eq)]
pub enum NativeRangeInspection<T> {
    Busy,
    Stale,
    Current(T),
}

fn inspect_native_range<R>(
    slot: &NativeRangeFrameSlot, shard: &ShardLoop, residence: NativeRangeResidence,
    inspect: impl FnOnce(NativeRangeFrameView<'_>) -> R,
) -> Option<R> {
    match residence {
        NativeRangeResidence::Executor => {
            let view = slot.frame.as_ref()?.view()?;
            if !shard.original_range_checkout_matches(view.actor(), view.issued_input()?, view.sequence(), view.source()) {
                return None;
            }
            Some(inspect(view))
        }
        NativeRangeResidence::Shard => shard.inspect_fixed_native_range(|actor, input, sequence, wire| {
            let start = wire.len().checked_sub(semio_plugin_host_shard::ORIGINAL_RANGE_SOURCE_BYTES)?;
            Some(inspect(NativeRangeFrameView {
                actor, input: Some(input), sequence, wire, source: &wire[start..],
            }))
        }).flatten(),
    }
}

impl NativeRangeFrameLease {
    /// 🎟️ Returns the issued input decoded from the retained frame.
    pub fn issued_input(&self) -> Option<RetainedTurnInput> {
        self.inspect(|frame| frame.issued_input()).flatten()
    }
    /// 🔍️ Checks the current pending actor and stamped Effect.
    pub fn checkout_is_current(&self) -> bool {
        matches!(self.inspect_current(|_| ()), NativeRangeInspection::Current(()))
    }

    /// 🧷 Inspects the exact paid frame while its actor checkout and stamped Effect are locked.
    pub fn inspect_current<R>(&self, inspect: impl FnOnce(NativeRangeFrameView<'_>) -> R) -> NativeRangeInspection<R> {
        if self.executor.closed.load(Ordering::Acquire) || !self.claim_live {
            return NativeRangeInspection::Stale;
        }
        let slot = self.executor.range_frame.lock().unwrap_or_else(PoisonError::into_inner);
        if !slot.claimed {
            return NativeRangeInspection::Stale;
        }
        let state = match self.executor.state.try_lock() {
            Ok(state) => state,
            Err(std::sync::TryLockError::WouldBlock) => return NativeRangeInspection::Busy,
            Err(std::sync::TryLockError::Poisoned(_)) => return NativeRangeInspection::Stale,
        };
        if state.polling || state.drive.is_some() {
            return NativeRangeInspection::Busy;
        }
        let Some(shard) = state.shard.as_ref() else { return NativeRangeInspection::Stale; };
        if self.executor.closed.load(Ordering::Acquire) {
            return NativeRangeInspection::Stale;
        }
        inspect_native_range(&slot, shard, self.residence, inspect)
            .map_or(NativeRangeInspection::Stale, NativeRangeInspection::Current)
    }

    /// 🧪 Reports whether the test receipt was applied, including its accepted/refused disposition.
    #[cfg(any(test, feature = "testkit"))]
    pub fn test_acknowledgement_status(&self) -> Option<bool> {
        let slot = self.executor.range_frame.lock().unwrap_or_else(PoisonError::into_inner);
        match self.residence {
            NativeRangeResidence::Executor => slot.frame.as_ref().and_then(|frame| frame.acknowledged),
            NativeRangeResidence::Shard => slot.fixed_receipt.and_then(Result::ok),
        }
    }

    /// 🧪 Reports whether the fixed test receipt reached its Source and left a failed debit.
    #[cfg(any(test, feature = "testkit"))]
    pub fn test_fixed_receipt_failed(&self) -> bool {
        self.residence == NativeRangeResidence::Shard
            && self.executor.range_frame.lock().unwrap_or_else(PoisonError::into_inner).fixed_receipt == Some(Err(()))
    }

    /// 🧪 Identifies fixed-wire custody without exposing its resident bytes.
    #[cfg(any(test, feature = "testkit"))]
    pub fn test_is_fixed(&self) -> bool { self.residence == NativeRangeResidence::Shard }

    /// 🧪 Applies one canonical test receipt while retaining the original frame in its slot.
    #[cfg(any(test, feature = "testkit"))]
    pub fn apply_test_acknowledgement(&self, wire: &[u8; 148]) -> bool {
        if wire[0] != 5 || wire[137] != 0 || wire[138] != 0 || self.executor.closed.load(Ordering::Acquire) { return false; }
        let mut cursor = 0;
        let decoded = {
            let mut context = Context::from_waker(Waker::noop());
            let mut decode = pin!(semio_plugin_host_shard::ShardFrame::pack_decode(wire, &mut cursor));
            match decode.as_mut().poll(&mut context) { Poll::Ready(Ok(frame)) => frame, _ => return false }
        };
        if cursor != wire.len() { return false; }
        let semio_plugin_host_shard::ShardFrame::RangeReceived { actor, input, receiving_sequence, spent, work_units_spent, accepted } = decoded else { return false };
        let mut slot = self.executor.range_frame.lock().unwrap_or_else(PoisonError::into_inner);
        if !self.claim_live || !slot.claimed { return false; }
        let Ok(mut state) = self.executor.state.try_lock() else { return false; };
        if state.polling || state.drive.is_some() || self.executor.closed.load(Ordering::Acquire) { return false; }
        let Some(shard) = state.shard.as_mut() else { return false; };
        match self.residence {
            NativeRangeResidence::Executor => {
                let Some(frame) = slot.frame.as_mut() else { return false; };
                if frame.acknowledged.is_some() || frame.actor != actor.0 || frame.input != Some(input) || frame.sequence != receiving_sequence {
                    return false;
                }
                let Some(view) = frame.view() else { return false; };
                if !shard.original_range_checkout_matches(actor.0, input, receiving_sequence, view.source()) {
                    return false;
                }
                if !shard.apply_test_original_range_receipt(actor, input, receiving_sequence, spent, work_units_spent, accepted) {
                    return false;
                }
                frame.acknowledged = Some(accepted);
                true
            }
            NativeRangeResidence::Shard => {
                if slot.fixed_receipt.is_some() || !shard.inspect_fixed_native_range(|owner, issued, sequence, _| {
                    owner == actor.0 && issued == input && sequence == receiving_sequence
                }).unwrap_or(false) {
                    return false;
                }
                let applied = shard.apply_test_fixed_native_range_receipt(actor, input, receiving_sequence, spent, work_units_spent, accepted);
                slot.fixed_receipt = Some(applied.then_some(accepted).ok_or(()));
                applied
            }
        }
    }
    /// 🧪 Transfers only the positively acknowledged claimed frame and resumes its source.
    #[cfg(any(test, feature = "testkit"))]
    pub fn take_test_acknowledged(self) -> Result<Vec<u8>, Self> {
        self.take_test_settled(true)
    }

    /// ↩️ Transfers only the negatively acknowledged claimed frame and resumes its source.
    #[cfg(any(test, feature = "testkit"))]
    pub fn take_test_refused(self) -> Result<Vec<u8>, Self> {
        self.take_test_settled(false)
    }

    #[cfg(any(test, feature = "testkit"))]
    fn take_test_settled(mut self, accepted: bool) -> Result<Vec<u8>, Self> {
        if self.residence != NativeRangeResidence::Executor { return Err(self); }
        let mut slot = self.executor.range_frame.lock().unwrap_or_else(PoisonError::into_inner);
        if !self.claim_live || !slot.claimed || !slot.frame.as_ref().is_some_and(|frame| frame.acknowledged == Some(accepted)) {
            drop(slot);
            return Err(self);
        }
        let frame = slot.frame.take().expect("settled frame remains in its claimed slot");
        slot.claimed = false;
        self.claim_live = false;
        drop(slot);
        self.executor.range_frame_wake.store(true, Ordering::Release);
        self.executor.schedule();
        Ok(frame.bytes)
    }
    /// 🔒 Returns the fixed test lease and permits its originating actor to retire the inline owner.
    #[cfg(any(test, feature = "testkit"))]
    pub fn release_test_fixed_for_retirement(mut self) -> Result<(), Self> {
        if !self.post_test_fixed_retirement() { return Err(self); }
        self.executor.schedule();
        Ok(())
    }

    #[cfg(any(test, feature = "testkit"))]
    fn post_test_fixed_retirement(&mut self) -> bool {
        if self.residence != NativeRangeResidence::Shard || !self.claim_live { return false; }
        let mut slot = self.executor.range_frame.lock().unwrap_or_else(PoisonError::into_inner);
        let Ok(mut state) = self.executor.state.try_lock() else { return false; };
        if !slot.claimed || !matches!(slot.fixed_receipt, Some(Ok(_))) ||
            !state.shard.as_ref().is_some_and(|shard| shard.fixed_native_range_occupied()) {
            return false;
        }
        state.fixed_range_retirement_requested = true;
        slot.fixed_receipt = None;
        slot.release();
        self.claim_live = false;
        true
    }

    /// 🔎 Inspects the retained allocation without copying it. The callback must not reenter this executor.
    pub fn inspect<R>(&self, inspect: impl FnOnce(NativeRangeFrameView<'_>) -> R) -> Option<R> {
        if self.residence == NativeRangeResidence::Shard {
            return match self.inspect_current(inspect) {
                NativeRangeInspection::Current(value) => Some(value),
                NativeRangeInspection::Busy | NativeRangeInspection::Stale => None,
            };
        }
        let slot = self.executor.range_frame.lock().unwrap_or_else(PoisonError::into_inner);
        slot.frame.as_ref()?.view().map(inspect)
    }
    /// ↩️ Returns the view; the executor retains the original frame.
    pub fn return_to_executor(self) { drop(self); }
}

impl Drop for NativeRangeFrameLease {
    fn drop(&mut self) {
        if self.claim_live {
            self.executor.range_frame.lock().unwrap_or_else(PoisonError::into_inner).release();
            if !self.executor.closed.load(Ordering::Acquire) {
                self.executor.outcomes.wake_native_range();
            }
        }
    }
}

/// 🏃️ Owns one [`ShardLoop`], its actor-affinity `state` mutex, and BOTH ends of one
/// [`ThreadTransport::new_pair`] duplex link internally — `shard_side` is handed to the `ShardLoop`
/// itself (its own `ShardTransport`), `kernel_side` stays here for [`ShardExecutor::send_frame`] to
/// inject inbound frames and for [`ShardExecutor::run`] to drain the outbound [`ShardOutcome`]s the
/// SAME pump call just produced — no external caller ever sees either transport end.
pub struct ShardExecutor {
    exact_close: semio_plugin_host_shard::ExactCloseLane,
    state: Mutex<ShardExecutorState>,
    kernel_side: ThreadTransport,
    range_frame: Mutex<NativeRangeFrameSlot>,
    #[cfg(any(test, feature = "testkit"))]
    capture_range_frame: AtomicBool,
    #[cfg(any(test, feature = "testkit"))]
    range_frame_wake: AtomicBool,
    ingress: Mutex<FixedOwnerRing<PendingIngressFrame, SHARD_DEFERRED_ITEMS>>,
    outcomes: Arc<OutcomeSink>,
    pool: Arc<WorkerPool>,
    /// 🚦 Single-flight gate: `true` while a pump job for this shard is either queued on the
    /// `WorkerPool` or actively running — see [`ShardExecutor::schedule`]/[`ShardExecutor::run`] for
    /// the full protocol this and [`Self::epoch`] together implement.
    scheduled: AtomicBool,
    /// 🕰️ Bumped once per [`ShardExecutor::send_frame`] call — the CORRECTNESS-CRITICAL "is there
    /// unseen work" signal (monotonic, so a concurrent bump is never lost the way a plain flag could
    /// be); [`Self::pending_lane_rank`] below is a separate, best-effort PRIORITY hint layered on top,
    /// not a substitute for this counter.
    pub epoch: AtomicU64,
    consumed_epoch: AtomicU64,
    /// ⚖️ The lowest (most urgent) [`lane_rank`] seen since the last time a pump job actually started
    /// — [`NO_LANE`] if nothing has arrived. Purely a submission-priority hint: a rare race can leave
    /// this looking less urgent than it should (see [`Self::schedule`]'s doc), which only ever costs
    /// this shard's next job a slightly worse `WorkerPool` lane, never a lost frame — [`Self::epoch`]
    /// is what actually guarantees every frame gets pumped.
    pending_lane_rank: AtomicU8,
    handoff: Mutex<Option<(PoolLane, PoolJob)>>,
    handoff_retry_armed: AtomicBool,
    handoff_retry_attempt: AtomicU8,
    handoff_retry_generation: AtomicU64,
    terminal_handoff: Mutex<Option<(WorkerSubmitErrorKind, PoolLane, PoolJob)>>,
    drive_generation: AtomicU64,
    drive_waiting: AtomicBool,
    drive_wake_queued: AtomicBool,
    closed: AtomicBool,
    ingress_gate: Mutex<()>,
    ingress_state: AtomicU8,
    terminal_overflow_occupied: AtomicBool,
    failure: Mutex<FixedOwnerRing<semio_plugin_guest_contract::PluginHostError, SHARD_DEFERRED_ITEMS>>,
    terminal_failure: Mutex<Option<semio_plugin_guest_contract::PluginHostError>>,
}

/// 📥 An exact close request and its original result reservation across admission refusal.
#[must_use]
pub struct ExactCloseAttempt {
    executor: Arc<ShardExecutor>,
    reservation: semio_plugin_host_shard::ExactCloseReservation,
    frame: Option<Vec<u8>>,
    admitted: bool,
    refusal: Option<IngressCloseReason>,
}

impl ExactCloseAttempt {
    /// 🧭 Checks the actual retained executor owner and exact close identity.
    pub fn belongs_to(&self, executor: &Arc<ShardExecutor>, actor: ActorId, registration: u64, generation: u64) -> bool {
        self.reservation.is_active() && Arc::ptr_eq(&self.executor, executor) && self.reservation.actor() == actor && self.reservation.registration() == registration && self.reservation.close_generation() == generation
    }

    /// 🚦 Attempts one physical admission while keeping a refused frame in this owner.
    pub fn try_submit(&mut self) -> bool {
        let Some(frame) = self.frame.take() else { return self.admitted };
        match self.executor.send_frame_now(frame, ActorLane::Maintenance) {
            FrameIngress::Admitted => { self.refusal = None; self.admitted = true; true }
            FrameIngress::Rejected(owner) => {
                self.refusal = Some(owner.reason());
                self.frame = Some(owner.into_frame());
                false
            }
        }
    }

    pub fn refusal(&self) -> Option<IngressCloseReason> { self.refusal }

    /// ↩️ Settles an actual refused admission and returns the original frame owner.
    pub fn try_cancel_refused(&mut self) -> Option<Vec<u8>> {
        if self.refusal.is_none() || self.frame.is_none() { return None; }
        if !self.executor.exact_close.settle_refused(&mut self.reservation) { return None; }
        self.refusal = None;
        self.frame.take()
    }

    /// 🔔 Polls only after the exact request has entered its originating executor.
    pub fn poll(&mut self, cx: &mut Context<'_>) -> Poll<Option<semio_plugin_host_shard::ExactCloseReceipt>> {
        if !self.admitted { return if self.frame.is_some() { Poll::Pending } else { Poll::Ready(None) }; }
        self.reservation.poll(cx)
    }
}

struct PendingIngressFrame {
    lane: ActorLane,
    bytes: Vec<u8>,
}

type ShardDriveFuture = Pin<Box<dyn Future<Output = (ShardLoop, ShardDrive)> + Send>>;

struct ShardExecutorState {
    shard: Option<ShardLoop>,
    drive: Option<ShardDriveFuture>,
    polling: bool,
    fixed_range_retirement_requested: bool,
    registrations: FixedOwnerRing<(ActorId, GuestInstance, Option<tokio::sync::oneshot::Sender<RegistrationAdmission>>), SHARD_DEFERRED_ITEMS>,
}

#[must_use]
pub enum RegistrationAdmission {
    Admitted(semio_plugin_host_shard::ShardActorAllocation),
    Refused(semio_plugin_host_shard::ShardRegistrationRejected),
    Stopped,
    Rejected { actor: ActorId, instance: GuestInstance, limit: AdmissionLimit },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IngressCloseReason {
    Closing,
    Shutdown,
    Poisoned,
    OverCapacity,
    TerminalCapacity,
}

pub enum FrameIngress {
    Admitted,
    Rejected(TerminalFrameOwner),
}

pub struct TerminalFrameOwner {
    reason: IngressCloseReason,
    frame: Vec<u8>,
}

impl TerminalFrameOwner {
    pub fn reason(&self) -> IngressCloseReason {
        self.reason
    }

    pub fn into_frame(self) -> Vec<u8> {
        self.frame
    }

    pub fn close(self) {
        drop(self.frame);
    }
}

struct ShardDriveWake {
    executor: Weak<ShardExecutor>,
    generation: u64,
}

impl Wake for ShardDriveWake {
    fn wake(self: Arc<Self>) {
        if let Some(executor) = self.executor.upgrade() {
            executor.request_drive_wake(self.generation);
        }
    }

    fn wake_by_ref(self: &Arc<Self>) {
        if let Some(executor) = self.executor.upgrade() {
            executor.request_drive_wake(self.generation);
        }
    }
}

struct ImmediateWake(AtomicBool);

impl Wake for ImmediateWake {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::Release);
    }
}

fn poll_drive_once<F: Future>(future: F) -> Option<F::Output> {
    let waker = Waker::from(Arc::new(ImmediateWake(AtomicBool::new(false))));
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => Some(output),
        Poll::Pending => None,
    }
}

fn poll_retained_drive_once(future: &mut ShardDriveFuture, executor: &Arc<ShardExecutor>, generation: u64) -> Option<(ShardLoop, ShardDrive)> {
    let waker = Waker::from(Arc::new(ShardDriveWake { executor: Arc::downgrade(executor), generation }));
    let mut context = Context::from_waker(&waker);
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => Some(output),
        Poll::Pending => None,
    }
}

fn claim_one_shot(flag: &AtomicBool) -> bool {
    flag.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_ok()
}

fn claim_drive_wake(active_generation: u64, generation: u64, queued: &AtomicBool) -> bool {
    generation == active_generation && claim_one_shot(queued)
}

impl ShardExecutor {
    /// ▶️ Builds the duplex transport pair, constructs the `ShardLoop` on `shard_side`, registers
    /// `initial` synchronously (no thread exists yet to race with — unlike `spawn`'s old
    /// `RegisterRequest`/ack rendezvous, there is no interleaving to close here at all), and returns
    /// an `Arc` (needed so [`ShardExecutor::schedule`] can hand `WorkerPool::submit` a strong
    /// self-reference for its job closure).
    pub async fn new(pool: Arc<WorkerPool>, runtime: Arc<GuestRuntimes>, initial: Vec<(ActorId, GuestInstance)>, outcomes: Arc<OutcomeSink>,identity:semio_plugin_host_shard::identity::OriginalShardIdentityIssuer) -> Arc<ShardExecutor> {
        let (kernel_side, shard_side) = ThreadTransport::new_pair().await;
        let mut shard = ShardLoop::new(runtime, ShardTransports::SharedThread(SharedThreadTransport(Arc::new(shard_side))),identity).await;
        let exact_close = semio_plugin_host_shard::ExactCloseLane::new();
        assert!(shard.attach_exact_close_lane(exact_close.clone()));
        for (actor, instance) in initial {
            if let Err(rejected) = shard.register(actor, instance) {
                shard.runtime.drop_instance(rejected.instance).await;
                let _ = shard.send_outcome(&ShardOutcome::Fault { actor: actor.0, message: format!("initial shard registration refused: {:?}", rejected.reason) }).await;
            }
        }
        Arc::new(ShardExecutor {
            exact_close,
            state: Mutex::new(ShardExecutorState { shard: Some(shard), drive: None, polling: false, fixed_range_retirement_requested: false, registrations: FixedOwnerRing::new(SHARD_DEFERRED_BYTES) }),
            kernel_side,
            range_frame: Mutex::new(NativeRangeFrameSlot::default()),
            #[cfg(any(test, feature = "testkit"))]
            capture_range_frame: AtomicBool::new(false),
            #[cfg(any(test, feature = "testkit"))]
            range_frame_wake: AtomicBool::new(false),
            ingress: Mutex::new(FixedOwnerRing::new(SHARD_DEFERRED_BYTES)),
            outcomes,
            pool,
            scheduled: AtomicBool::new(false),
            epoch: AtomicU64::new(0),
            consumed_epoch: AtomicU64::new(0),
            pending_lane_rank: AtomicU8::new(NO_LANE),
            handoff: Mutex::new(None),
            handoff_retry_armed: AtomicBool::new(false),
            handoff_retry_attempt: AtomicU8::new(0),
            handoff_retry_generation: AtomicU64::new(0),
            terminal_handoff: Mutex::new(None),
            drive_generation: AtomicU64::new(0),
            drive_waiting: AtomicBool::new(false),
            drive_wake_queued: AtomicBool::new(false),
            closed: AtomicBool::new(false),
            ingress_gate: Mutex::new(()),
            ingress_state: AtomicU8::new(0),
            terminal_overflow_occupied: AtomicBool::new(false),
            failure: Mutex::new(FixedOwnerRing::new(SHARD_DEFERRED_BYTES)),
            terminal_failure: Mutex::new(None),
        })
    }

    /// 🎫 Reserves the exact close slot only in testkit until close authority is issued.
    pub fn reserve_exact_close(&self, actor: ActorId, registration: u64, generation: u64) -> Option<semio_plugin_host_shard::ExactCloseReservation> {
        #[cfg(any(test, feature = "testkit"))]
        { self.exact_close.reserve(actor, registration, generation) }
        #[cfg(not(any(test, feature = "testkit")))]
        { let _ = (actor, registration, generation); None }
    }

    /// 📦 Binds the caller-owned exact frame to its originating reserved executor.
    pub fn prepare_exact_close(self: &Arc<Self>, mut reservation: semio_plugin_host_shard::ExactCloseReservation, frame: Vec<u8>) -> Result<ExactCloseAttempt, (semio_plugin_host_shard::ExactCloseReservation, Vec<u8>)> {
        if !self.exact_close.owns(&reservation) { return Err((reservation, frame)); }
        let mut offset = 0;
        let decoded = poll_drive_once(semio_plugin_host_shard::ShardFrame::pack_decode(&frame, &mut offset));
        let exact = matches!(decoded, Some(Ok(semio_plugin_host_shard::ShardFrame::UnregisterExact { actor, registration, close_generation })) if actor == reservation.actor() && registration == reservation.registration() && close_generation == reservation.close_generation());
        if !exact || offset != frame.len() || !reservation.seal() { return Err((reservation, frame)); }
        Ok(ExactCloseAttempt { executor: Arc::clone(self), reservation, frame: Some(frame), admitted: false, refusal: None })
    }

    /// 🧪 Enables the original range sender and bounded executor capture only in an explicit testkit build.
    #[cfg(any(test, feature = "testkit"))]
    pub fn enable_test_original_range_capture(&self) -> bool {
        let Ok(mut state) = self.state.try_lock() else { return false };
        if state.polling { return false; }
        let Some(shard) = state.shard.as_mut() else { return false };
        shard.enable_test_original_range();
        self.capture_range_frame.store(true, Ordering::Release);
        true
    }

    /// 🧪 Selects the direct fixed resident producer for an isolated test executor.
    #[cfg(any(test, feature = "testkit"))]
    pub fn enable_test_original_fixed_range_capture(&self) -> bool {
        let Ok(mut state) = self.state.try_lock() else { return false; };
        if state.polling || state.drive.is_some() || self.capture_range_frame.load(Ordering::Acquire) {
            return false;
        }
        let Some(shard) = state.shard.as_mut() else { return false; };
        shard.enable_test_original_fixed_range();
        true
    }

    /// 📥 Claims the exact current frame while the caller's eligibility check can still see its checkout.
    pub fn claim_native_range_frame(
        self: &Arc<Self>, eligible: impl FnOnce(NativeRangeFrameView<'_>) -> bool,
    ) -> NativeRangeInspection<NativeRangeFrameLease> {
        if self.closed.load(Ordering::Acquire) { return NativeRangeInspection::Stale; }
        let mut slot = match self.range_frame.try_lock() {
            Ok(slot) => slot,
            Err(std::sync::TryLockError::WouldBlock) => return NativeRangeInspection::Busy,
            Err(std::sync::TryLockError::Poisoned(_)) => return NativeRangeInspection::Stale,
        };
        if slot.claimed { return NativeRangeInspection::Busy; }
        let state = match self.state.try_lock() {
            Ok(state) => state,
            Err(std::sync::TryLockError::WouldBlock) => return NativeRangeInspection::Busy,
            Err(std::sync::TryLockError::Poisoned(_)) => return NativeRangeInspection::Stale,
        };
        if state.polling || state.drive.is_some() { return NativeRangeInspection::Busy; }
        let Some(shard) = state.shard.as_ref() else { return NativeRangeInspection::Stale; };
        let residence = if slot.frame.is_some() { NativeRangeResidence::Executor } else { NativeRangeResidence::Shard };
        if self.closed.load(Ordering::Acquire) || inspect_native_range(&slot, shard, residence, eligible) != Some(true) {
            return NativeRangeInspection::Stale;
        }
        slot.claimed = true;
        NativeRangeInspection::Current(NativeRangeFrameLease { executor: Arc::clone(self), residence, claim_live: true })
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn take_test_range_frame(self: &Arc<Self>) -> Option<Vec<u8>> {
        let frame = self.range_frame.lock().unwrap_or_else(PoisonError::into_inner).take();
        if frame.is_some() {
            self.range_frame_wake.store(true, Ordering::Release);
            self.schedule();
        }
        frame.map(|frame| frame.bytes)
    }

    /// 🆕️ Acknowledges physical admission; a running drive retains the incoming owner in its fixed ring.
    /// Refusal returns the exact guest instance, and a cancelled receiver leaves a discoverable close owner.
    pub async fn register(self: &Arc<Self>, actor: ActorId, instance: GuestInstance) -> RegistrationAdmission {
        let receive = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if self.closed.load(Ordering::Acquire) || self.ingress_state.load(Ordering::Acquire) != 0 || self.pool.is_shutdown() {
                return RegistrationAdmission::Refused(semio_plugin_host_shard::ShardRegistrationRejected { actor, instance, reason: semio_plugin_host_shard::ShardRegistrationReason::Stopped,identity_refusal:None });
            }
            if let Some(shard) = state.shard.as_mut() {
                return match shard.register(actor, instance) {
                    Ok(allocation) => RegistrationAdmission::Admitted(allocation),
                    Err(rejected) => RegistrationAdmission::Refused(rejected),
                };
            }
            let (reply, receive) = tokio::sync::oneshot::channel();
            match state.registrations.try_push((actor, instance, Some(reply)), size_of::<(ActorId, GuestInstance)>()) {
                Ok(_) => receive,
                Err(rejected) => return RegistrationAdmission::Rejected { actor: rejected.owner.0, instance: rejected.owner.1, limit: rejected.limit },
            }
        };
        self.schedule();
        receive.await.unwrap_or(RegistrationAdmission::Stopped)
    }

    /// 🧯️ Transfers the exact last malformed-frame or shard-drive failure to the host.
    pub fn take_failure(&self) -> Option<semio_plugin_guest_contract::PluginHostError> {
        let failure = self.failure.lock().unwrap_or_else(PoisonError::into_inner).pop_front().map(|(_, failure)| failure);
        failure.or_else(|| self.terminal_failure.lock().unwrap_or_else(PoisonError::into_inner).take())
    }

    /// 🧯️ Transfers the exact successor closure terminally rejected by a stopped or poisoned
    /// pool, or by exhausting the finite quiet-ingress retry budget.
    pub fn take_terminal_handoff(&self) -> Option<(WorkerSubmitErrorKind, PoolLane, PoolJob)> {
        self.terminal_handoff.lock().unwrap_or_else(PoisonError::into_inner).take()
    }

    /// 🔁️ Re-arms the single exact terminal successor after its owning host has restored pool
    /// admission. Each call transfers at most one closure back to the finite handoff slot.
    pub fn resume_terminal_handoff(self: &Arc<Self>) -> bool {
        let Some((_, lane, job)) = self.terminal_handoff.lock().unwrap_or_else(PoisonError::into_inner).take() else {
            return false;
        };
        *self.handoff.lock().unwrap_or_else(PoisonError::into_inner) = Some((lane, job));
        self.handoff_retry_attempt.store(0, Ordering::Release);
        {
            let _ingress = self.ingress_gate.lock().unwrap_or_else(PoisonError::into_inner);
            self.ingress_state.store(0, Ordering::Release);
        }
        self.closed.store(false, Ordering::Release);
        self.schedule();
        true
    }

    pub fn take_terminal_frame(self: &Arc<Self>) -> Option<Vec<u8>> {
        let (frame, rearmed_epoch) = self.state.lock().unwrap_or_else(PoisonError::into_inner).shard.as_mut().map_or((None, None), ShardLoop::take_terminal_frame_and_rearm);
        if let Some(epoch) = rearmed_epoch {
            self.terminal_overflow_occupied.store(false, Ordering::Release);
            self.acknowledge_consumed_epoch(epoch);
            if !self.closed.load(Ordering::Acquire) && self.consumed_epoch.load(Ordering::Acquire) < self.epoch.load(Ordering::Acquire) {
                self.schedule();
            }
        }
        frame
    }

    pub fn close_terminal_frame(self: &Arc<Self>) -> bool {
        self.take_terminal_frame().is_some()
    }

    pub fn take_terminal_completion(&self) -> Option<(u64, semio_framework::kernel::Event)> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).shard.as_mut().and_then(ShardLoop::take_terminal_completion)
    }

    pub fn take_terminal_authority(&self) -> Option<DeferredAuthority> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).shard.as_mut().and_then(ShardLoop::take_terminal_authority)
    }

    /// ✉️ Retains one already-encoded [`super::ShardFrame`] in the finite ingress ring and
    /// schedules a pump job on `lane`. The next drive selects the most urgent retained lane while
    /// preserving arrival order within equal lanes.
    pub async fn send_frame(self: &Arc<Self>, bytes: Vec<u8>, lane: ActorLane) -> FrameIngress {
        self.send_frame_now(bytes, lane)
    }

    fn send_frame_now(self: &Arc<Self>, bytes: Vec<u8>, lane: ActorLane) -> FrameIngress {
        let ingress = self.ingress_gate.lock().unwrap_or_else(PoisonError::into_inner);
        if bytes.len() > SHARD_FRAME_MAX_BYTES {
            return FrameIngress::Rejected(TerminalFrameOwner { reason: IngressCloseReason::OverCapacity, frame: bytes });
        }
        if self.terminal_overflow_occupied.load(Ordering::Acquire) {
            return FrameIngress::Rejected(TerminalFrameOwner { reason: IngressCloseReason::TerminalCapacity, frame: bytes });
        }
        if self.pool.is_shutdown() && self.ingress_state.load(Ordering::Acquire) == 0 {
            self.ingress_state.store(2, Ordering::Release);
        }
        if self.ingress_state.load(Ordering::Acquire) != 0 || self.closed.load(Ordering::Acquire) {
            return FrameIngress::Rejected(TerminalFrameOwner { reason: self.ingress_close_reason(), frame: bytes });
        }
        let byte_len = bytes.len();
        if let Err(rejected) = self.ingress.lock().unwrap_or_else(PoisonError::into_inner).try_push(PendingIngressFrame { lane, bytes }, byte_len) {
            return FrameIngress::Rejected(TerminalFrameOwner { reason: IngressCloseReason::OverCapacity, frame: rejected.owner.bytes });
        }
        self.epoch.fetch_add(1, Ordering::SeqCst);
        self.bump_lane_hint(lane);
        drop(ingress);
        self.schedule();
        FrameIngress::Admitted
    }

    fn take_next_ingress_frame(&self) -> Option<Vec<u8>> {
        let mut ingress = self.ingress.lock().unwrap_or_else(PoisonError::into_inner);
        let offset = (0..ingress.len).min_by_key(|offset| lane_rank(ingress.get(*offset).expect("ingress offset remains occupied").lane))?;
        ingress.pop_at(offset).map(|(_, frame)| frame.bytes)
    }

    fn ingress_close_reason(&self) -> IngressCloseReason {
        match self.ingress_state.load(Ordering::Acquire) {
            2 => IngressCloseReason::Shutdown,
            3 => IngressCloseReason::Poisoned,
            _ => IngressCloseReason::Closing,
        }
    }

    fn close_ingress(&self, reason: IngressCloseReason) {
        let _ingress = self.ingress_gate.lock().unwrap_or_else(PoisonError::into_inner);
        let state = match reason {
            IngressCloseReason::Closing => 1,
            IngressCloseReason::Shutdown => 2,
            IngressCloseReason::Poisoned => 3,
            IngressCloseReason::OverCapacity | IngressCloseReason::TerminalCapacity => 1,
        };
        if self.ingress_state.load(Ordering::Acquire) == 0 {
            self.ingress_state.store(state, Ordering::Release);
        }
    }

    fn bump_lane_hint(&self, lane: ActorLane) {
        let rank = lane_rank(lane);
        let mut observed = self.pending_lane_rank.load(Ordering::SeqCst);
        while rank < observed {
            match self.pending_lane_rank.compare_exchange_weak(observed, rank, Ordering::SeqCst, Ordering::SeqCst) {
                Ok(_) => break,
                Err(current) => observed = current,
            }
        }
    }

    /// 🚦 Single-flight submission: `WorkerPool::submit`s a fresh [`Self::run`] job only when
    /// `scheduled` was false (the classic Akka-mailbox / "mailbox already has a runner" idiom) — a
    /// `send_frame` that arrives while a drive job is already queued or running just returns, trusting
    /// [`Self::run`]'s post-turn epoch re-check to submit a successor. `pending_lane_rank` is
    /// read-and-reset here for the fresh job's OWN
    /// submission lane; a `send_frame` racing between this read and the reset can have its priority
    /// hint silently overwritten (worst case: the fresh job runs on a less urgent `WorkerPool::Lane`
    /// than it should have) — never a dropped frame, since [`Self::epoch`] (bumped in [`Self::
    /// send_frame`] before this is ever reached) is the sole signal [`Self::run`] trusts for "is
    /// there real work left."
    fn schedule(self: &Arc<Self>) {
        if self.closed.load(Ordering::Acquire) {
            return;
        }
        if self.scheduled.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_err() {
            return;
        }
        let admitted_epoch = self.epoch.load(Ordering::Acquire);
        let retained = self.handoff.lock().unwrap_or_else(PoisonError::into_inner).take();
        let (lane, job) = retained.unwrap_or_else(|| {
            let rank = self.pending_lane_rank.swap(NO_LANE, Ordering::AcqRel);
            let worker = Arc::clone(self);
            (pool_lane_for_rank(rank), Box::new(move || worker.run(admitted_epoch)))
        });
        match self.pool.try_submit(lane, job) {
            Ok(()) => {
                self.handoff_retry_attempt.store(0, Ordering::Release);
                self.handoff_retry_armed.store(false, Ordering::Release);
                self.handoff_retry_generation.fetch_add(1, Ordering::AcqRel);
            }
            Err(rejected) => {
                let kind = rejected.kind();
                let job = rejected.into_job();
                self.scheduled.store(false, Ordering::Release);
                match kind {
                    WorkerSubmitErrorKind::Shutdown | WorkerSubmitErrorKind::Poisoned => self.terminalize_handoff(kind, lane, job),
                    WorkerSubmitErrorKind::Contended | WorkerSubmitErrorKind::Saturated => {
                        *self.handoff.lock().unwrap_or_else(PoisonError::into_inner) = Some((lane, job));
                        self.arm_handoff_retry();
                    }
                }
            }
        }
    }

    fn arm_handoff_retry(self: &Arc<Self>) {
        if !claim_one_shot(&self.handoff_retry_armed) {
            return;
        }
        let generation = self.handoff_retry_generation.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
        let attempt = self.handoff_retry_attempt.fetch_add(1, Ordering::AcqRel).saturating_add(1);
        if attempt > 8 {
            self.handoff_retry_armed.store(false, Ordering::Release);
            if let Some((lane, job)) = self.handoff.lock().unwrap_or_else(PoisonError::into_inner).take() {
                self.terminalize_handoff(WorkerSubmitErrorKind::Saturated, lane, job);
            }
            return;
        }
        let deadline = self.pool.now_ms().saturating_add(1u64 << attempt.min(6));
        let executor = Arc::clone(self);
        self.pool.callback_at(deadline, move || {
            if generation != executor.handoff_retry_generation.load(Ordering::Acquire) {
                return;
            }
            executor.handoff_retry_armed.store(false, Ordering::Release);
            if executor.pool.is_shutdown() {
                if let Some((lane, job)) = executor.handoff.lock().unwrap_or_else(PoisonError::into_inner).take() {
                    executor.terminalize_handoff(WorkerSubmitErrorKind::Shutdown, lane, job);
                }
                return;
            }
            if executor.handoff.lock().unwrap_or_else(PoisonError::into_inner).is_some() {
                executor.schedule();
            }
        });
    }

    fn refuse_pending_registrations(&self) {
        let count = self.state.lock().unwrap_or_else(PoisonError::into_inner).registrations.len;
        for _ in 0..count {
            let (bytes, owner) = {
                let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
                let before = state.registrations.bytes;
                let owner = state.registrations.pop_front();
                (before - state.registrations.bytes, owner)
            };
            let Some((_, (actor, instance, reply))) = owner else { break };
            let unclaimed = match reply {
                Some(reply) => {
                    let refusal = RegistrationAdmission::Refused(semio_plugin_host_shard::ShardRegistrationRejected { actor, instance, reason: semio_plugin_host_shard::ShardRegistrationReason::Stopped,identity_refusal:None });
                    match reply.send(refusal) {
                        Ok(()) => None,
                        Err(RegistrationAdmission::Refused(owner)) => Some(owner.instance),
                        Err(_) => unreachable!("only an owner-bearing refusal was sent"),
                    }
                }
                None => Some(instance),
            };
            if let Some(instance) = unclaimed {
                let returned = self.state.lock().unwrap_or_else(PoisonError::into_inner).registrations.try_push((actor, instance, None), bytes);
                assert!(returned.is_ok(), "terminal handback must retain its original fixed slot credit");
            }
        }
    }

    pub fn take_unclaimed_registration(&self) -> Option<(ActorId, GuestInstance)> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let offset = (0..state.registrations.len).find(|index| state.registrations.get(*index).is_some_and(|(_, _, reply)| reply.is_none()))?;
        state.registrations.pop_at(offset).map(|(_, (actor, instance, _))| (actor, instance))
    }

    fn terminalize_handoff(&self, kind: WorkerSubmitErrorKind, lane: PoolLane, job: PoolJob) {
        self.close_ingress(match kind {
            WorkerSubmitErrorKind::Shutdown => IngressCloseReason::Shutdown,
            WorkerSubmitErrorKind::Poisoned => IngressCloseReason::Poisoned,
            WorkerSubmitErrorKind::Contended | WorkerSubmitErrorKind::Saturated => IngressCloseReason::Closing,
        });
        self.closed.store(true, Ordering::Release);
        self.refuse_pending_registrations();
        let previous = self.terminal_handoff.lock().unwrap_or_else(PoisonError::into_inner).replace((kind, lane, job));
        debug_assert!(previous.is_none(), "ShardExecutor: exactly one terminal handoff owner");
    }

    fn request_drive_wake(self: &Arc<Self>, generation: u64) {
        if !claim_drive_wake(self.drive_generation.load(Ordering::Acquire), generation, &self.drive_wake_queued) {
            return;
        }
        if self.drive_waiting.swap(false, Ordering::AcqRel) {
            self.schedule();
        }
    }

    fn retain_failure(&self, failure: semio_plugin_guest_contract::PluginHostError) {
        let result = self.failure.lock().unwrap_or_else(PoisonError::into_inner).try_push(failure, size_of::<semio_plugin_guest_contract::PluginHostError>());
        if let Err(rejected) = result {
            self.close_ingress(IngressCloseReason::Closing);
            self.closed.store(true, Ordering::Release);
            self.refuse_pending_registrations();
            let previous = self.terminal_failure.lock().unwrap_or_else(PoisonError::into_inner).replace(rejected.owner);
            debug_assert!(previous.is_none(), "ShardExecutor: exactly one terminal failure owner");
        }
    }

    fn acknowledge_consumed_epoch(&self, epoch: u64) {
        let previous = epoch.checked_sub(1).expect("ShardExecutor: shard epochs start at one");
        if self.consumed_epoch.compare_exchange(previous, epoch, Ordering::AcqRel, Ordering::Acquire).is_err() {
            self.retain_failure(semio_plugin_guest_contract::PluginHostError::Plugin(format!("ShardExecutor: ingress epoch {epoch} was consumed out of FIFO order")));
        }
    }

    /// 🏃 The `WorkerPool` job body. A stale admitted epoch yields before locking shard state.
    /// A current admission polls exactly one bounded drive opportunity and takes at most one already
    /// buffered outcome with [`ThreadTransport::try_recv_now`]. A successor is attempted only when
    /// retained shard or ingress work remains; finite admission rejection stores the exact closure
    /// returned by [`WorkerPool::try_submit`] for the next retry.
    fn run(self: Arc<Self>, admitted_epoch: u64) {
        if admitted_epoch != self.epoch.load(Ordering::Acquire) {
            self.scheduled.store(false, Ordering::Release);
            self.schedule();
            return;
        }
        #[cfg(any(test, feature = "testkit"))]
        {
            let slot = self.range_frame.lock().unwrap_or_else(PoisonError::into_inner);
            if self.capture_range_frame.load(Ordering::Acquire) && slot.frame.is_some() {
                self.scheduled.store(false, Ordering::Release);
                return;
            }
        }
        self.drive_waiting.store(false, Ordering::Release);
        self.drive_wake_queued.store(false, Ordering::Release);
        let mut drive = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            assert!(!state.polling, "ShardExecutor: a drive already owns this poll opportunity");
            let may_retire_fixed = state.fixed_range_retirement_requested;
            if let Some(shard) = state.shard.as_mut().filter(|shard| !shard.fixed_native_range_resumable()) {
                let step = if may_retire_fixed { shard.drive_fixed_native_range_close() } else { Ok(FixedNativeRangeCloseStep::Pending) };
                if matches!(&step, Ok(FixedNativeRangeCloseStep::Retired { .. } | FixedNativeRangeCloseStep::Empty)) {
                    state.fixed_range_retirement_requested = false;
                }
                self.scheduled.store(false, Ordering::Release);
                drop(state);
                match step {
                    Ok(FixedNativeRangeCloseStep::Advanced | FixedNativeRangeCloseStep::Retired { .. }) => self.schedule(),
                    Ok(FixedNativeRangeCloseStep::Pending | FixedNativeRangeCloseStep::Empty) => {}
                    Err(error) => self.retain_failure(error),
                }
                return;
            }
            if state.drive.is_none() {
                let mut shard = state.shard.take().expect("ShardExecutor: retained drive lost shard ownership");
                let registration = state.registrations.pop_front().map(|(_, owner)| owner);
                let primed = shard.can_accept_primed_frame().then(|| self.take_next_ingress_frame()).flatten();
                self.drive_generation.fetch_add(1, Ordering::AcqRel);
                state.drive = Some(Box::pin(async move {
                    if let Some((actor, instance, reply)) = registration {
                        if let Some(reply) = reply.filter(|reply| !reply.is_closed()) {
                            let outcome = match shard.register(actor, instance) {
                                Ok(allocation) => RegistrationAdmission::Admitted(allocation),
                                Err(rejected) => RegistrationAdmission::Refused(rejected),
                            };
                            if let Err(unreceived) = reply.send(outcome) {
                                match unreceived {
                                    RegistrationAdmission::Admitted(_) => shard.unregister(actor).await,
                                    RegistrationAdmission::Refused(rejected) => shard.runtime.drop_instance(rejected.instance).await,
                                    RegistrationAdmission::Rejected { instance, .. } => shard.runtime.drop_instance(instance).await,
                                    RegistrationAdmission::Stopped => {}
                                }
                            }
                        } else {
                            shard.runtime.drop_instance(instance).await;
                        }
                    }
                    let drive = shard.drive_one_primed(primed).await;
                    (shard, drive)
                }));
            }
            state.polling = true;
            state.drive.take().expect("ShardExecutor: drive cursor missing")
        };
        let generation = self.drive_generation.load(Ordering::Acquire);
        let result = poll_retained_drive_once(&mut drive, &self, generation);
        let (polled, registrations_remain, fixed_range_parked) = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.polling = false;
            let polled = match result {
                Some((shard, drive)) => {
                    if matches!(&drive, ShardDrive::Fault { terminal_overflow: true, .. }) {
                        self.terminal_overflow_occupied.store(true, Ordering::Release);
                        self.close_ingress(IngressCloseReason::TerminalCapacity);
                    } else if matches!(&drive, ShardDrive::Fault { terminal_frame: true, .. }) {
                        self.close_ingress(IngressCloseReason::Closing);
                    }
                    state.shard = Some(shard);
                    Some(drive)
                }
                None => {
                    state.drive = Some(drive);
                    None
                }
            };
            let fixed_range_parked = state.shard.as_ref().is_some_and(|shard| shard.fixed_native_range_occupied());
            (polled, !state.registrations.is_empty(), fixed_range_parked)
        };
        let Some(drive) = polled else {
            self.scheduled.store(false, Ordering::Release);
            self.drive_waiting.store(true, Ordering::Release);
            if self.drive_wake_queued.swap(false, Ordering::AcqRel) && self.drive_waiting.swap(false, Ordering::AcqRel) {
                self.schedule();
            }
            return;
        };
        self.drive_generation.fetch_add(1, Ordering::AcqRel);
        let (consumed_epoch, shard_more, terminal_overflow) = match &drive {
            ShardDrive::Idle { consumed_epoch } => (*consumed_epoch, false, false),
            ShardDrive::MoreWork { consumed_epoch } => (*consumed_epoch, true, false),
            ShardDrive::Blocked => (None, false, false),
            ShardDrive::Fault { consumed_epoch, work_remains, terminal_overflow, .. } => (*consumed_epoch, *work_remains, *terminal_overflow),
        };
        if let Some(epoch) = consumed_epoch {
            self.acknowledge_consumed_epoch(epoch);
        }
        if let Some(bytes) = self.kernel_side.try_recv_now() {
            let mut pos = 0usize;
            match poll_drive_once(ShardOutcome::pack_decode(&bytes, &mut pos)) {
                Some(Ok(outcome)) => {
                    #[cfg(any(test, feature = "testkit"))]
                    if self.capture_range_frame.load(Ordering::Acquire) && pos == bytes.len() && matches!(outcome, ShardOutcome::OriginalRange { .. }) {
                        let ShardOutcome::OriginalRange { actor, input, receiving_sequence, .. } = outcome else { unreachable!() };
                        let result = self.range_frame.lock().unwrap_or_else(PoisonError::into_inner).offer(bytes, actor, receiving_sequence, Some(input));
                        assert!(result.is_ok(), "single-flight range frame slot");
                        self.outcomes.wake_native_range();
                    } else { self.outcomes.push(outcome); }
                    #[cfg(not(any(test, feature = "testkit")))]
                    self.outcomes.push(outcome);
                },
                Some(Err(error)) => self.retain_failure(semio_plugin_guest_contract::PluginHostError::Plugin(format!("ShardExecutor: malformed outcome: {error:?}"))),
                None => self.retain_failure(semio_plugin_guest_contract::PluginHostError::Plugin("ShardExecutor: outcome decoder suspended without a retained cursor".to_string())),
            }
        }
        if let ShardDrive::Fault { error, .. } = drive {
            self.retain_failure(error);
        }
        if fixed_range_parked {
            self.scheduled.store(false, Ordering::Release);
            self.outcomes.wake_native_range();
            return;
        }
        let work_remains = !terminal_overflow && (registrations_remain || shard_more || self.consumed_epoch.load(Ordering::Acquire) < self.epoch.load(Ordering::Acquire));
        self.scheduled.store(false, Ordering::Release);
        #[cfg(any(test, feature = "testkit"))]
        let range_wake = self.range_frame_wake.swap(false, Ordering::AcqRel);
        #[cfg(not(any(test, feature = "testkit")))]
        let range_wake = false;
        if !terminal_overflow && (range_wake || work_remains || self.consumed_epoch.load(Ordering::Acquire) < self.epoch.load(Ordering::Acquire)) {
            self.schedule();
        }
    }
}

#[cfg(any(test, feature = "testkit"))]
#[path = "testkit.rs"]
pub mod testkit;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
