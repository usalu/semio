//! 🪪️ Detached session-publication lease primitive; the mounted session must uniquely own it.
use std::sync::{Arc, Mutex, Weak};

pub struct PublicationOwner(Arc<Mutex<bool>>);
#[derive(Clone)]
pub struct PublicationLease(Weak<Mutex<bool>>);

impl PublicationOwner {
    /// 🌱️ Mints a fresh lifetime that cannot be confused with a reused instance number.
    pub fn new() -> Self { Self(Arc::new(Mutex::new(true))) }
    /// 🎫️ Borrows publication authority without extending the mounted lifetime.
    pub fn lease(&self) -> PublicationLease { PublicationLease(Arc::downgrade(&self.0)) }
}

impl Drop for PublicationOwner {
    fn drop(&mut self) {
        let mut live = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        *live = false;
    }
}

impl PublicationLease {
    /// 🗃️ Serializes the final synchronous publication against owner close.
    pub fn publish<T>(&self, publish: impl FnOnce() -> T) -> Option<T> {
        let owner = self.0.upgrade()?;
        let live = owner.lock().ok()?;
        if !*live { return None; }
        Some(publish())
    }
}
