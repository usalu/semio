//! 🔐️ Keeps one growth acquire in the broker's custody when the session explicitly owns the handoff.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_millis(20);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Attached,
    Deferred,
    Taken,
    Closed,
}

struct State<T, E> {
    phase: Phase,
    answer: Option<Result<T, E>>,
    driver_open: bool,
}

struct Slot<K, T, E> {
    key: K,
    deadline: Instant,
    gone: Arc<AtomicBool>,
    stopped: Arc<AtomicBool>,
    state: Mutex<State<T, E>>,
    changed: Condvar,
}

impl<K, T, E> Slot<K, T, E> {
    fn lock(&self) -> MutexGuard<'_, State<T, E>> {
        self.state.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn live(&self, phase: Phase) -> bool {
        matches!(phase, Phase::Attached | Phase::Deferred) && Instant::now() < self.deadline && !self.stopped.load(Ordering::Acquire) && (phase != Phase::Attached || !self.gone.load(Ordering::Acquire))
    }

    fn close(&self, phase: Option<Phase>) {
        let mut state = self.lock();
        if matches!(state.phase, Phase::Attached | Phase::Deferred) && phase.is_none_or(|phase| state.phase == phase) {
            state.phase = Phase::Closed;
            self.changed.notify_all();
        }
    }

    fn status(&self, phase: Phase, wait: Duration) -> Status {
        let started = Instant::now();
        let mut state = self.lock();
        loop {
            if state.phase != phase || !self.live(phase) {
                return Status::Closed;
            }
            if state.answer.is_some() {
                return Status::Ready;
            }
            let remaining = wait.saturating_sub(started.elapsed());
            if remaining.is_zero() {
                return Status::Pending;
            }
            state = self.changed.wait_timeout(state, POLL.min(remaining)).unwrap_or_else(|error| error.into_inner()).0;
        }
    }

    fn take(&self, phase: Phase) -> Claim<T, E> {
        let mut state = self.lock();
        if state.phase != phase || !self.live(phase) {
            return Claim::Closed;
        }
        let Some(answer) = state.answer.take() else {
            return Claim::Pending;
        };
        state.phase = Phase::Taken;
        self.changed.notify_all();
        Claim::Answer(answer)
    }
}

struct Driver<'a, K, T, E>(&'a Slot<K, T, E>);

impl<K, T, E> Drop for Driver<'_, K, T, E> {
    fn drop(&mut self) {
        self.0.lock().driver_open = false;
        self.0.changed.notify_all();
    }
}

/// ⏳ A bounded observation that leaves the answer in its current custodian.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Pending,
    Ready,
    Closed,
}

/// 🎟️ The single claim on a growth result.
pub enum Claim<T, E> {
    Pending,
    Answer(Result<T, E>),
    Closed,
    WrongOwner,
    WrongUnit,
}

/// 🔑 One broker-owned slot. Its capability is the in-process owner instance.
pub struct Owner<K, T, E> {
    current: Mutex<Option<Arc<Slot<K, T, E>>>>,
    stopped: Arc<AtomicBool>,
}

impl<K, T, E> Owner<K, T, E> {
    pub fn new(stopped: Arc<AtomicBool>) -> Self {
        Self { current: Mutex::new(None), stopped }
    }

    fn current(&self) -> MutexGuard<'_, Option<Arc<Slot<K, T, E>>>> {
        self.current.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn owns(&self, slot: &Arc<Slot<K, T, E>>) -> bool {
        self.current().as_ref().is_some_and(|current| Arc::ptr_eq(current, slot))
    }

    /// 🛑 Closes a pending or ready booking, even if a borrowed token still exists.
    pub fn cancel(&self) {
        if let Some(slot) = self.current().as_ref() {
            slot.close(None);
        }
    }

    /// 🔁 The broker explicitly adopts a still-connected attempt before its wrapper leaves.
    pub fn handoff(&self, attached: &Attached<K, T, E>) -> Option<Deferred<K, T, E>> {
        let slot = &attached.slot;
        if !self.owns(slot) {
            return None;
        }
        let mut state = slot.lock();
        if state.phase != Phase::Attached || !slot.live(Phase::Attached) {
            return None;
        }
        state.phase = Phase::Deferred;
        slot.changed.notify_all();
        Some(Deferred { slot: slot.clone() })
    }

    /// 🔗 Transfers only the acquisition already attached to this exact unit.
    pub fn handoff_matching(&self, attached: &Attached<K, T, E>, expected: &K) -> Option<Deferred<K, T, E>>
    where
        K: Eq,
    {
        if &attached.slot.key != expected {
            return None;
        }
        self.handoff(attached)
    }

    /// 🎯 Claims the already started acquisition for the original unit only.
    pub fn claim(&self, deferred: &Deferred<K, T, E>, expected: &K) -> Claim<T, E>
    where
        K: Eq,
    {
        if !self.owns(&deferred.slot) {
            return Claim::WrongOwner;
        }
        if &deferred.slot.key != expected {
            return Claim::WrongUnit;
        }
        deferred.slot.take(Phase::Deferred)
    }
}

