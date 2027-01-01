use std::sync::{Arc, Mutex, Weak, atomic::{AtomicBool, Ordering}};

const MAXIMUM_WINDOWS: usize = 1024;

struct IssuedWindow {
    live: AtomicBool,
    plugin: String,
    instance: u32,
    app: String,
    id: String,
}

/// 🪟️ Revokes every outstanding witness when its mounted owner changes.
#[derive(Default)]
pub struct WindowRegistry { issued: Mutex<Vec<Weak<IssuedWindow>>> }

impl WindowRegistry {
    /// 🎫️ Lends a bounded witness after the Shell has checked the window owner.
    pub fn issue(&self, plugin: &str, instance: u32, app: &str, window: &str) -> Option<WindowWitness> {
        if plugin.is_empty() || app.is_empty() || instance == 0 || window.is_empty() || window.len() > 256 { return None; }
        let mut issued = self.issued.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        issued.retain(|entry| entry.strong_count() != 0);
        if issued.len() >= MAXIMUM_WINDOWS { return None; }
        let window = Arc::new(IssuedWindow {
            live: AtomicBool::new(true), plugin: plugin.to_owned(), instance,
            app: app.to_owned(), id: window.to_owned(),
        });
        issued.push(Arc::downgrade(&window));
        Some(WindowWitness { window, document: None })
    }

    fn revoke_matching(&self, matches: impl Fn(&IssuedWindow) -> bool) {
        let mut issued = self.issued.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        issued.retain(|entry| {
            let Some(window) = entry.upgrade() else { return false };
            if matches(&window) {
                window.live.store(false, Ordering::Release);
                false
            } else {
                true
            }
        });
    }

    /// 🛑️ Revokes all previous windows before a session or window replacement.
    pub fn revoke(&self) { self.revoke_matching(|_| true); }

    /// 🛑️ Revokes scopes issued to one displaced app instance.
    pub fn revoke_program(&self, plugin: &str, instance: u32, app: &str) {
        self.revoke_matching(|window| window.plugin == plugin && window.instance == instance && window.app == app);
    }

    /// 🛑️ Revokes scopes issued to one retired logical window.
    pub fn revoke_window(&self, id: &str) { self.revoke_matching(|window| window.id == id); }
}

impl Drop for WindowRegistry { fn drop(&mut self) { self.revoke(); } }

/// 🪪️ A revocable instance and window scope issued by its original Shell registry.
#[derive(Clone)]
pub struct WindowWitness {
    window: Arc<IssuedWindow>,
    document: Option<Arc<WindowDocument>>,
}

struct WindowDocument {
    generation: u64,
    actor: String,
    key: String,
}

impl WindowWitness {
    /// 📌️ Captures the live document binding before the mounted command runs.
    pub fn with_document(mut self, generation: u64, actor: &str, key: &str) -> Option<Self> {
        if self.document.is_some() || !self.is_live() || generation == 0
            || [actor, key].iter().any(|text| text.is_empty() || text.len() > 512) {
            return None;
        }
        self.document = Some(Arc::new(WindowDocument { generation, actor: actor.to_owned(), key: key.to_owned() }));
        Some(self)
    }

    /// 📄️ Requires the document binding captured by this exact live window.
    pub fn matches_document(&self, generation: u64, actor: &str, key: &str) -> bool {
        self.is_live() && self.document.as_ref().is_some_and(|document| {
            document.generation == generation && document.actor == actor && document.key == key
        })
    }

    /// 🔎️ Rechecks that the original mounted window remains live.
    pub fn is_live(&self) -> bool { self.window.live.load(Ordering::Acquire) }

    /// 🎯️ Checks that this scope was issued for the exact instance.
    pub(crate) fn is_receiver(&self, instance: u32) -> bool { self.window.instance == instance && self.is_live() }

    /// 🔎️ Rechecks the exact instance and window under the original registry.
    pub fn matches_program(&self, plugin: &str, instance: u32, app: &str) -> bool { self.window.plugin == plugin && self.window.instance == instance && self.window.app == app && self.is_live() }

    /// 🔎️ Rechecks the exact program and window under the original registry.
    pub fn matches(&self, plugin: &str, instance: u32, app: &str, window: &str) -> bool { self.matches_program(plugin, instance, app) && self.window.id == window }
}

#[cfg(test)]
#[path = "window-tests.rs"]
mod tests;
