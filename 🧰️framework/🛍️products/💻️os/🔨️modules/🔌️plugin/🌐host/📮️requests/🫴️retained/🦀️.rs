//! 🫴️ Send-safe reply custody from one actor registry into its original retained job.
use super::OriginalOpenIdentity;
use semio_framework::Fault;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::cell::UnsafeCell;
use std::mem::size_of;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::Waker;

/// 🔒️ One allocation-free lock: `std::sync::Mutex` boxes a hidden pthread mutex on its first lock on every pthread target, a platform-dependent heap block a quoted close release could never name.
pub(super) struct Lock<T> {
    held: AtomicBool,
    value: UnsafeCell<T>,
}

unsafe impl<T: Send> Sync for Lock<T> {}

/// 🔑️ Exclusive access: shared across threads only when `T: Sync`, as `std::sync::MutexGuard`.
pub(super) struct LockGuard<'a, T>(&'a Lock<T>);

unsafe impl<T: Send> Send for LockGuard<'_, T> {}
unsafe impl<T: Sync> Sync for LockGuard<'_, T> {}

impl<T> Lock<T> {
    pub(super) fn new(value: T) -> Self { Self { held: AtomicBool::new(false), value: UnsafeCell::new(value) } }

    pub(super) fn try_lock(&self) -> Option<LockGuard<'_, T>> { self.held.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).ok().map(|_| LockGuard(self)) }

    /// ⏳️ Spins a bounded number of rounds on a plain load (no cache-line writes while contended), then yields the thread between attempts.
    pub(super) fn lock(&self) -> LockGuard<'_, T> {
        const SPINS: u32 = 64;
        let mut spins = 0;
        loop {
            if let Some(guard) = self.try_lock() { return guard; }
            while self.held.load(Ordering::Relaxed) {
                if spins < SPINS { spins += 1; std::hint::spin_loop(); } else { std::thread::yield_now(); }
            }
        }
    }
}

impl<T> Deref for LockGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T { unsafe { &*self.0.value.get() } }
}

impl<T> DerefMut for LockGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T { unsafe { &mut *self.0.value.get() } }
}

impl<T> Drop for LockGuard<'_, T> {
    fn drop(&mut self) { self.0.held.store(false, Ordering::Release); }
}

struct Reply {
    result: Option<Result<Vec<u8>, Fault>>,
    ended: bool,
    wake: Option<Waker>,
}

impl Drop for Reply {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.result.is_none(), "retained host reply abandoned its original response"); }
}

pub(super) struct SharedRequestSender(Arc<Lock<Reply>>);

/// 📬️ One movable reply receiver; the actor-local Host and request registry never cross threads.
pub struct SharedRequestReceiver {
    open: Option<OriginalOpenIdentity>,
    issued_original: Option<OriginalOpenIdentity>,
    source: Option<Arc<Lock<Reply>>>,
    closing: Option<ControlledRetirement<Result<Vec<u8>, Fault>>>,
}

pub(super) fn pair(wake: Waker, open: Option<OriginalOpenIdentity>, issued_original: Option<OriginalOpenIdentity>) -> (SharedRequestSender, SharedRequestReceiver) {
    let source = Arc::new(Lock::new(Reply { result: None, ended: false, wake: Some(wake) }));
    (SharedRequestSender(source.clone()), SharedRequestReceiver { open, issued_original, source: Some(source), closing: None })
}

impl SharedRequestSender {
    pub(super) fn owned_by_wake(&self, wake: &Waker) -> bool {
        self.0.try_lock().is_some_and(|reply| !reply.ended && reply.wake.as_ref().is_some_and(|owner| owner.will_wake(wake)))
    }

    pub(super) fn receive_deferred(&self, original: &mut Option<Result<Vec<u8>, Fault>>) -> Option<Option<Waker>> {
        let mut reply = self.0.try_lock()?;
        if reply.ended || reply.result.is_some() || original.is_none() { return None; }
        reply.result = original.take();
        reply.ended = true;
        Some(reply.wake.take())
    }
}

impl Drop for SharedRequestSender {
    fn drop(&mut self) {
        let wake = { let mut reply = self.0.lock(); reply.ended = true; reply.wake.take() };
        if let Some(wake) = wake { wake.wake(); }
    }
}

impl SharedRequestReceiver {
    /// 📥️ Moves exactly the funded response owner without cloning its body or consuming a refused slot.
    pub fn take_original(&mut self, cx: &mut StepContext<'_>) -> Result<Option<Result<Vec<u8>, Fault>>, OriginalTurnFailure> {
        if cx.should_yield() { return Ok(None); }
        self.take_funded(cx)
    }

