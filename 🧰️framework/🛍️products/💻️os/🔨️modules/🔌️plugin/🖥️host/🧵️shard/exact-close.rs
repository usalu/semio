//! 🎟️ Bounded native shard close completion custody.
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use semio_framework_actor::ActorId;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CloseKey { actor: ActorId, registration: u64, generation: u64 }
#[derive(Clone, Copy)]
enum State { Empty, Reserved(CloseKey), Sealed(CloseKey), Admitted(CloseKey), Running(CloseKey), Complete(CloseKey) }
struct Slot { state: State, waiter: Option<Waker> }
/// 📦 One preallocated close slot bound to a single native shard executor.
#[derive(Clone)]
pub struct ExactCloseLane { state: Arc<Mutex<Slot>> }
/// 🎫 The original owner of one reserved close completion.
#[must_use]
pub struct ExactCloseReservation { state: Arc<Mutex<Slot>>, key: CloseKey, active: bool }
/// ✅ Proof that the bound shard finished dropping the exact guest allocation.
#[derive(Debug, PartialEq, Eq)]
pub struct ExactCloseReceipt { key: CloseKey }
impl ExactCloseReceipt {
    pub fn actor(&self) -> ActorId { self.key.actor }
    pub fn registration(&self) -> u64 { self.key.registration }
    pub fn close_generation(&self) -> u64 { self.key.generation }
}
impl ExactCloseLane {
    pub fn new() -> Self { Self { state: Arc::new(Mutex::new(Slot { state: State::Empty, waiter: None })) } }
    #[cfg(any(test, feature = "testkit"))]
    pub fn reserve(&self, actor: ActorId, registration: u64, generation: u64) -> Option<ExactCloseReservation> {
        if registration == 0 || generation == 0 { return None; }
        let mut state = self.state.try_lock().ok()?;
        if !matches!(state.state, State::Empty) { return None; }
        let key = CloseKey { actor, registration, generation };
        state.state = State::Reserved(key);
        Some(ExactCloseReservation { state: Arc::clone(&self.state), key, active: true })
    }
    /// 🧭 Checks that the reservation was issued by this exact executor lane.
    pub fn owns(&self, reservation: &ExactCloseReservation) -> bool { Arc::ptr_eq(&self.state, &reservation.state) }
    /// ↩️ Releases a sealed reservation only through its originating executor lane.
    pub fn settle_refused(&self, reservation: &mut ExactCloseReservation) -> bool {
        if !self.owns(reservation) || !reservation.active { return false; }
        let Ok(mut state) = self.state.try_lock() else { return false };
        if !matches!(state.state, State::Sealed(key) if key == reservation.key) { return false; }
        state.state = State::Empty;
        let waiter = state.waiter.take();
        reservation.active = false;
        drop(state);
        drop(waiter);
        true
    }
    pub(crate) fn matches(&self, actor: ActorId, registration: u64, generation: u64) -> bool {
        self.state.lock().is_ok_and(|state| matches!(state.state, State::Sealed(key) if key == (CloseKey { actor, registration, generation })))
    }
    pub(crate) fn admit(&self, actor: ActorId, registration: u64, generation: u64) -> bool {
        let Ok(mut state) = self.state.lock() else { return false };
        let key = CloseKey { actor, registration, generation };
        if !matches!(state.state, State::Sealed(current) if current == key) { return false; }
        state.state = State::Admitted(key);
        true
    }
    pub(crate) fn start(&self, actor: ActorId, registration: u64, generation: u64) -> bool {
        let Ok(mut state) = self.state.lock() else { return false };
        let key = CloseKey { actor, registration, generation };
        if !matches!(state.state, State::Admitted(current) if current == key) { return false; }
        state.state = State::Running(key);
        true
    }
    pub(crate) fn complete(&self, actor: ActorId, registration: u64, generation: u64) -> bool {
        let Ok(mut state) = self.state.lock() else { return false };
        let key = CloseKey { actor, registration, generation };
        if !matches!(state.state, State::Running(current) if current == key) { return false; }
        state.state = State::Complete(key);
        let waiter = state.waiter.take();
        drop(state);
        if let Some(waiter) = waiter { waiter.wake(); }
        true
    }
}
impl ExactCloseReservation {
    pub fn is_active(&self) -> bool { self.active }
    pub fn actor(&self) -> ActorId { self.key.actor }
    pub fn registration(&self) -> u64 { self.key.registration }
    pub fn close_generation(&self) -> u64 { self.key.generation }
    /// 🔒 Makes the reservation non-cancellable before submitting its frame.
    pub fn seal(&mut self) -> bool {
        if !self.active { return false; }
        let Ok(mut state) = self.state.try_lock() else { return false };
        if !matches!(state.state, State::Reserved(key) if key == self.key) { return false; }
        state.state = State::Sealed(self.key);
        true
    }
    /// ↩️ Releases an unused reservation without disturbing an active close.
    pub fn try_cancel(&mut self) -> bool {
        if !self.active { return false; }
        let Ok(mut state) = self.state.try_lock() else { return false };
        if !matches!(state.state, State::Reserved(key) if key == self.key) { return false; }
        state.state = State::Empty;
        let waiter = state.waiter.take();
        self.active = false;
        drop(state);
        drop(waiter);
        true
    }
    /// 🔔 Polls the exact result and registers one replaceable completion wake.
    pub fn poll(&mut self, cx: &mut Context<'_>) -> Poll<Option<ExactCloseReceipt>> {
        if !self.active { return Poll::Ready(None); }
        let incoming = cx.waker().clone();
        let Ok(mut state) = self.state.lock() else { return Poll::Ready(None) };
        if matches!(state.state, State::Complete(key) if key == self.key) {
            state.state = State::Empty;
            let previous = state.waiter.take();
            self.active = false;
            drop(state);
            drop(previous);
            return Poll::Ready(Some(ExactCloseReceipt { key: self.key }));
        }
        let previous = state.waiter.replace(incoming);
        drop(state);
        drop(previous);
        Poll::Pending
    }
    /// 🔎 Takes only this reservation’s completed result, without waiting.
    pub fn try_take(&mut self) -> Option<ExactCloseReceipt> {
        if !self.active { return None; }
        let mut state = self.state.try_lock().ok()?;
        if !matches!(state.state, State::Complete(key) if key == self.key) { return None; }
        state.state = State::Empty;
        self.active = false;
        Some(ExactCloseReceipt { key: self.key })
    }
}

impl Drop for ExactCloseReservation {
    fn drop(&mut self) {
        if !self.active { return; }
        let waiter = self.state.lock().ok().and_then(|mut state| state.waiter.take());
        drop(waiter);
    }
}
