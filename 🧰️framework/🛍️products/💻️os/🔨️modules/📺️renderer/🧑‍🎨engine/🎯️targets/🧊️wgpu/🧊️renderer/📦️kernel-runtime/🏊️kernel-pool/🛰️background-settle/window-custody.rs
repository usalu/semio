use std::sync::{Arc, Mutex, Weak, atomic::{AtomicBool, AtomicU64, Ordering}};

const MAXIMUM_WINDOWS: usize = 1024;

#[path = "window-funded.rs"]
mod funded;
pub use funded::FundedWindowScope;
use funded::{FundedScopeRegistry, FundedWindow};

struct IssuedWindow {
    live: AtomicBool,
    plugin: String,
    instance: u32,
    app: String,
    id: String,
}

struct WindowIdentity<'a> {
    live: &'a AtomicBool,
    plugin: &'a str,
    app: &'a str,
    id: &'a str,
    instance: u32,
}

impl IssuedWindow {
    fn identity(&self) -> WindowIdentity<'_> {
        WindowIdentity { live:&self.live, plugin:&self.plugin, app:&self.app, id:&self.id, instance:self.instance }
    }
}

/// 🪟️ Revokes every outstanding witness when its mounted owner changes.
pub struct WindowRegistry {
    issued: Mutex<Vec<Weak<IssuedWindow>>>,
    funded: Mutex<FundedScopeRegistry>,
    identity: u64,
}

impl Default for WindowRegistry {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let identity = NEXT.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .expect("native window registry identities are never reused");
        Self { issued: Mutex::default(), funded:Mutex::default(), identity }
    }
}

impl WindowRegistry {
    /// 🔎️ Tests the identity limits shared by borrowed validation and issuance.
    pub fn accepts_identity(plugin: &str, instance: u32, app: &str, window: &str) -> bool {
        !plugin.is_empty() && instance != 0 && !app.is_empty() && !window.is_empty() && window.len() <= 256
    }

    /// 🎫️ Lends a bounded witness after the Shell has checked the window owner.
    pub fn issue(&self, plugin: &str, instance: u32, app: &str, window: &str) -> Option<WindowWitness> {
        if !Self::accepts_identity(plugin, instance, app, window) { return None; }
        let mut issued = self.issued.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        issued.retain(|entry| entry.strong_count() != 0);
        if issued.len() >= MAXIMUM_WINDOWS { return None; }
        let window = Arc::new(IssuedWindow {
            live: AtomicBool::new(true), plugin: plugin.to_owned(), instance,
            app: app.to_owned(), id: window.to_owned(),
        });
        issued.push(Arc::downgrade(&window));
        Some(WindowWitness { window: WindowBacking::Ordinary(window), document: None })
    }

    fn revoke_matching(&self, matches: impl Fn(WindowIdentity<'_>) -> bool) {
        let mut issued = self.issued.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        issued.retain(|entry| {
            let Some(window) = entry.upgrade() else { return false };
            if matches(window.identity()) {
                window.live.store(false, Ordering::Release);
                false
            } else {
                true
            }
        });
        drop(issued);
        self.funded.lock().unwrap_or_else(std::sync::PoisonError::into_inner).revoke_matching(matches);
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

impl Drop for WindowRegistry {
    fn drop(&mut self) { self.revoke(); }
}

#[derive(Clone)]
enum WindowBacking {
    Ordinary(Arc<IssuedWindow>),
    Funded(Arc<FundedWindow>),
}

impl WindowBacking {
    fn identity(&self) -> WindowIdentity<'_> {
        match self { Self::Ordinary(window) => window.identity(), Self::Funded(window) => window.identity() }
    }

    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Ordinary(left), Self::Ordinary(right)) => Arc::ptr_eq(left,right),
            (Self::Funded(left), Self::Funded(right)) => Arc::ptr_eq(left,right),
            _ => false,
        }
    }
}

/// 🪪️ A revocable instance and window scope issued by its original Shell registry.
#[derive(Clone)]
pub struct WindowWitness {
    window: WindowBacking,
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
        if !matches!(&self.window, WindowBacking::Ordinary(_)) || self.document.is_some() || !self.is_live() || generation == 0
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
    pub fn is_live(&self) -> bool { self.window.identity().live.load(Ordering::Acquire) }

    /// 🎫️ Recognizes only a live alias of the same originally issued window scope.
    pub fn same_live_scope(&self, other: &Self) -> bool {
        self.window.same(&other.window) && self.is_live()
    }

    /// 🧷️ Checks whether another retained witness keeps each issued allocation alive during retirement.
    pub fn shares_issued_backing(&self, other: &Self) -> bool {
        self.window.same(&other.window) && match (&self.document, &other.document) {
            (Some(document), Some(other)) => Arc::ptr_eq(document, other),
            (None, None) => true,
            _ => false,
        }
    }

    /// 🎯️ Checks that this scope was issued for the exact instance.
    pub(crate) fn is_receiver(&self, instance: u32) -> bool { self.window.identity().instance == instance && self.is_live() }

    /// 🔎️ Rechecks the exact instance and window under the original registry.
    pub fn matches_program(&self, plugin: &str, instance: u32, app: &str) -> bool {
        let identity = self.window.identity();
        identity.plugin == plugin && identity.instance == instance && identity.app == app && identity.live.load(Ordering::Acquire)
    }

    /// 🔎️ Rechecks the exact program and window under the original registry.
    pub fn matches(&self, plugin: &str, instance: u32, app: &str, window: &str) -> bool { self.matches_program(plugin, instance, app) && self.window.identity().id == window }
}

#[cfg(test)]
#[path = "window-tests.rs"]
mod tests;
