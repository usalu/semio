//! 🎟️ Detached single-use publication confirmation model.
use std::sync::{Arc, Mutex, Weak};
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Resource { pub plugin: String, pub app: String, pub controller: String, pub component: [u8; 32], pub instance: u32, pub document: String, pub port: String, pub attachment: String, pub revision: [u8; 32], pub generation: u64, pub operation: u64 }
struct State { live: bool, current: Resource, next: u64, pending: Option<u64> }
pub struct Owner(Arc<Mutex<State>>);
pub struct Confirmation { state: Weak<Mutex<State>>, resource: Resource, nonce: u64 }
impl Owner {
    /// 🌱️ Mints one lifetime tied to its actor-owned resource.
    pub fn new(resource: Resource) -> Self { Self(Arc::new(Mutex::new(State { live: true, current: resource, next: 0, pending: None }))) }
    /// 🎟️ Issues one fresh confirmation for exactly the current actor resource.
    pub fn confirm(&self, resource: &Resource) -> Option<Confirmation> {
        let mut state = self.0.lock().ok()?;
        if !state.live || &state.current != resource || state.pending.is_some() { return None; }
        state.next = state.next.checked_add(1)?;
        let nonce = state.next; state.pending = Some(nonce);
        Some(Confirmation { state: Arc::downgrade(&self.0), resource: resource.clone(), nonce })
    }
    /// 🔁️ Invalidates outstanding confirmation as part of the serialized actor transition.
    pub fn advance(&self, resource: Resource) -> bool {
        let Ok(mut state) = self.0.lock() else { return false; };
        if !state.live || resource.generation <= state.current.generation { return false; }
        state.current = resource; state.pending = None; true
    }
}
impl Drop for Owner { fn drop(&mut self) { let mut s=self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);s.live=false;s.pending=None; } }
impl Confirmation {
    /// 🗃️ Consumes authority once while the exact actor resource remains current.
    pub fn consume<T>(self, requested: &Resource, publish: impl FnOnce() -> T) -> Option<T> {
        let owner=self.state.upgrade()?;let mut state=owner.lock().ok()?;
        if !state.live || state.pending != Some(self.nonce) || state.current != self.resource || requested != &self.resource { return None; }
        state.pending=None;Some(publish())
    }
}
impl Drop for Confirmation { fn drop(&mut self) { if let Some(owner)=self.state.upgrade() { if let Ok(mut state)=owner.lock() { if state.pending==Some(self.nonce) { state.pending=None; } } } } }