    /// ♻️ Admits a reply during the caller's paid retirement turn.
    pub fn take_original_for_retirement(&mut self, cx: &mut StepContext<'_>) -> Result<Option<Result<Vec<u8>, Fault>>, OriginalTurnFailure> {
        if !cx.original_retirement_active() || cx.retirement_should_yield() { return Ok(None); }
        self.take_funded(cx)
    }

    /// 📏️ Quotes the shared reply owner allocated when the request is admitted.
    pub fn admission_capacity_bytes() -> usize {
        semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<Lock<Reply>>()
    }

    fn take_funded(&mut self, cx: &mut StepContext<'_>) -> Result<Option<Result<Vec<u8>, Fault>>, OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let bytes = size_of::<Option<Result<Vec<u8>, Fault>>>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(None); }
        let Some(source) = self.source.as_ref() else { return Ok(None) };
        let mut reply = source.try_lock().ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "retained host reply is currently borrowed"))?;
        if reply.result.is_none() { return Ok(None); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(reply.result.take())
    }

    /// 🪪️ Identifies the open whose remote ownership must be reconciled on abandonment.
    pub fn original_open_identity(&self) -> Option<OriginalOpenIdentity> { self.open }

    pub(super) fn issued_original_identity(&self) -> Option<OriginalOpenIdentity> { self.issued_original }

    pub fn is_disconnected(&self) -> bool { self.source.as_ref().is_none_or(|source| { let reply = source.lock(); reply.ended && reply.result.is_none() }) }

    pub fn is_pending(&self) -> bool { self.source.as_ref().is_some_and(|source| !source.lock().ended) }

    /// ⏰️ Replaces only a wake lease; no response body or actor-local handle escapes custody.
    pub fn register_wake(&self, wake: &Waker) -> bool {
        let Some(source) = self.source.as_ref() else { return false };
        let Some(mut reply) = source.try_lock() else { return false };
        if reply.ended { return false; }
        reply.wake = Some(wake.clone());
        true
    }

    pub fn close_demands(&self, maximum_body_bytes: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(close) = self.closing.as_ref() {
            if close.terminal_is_empty() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<Result<Vec<u8>, Fault>>>>(), depth: 1, ..Default::default() }); }
            return close.selected_demand(maximum_body_bytes);
        }
        let Some(source) = self.source.as_ref() else { return Ok(Default::default()) };
        let reply = source.try_lock().ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "retained host reply is currently borrowed"))?;
        if reply.result.is_some() { return Ok(RetirementDemand { copy_bytes: 2 * size_of::<ControlledRetirement<Result<Vec<u8>, Fault>>>() + size_of::<Option<Result<Vec<u8>, Fault>>>(), depth: 1, ..Default::default() }); }
        Ok(RetirementDemand { copy_bytes: size_of::<Option<Arc<Lock<Reply>>>>(), release_bytes: if Arc::strong_count(source) == 1 { semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<Lock<Reply>>() } else { 0 }, depth: 1, ..Default::default() })
    }

    /// ♻️ Keeps pending actor custody until completion, then retires every original body under the same caller.
    pub fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if self.closing.as_ref().is_some_and(|close| close.terminal_is_empty()) {
            let bytes = size_of::<Option<ControlledRetirement<Result<Vec<u8>, Fault>>>>();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.closing = None;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }));
        }
        if let Some(close) = self.closing.as_mut() { return match semio_framework_value::RetirementPollExit::resume(close.step(grant.maximum_copy_bytes, effect)) { Ok(step) => Ok(step), Err(semio_framework_value::RetirementPollExit::Pending(_)) => Ok(RetainedCloneStep::Progress(Default::default())), Err(semio_framework_value::RetirementPollExit::Failed(failure)) => Err(failure.into_value_error()) }; }
        let demand = self.close_demands(grant.maximum_copy_bytes)?;
        if grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let source = self.source.as_ref().unwrap();
        let mut reply = source.try_lock().ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "retained host reply is currently borrowed"))?;
        if let Some(result) = reply.result.take() {
            match ControlledRetirement::new(result) {
                Ok(close) => self.closing = Some(close),
                Err((error, original)) => { reply.result = Some(original); return Err(error); }
            }
        } else {
            if !reply.ended || Arc::strong_count(source) != 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            drop(reply);
            drop(self.source.take());
        }
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
    }

    pub fn terminal_is_empty(&self) -> bool { self.source.is_none() && self.closing.is_none() }
}

impl Drop for SharedRequestReceiver {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "retained host receiver requires original funded closure"); }
}
