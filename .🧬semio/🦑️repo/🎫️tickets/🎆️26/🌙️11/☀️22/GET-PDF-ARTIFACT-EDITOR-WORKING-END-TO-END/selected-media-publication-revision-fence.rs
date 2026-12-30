//! 🧬️ Detached publication fence candidate; all authoritative changes must cross this owner.
use std::sync::{Arc, Mutex, Weak};
#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp { revision: [u8; 32], generation: u64 }
struct State { live: bool, stamp: Stamp }
pub struct PublicationOwner(Arc<Mutex<State>>);
#[derive(Clone)]
pub struct PublicationLease { state: Weak<Mutex<State>>, stamp: Stamp }

impl PublicationOwner {
    /// 🌱️ Mints a unique mounted lifetime at the authoritative revision and generation.
    pub fn new(revision: [u8; 32], generation: u64) -> Self { Self(Arc::new(Mutex::new(State { live: true, stamp: Stamp { revision, generation } }))) }
    /// 🎫️ Captures the current complete content identity without extending owner life.
    pub fn lease(&self) -> Option<PublicationLease> {
        let state = self.0.lock().ok()?;
        state.live.then(|| PublicationLease { state: Arc::downgrade(&self.0), stamp: state.stamp })
    }
    /// 🔁️ Serializes a committed generation change with the final publication.
    pub fn advance(&self, revision: [u8; 32], generation: u64) -> bool {
        let Ok(mut state) = self.0.lock() else { return false; };
        if !state.live || generation <= state.stamp.generation { return false; }
        state.stamp = Stamp { revision, generation };
        true
    }
}
impl Drop for PublicationOwner {
    fn drop(&mut self) { self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).live = false; }
}
impl PublicationLease {
    /// 🗃️ Publishes synchronously only at the captured live revision and generation.
    pub fn publish<T>(&self, publish: impl FnOnce() -> T) -> Option<T> {
        let owner = self.state.upgrade()?;
        let state = owner.lock().ok()?;
        if !state.live || state.stamp != self.stamp { return None; }
        Some(publish())
    }
}
