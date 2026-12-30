use std::sync::{Arc, Mutex, Weak, atomic::{AtomicBool, Ordering}};

const MAXIMUM_WINDOWS: usize = 1024;

/// 🪟️ Revokes every outstanding witness when its mounted owner changes.
#[derive(Default)]
pub struct WindowRegistry { issued: Mutex<Vec<(u32, String, Weak<AtomicBool>)>> }

impl WindowRegistry {
    /// 🎫️ Lends a bounded witness after the Shell has checked the window owner.
    pub fn issue(&self, instance: u32, window: &str) -> Option<WindowWitness> {
        if instance == 0 || window.is_empty() || window.len() > 256 { return None; }
        let mut issued = self.issued.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        issued.retain(|(_, _, entry)| entry.strong_count() != 0);
        if issued.len() >= MAXIMUM_WINDOWS { return None; }
        let live = Arc::new(AtomicBool::new(true));
        issued.push((instance, window.to_owned(), Arc::downgrade(&live)));
        Some(WindowWitness { live, instance, window: window.to_owned() })
    }

    /// 🛑️ Revokes all previous windows before a session or window replacement.
    pub fn revoke(&self) {
        let mut issued = self.issued.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        for (_, _, entry) in issued.drain(..) { if let Some(live) = entry.upgrade() { live.store(false, Ordering::Release); } }
    }

    /// 🛑️ Revokes scopes issued to one displaced app instance.
    pub fn revoke_instance(&self, instance: u32) {
        let mut issued = self.issued.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        issued.retain(|(owner, _, entry)| {
            if *owner == instance { if let Some(live) = entry.upgrade() { live.store(false, Ordering::Release); } false } else { entry.strong_count() != 0 }
        });
    }

    /// 🛑️ Revokes scopes issued to one retired logical window.
    pub fn revoke_window(&self, window: &str) {
        let mut issued = self.issued.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        issued.retain(|(_, owned, entry)| {
            if owned == window { if let Some(live) = entry.upgrade() { live.store(false, Ordering::Release); } false } else { entry.strong_count() != 0 }
        });
    }
}

impl Drop for WindowRegistry { fn drop(&mut self) { self.revoke(); } }

/// 🪪️ A revocable instance and window scope issued by its original Shell registry.
#[derive(Clone)]
pub struct WindowWitness { live: Arc<AtomicBool>, instance: u32, window: String }

impl WindowWitness {
    /// 🔎️ Rechecks that the original mounted window remains live.
    pub fn is_live(&self) -> bool { self.live.load(Ordering::Acquire) }

    /// 🎯️ Checks that this scope was issued for the exact instance.
    pub fn is_instance(&self, instance: u32) -> bool { self.instance == instance && self.is_live() }

    /// 🔎️ Rechecks the exact instance and window under the original registry.
    pub fn matches(&self, instance: u32, window: &str) -> bool { self.instance == instance && self.window == window && self.live.load(Ordering::Acquire) }
}

#[cfg(test)]
#[path = "window-tests.rs"]
mod tests;
