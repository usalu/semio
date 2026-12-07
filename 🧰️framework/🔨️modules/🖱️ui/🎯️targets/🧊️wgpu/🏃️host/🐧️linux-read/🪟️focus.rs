//! 🪟️ Per-window X11 focus authority with revocable read-only leases.
use std::num::NonZeroU32;
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};

static NEXT_GENERATION: AtomicU64 = AtomicU64::new(1);

struct Shared { window: NonZeroU32, generation: AtomicU64 }

/// 🪪️ A lease for one exact X11 window and one focus acquisition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct X11FocusLease { window: NonZeroU32, generation: u64 }
impl X11FocusLease {
    /// 🪟️ Returns the window ID from the owning winit surface.
    pub fn window(self) -> u32 { self.window.get() }
    /// 🔢️ Returns the unique focus acquisition generation.
    pub fn generation(self) -> u64 { self.generation }
}

/// 👁️ A read-only view which becomes invalid when the window owner revokes focus.
#[derive(Clone)]
pub struct X11FocusReader { shared: Arc<Shared> }
impl X11FocusReader {
    /// 🪪️ Borrows the current lease only while its originating window is focused.
    pub fn lease(&self) -> Option<X11FocusLease> {
        let generation = self.shared.generation.load(Ordering::Acquire);
        (generation != 0).then_some(X11FocusLease { window: self.shared.window, generation })
    }
    /// ✅️ Checks that this reader's window still owns the same focus acquisition.
    pub fn matches(&self, lease: X11FocusLease) -> bool { self.lease() == Some(lease) }
}

/// 🪟️ The real window owner alone updates focus; dropping it revokes all readers.
pub struct X11FocusOwner { shared: Arc<Shared> }
impl X11FocusOwner {
    /// 🌱️ Creates a revoked authority for a nonzero X11 window ID.
    pub fn new(window: u32) -> Option<Self> {
        Some(Self { shared: Arc::new(Shared { window: NonZeroU32::new(window)?, generation: AtomicU64::new(0) }) })
    }
    /// 👁️ Creates a read-only observer for this exact owner, not a process-wide registry.
    pub fn reader(&self) -> X11FocusReader { X11FocusReader { shared: Arc::clone(&self.shared) } }
    /// 🎯️ Records one actual focus transition; generation exhaustion fails closed.
    pub fn set_focused(&mut self, focused: bool) {
        let generation = if focused {
            let mut current = NEXT_GENERATION.load(Ordering::Acquire);
            loop {
                let Some(next) = current.checked_add(1) else { break 0 };
                match NEXT_GENERATION.compare_exchange_weak(current, next, Ordering::AcqRel, Ordering::Acquire) {
                    Ok(_) => break current,
                    Err(observed) => current = observed,
                }
            }
        } else { 0 };
        self.shared.generation.store(generation, Ordering::Release);
    }
    /// 🛑️ Revokes current focus before the window is retired.
    pub fn revoke(&mut self) { self.shared.generation.store(0, Ordering::Release); }
}
impl Drop for X11FocusOwner { fn drop(&mut self) { self.revoke(); } }

#[cfg(test)]
#[path = "🧪️tests/🪟️focus.rs"]
mod tests;