impl<K, T, E> Owner<K, T, E>
where
    K: Send + 'static,
    T: Send + 'static,
    E: Send + 'static,
{
    /// 🌱 Starts one acquire. Its result must release its booking on drop.
    pub fn start(&self, key: K, wait: Duration, gone: Arc<AtomicBool>, acquire: impl FnOnce(Arc<dyn Fn() -> bool + Send + Sync>) -> Result<T, E> + Send + 'static) -> Option<Attached<K, T, E>>
    where
        K: Sync,
    {
        self.start_guarded(key, wait, gone, Arc::new(|| true), acquire)
    }

    /// 🔏 Rechecks the booking's owner independently of the connection throughout acquisition and custody.
    pub fn start_guarded(
        &self,
        key: K,
        wait: Duration,
        gone: Arc<AtomicBool>,
        current_owner: Arc<dyn Fn() -> bool + Send + Sync>,
        acquire: impl FnOnce(Arc<dyn Fn() -> bool + Send + Sync>) -> Result<T, E> + Send + 'static,
    ) -> Option<Attached<K, T, E>>
    where
        K: Sync,
    {
        let deadline = Instant::now().checked_add(wait)?;
        let slot = Arc::new(Slot { key, deadline, gone, stopped: self.stopped.clone(), state: Mutex::new(State { phase: Phase::Attached, answer: None, driver_open: true }), changed: Condvar::new() });
        let mut current = self.current();
        if !slot.live(Phase::Attached)
            || current.as_ref().is_some_and(|existing| {
                let state = existing.lock();
                state.driver_open || matches!(state.phase, Phase::Attached | Phase::Deferred)
            })
        {
            return None;
        }
        let worker = slot.clone();
        let drive = move || {
            let _driver = Driver(&worker);
            let watch = worker.clone();
            let check = current_owner.clone();
            let cancelled = Arc::new(move || {
                let phase = watch.lock().phase;
                !watch.live(phase) || !check()
            });
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| acquire(cancelled)));
            let Ok(result) = result else {
                worker.close(None);
                return;
            };
            let mut state = worker.lock();
            if !worker.live(state.phase) {
                drop(state);
                worker.close(None);
                return;
            }
            state.answer = Some(result);
            worker.changed.notify_all();
            while worker.live(state.phase) {
                drop(state);
                let current = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| current_owner())).unwrap_or(false);
                state = worker.lock();
                if !current || !worker.live(state.phase) {
                    break;
                }
                state = worker.changed.wait_timeout(state, POLL).unwrap_or_else(|error| error.into_inner()).0;
            }
            let abandoned = state.answer.take();
            drop(state);
            worker.close(None);
            drop(abandoned);
        };
        std::thread::Builder::new().name("cargo-growth-owner".into()).spawn(drive).ok()?;
        *current = Some(slot.clone());
        Some(Attached { slot })
    }
}

impl<K, T, E> Drop for Owner<K, T, E> {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// 🔌 A wrapper's original connection. Leaving it cancels any untransferred acquisition.
pub struct Attached<K, T, E> {
    slot: Arc<Slot<K, T, E>>,
}

impl<K, T, E> Attached<K, T, E> {
    pub fn wait_ready(&self, wait: Duration) -> Status {
        self.slot.status(Phase::Attached, wait)
    }
    pub fn claim(&self) -> Claim<T, E> {
        self.slot.take(Phase::Attached)
    }
}

impl<K, T, E> Drop for Attached<K, T, E> {
    fn drop(&mut self) {
        self.slot.close(Some(Phase::Attached));
    }
}

/// 🧷 The explicitly adopted booking. Dropping this token withdraws the pending request.
pub struct Deferred<K, T, E> {
    slot: Arc<Slot<K, T, E>>,
}

impl<K, T, E> Deferred<K, T, E> {
    pub fn matches(&self, key: &K) -> bool
    where
        K: Eq,
    {
        &self.slot.key == key
    }

    /// 🛑 Withdraws this handoff without acquiring or releasing the handle twice.
    pub fn cancellation(&self) -> impl Fn() + Send + Sync + 'static
    where
        K: Send + Sync + 'static,
        T: Send + 'static,
        E: Send + 'static,
    {
        let slot = Arc::downgrade(&self.slot);
        move || {
            if let Some(slot) = slot.upgrade() {
                slot.close(Some(Phase::Deferred));
            }
        }
    }

    pub fn wait_ready(&self, wait: Duration) -> Status {
        self.slot.status(Phase::Deferred, wait)
    }
}

impl<K, T, E> Drop for Deferred<K, T, E> {
    fn drop(&mut self) {
        self.slot.close(Some(Phase::Deferred));
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
