//! 🔌️ Dispatches the retirement checks of native storage to the bound backend.

use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

/// 🔌️ Strategy of the native storage retirement checks. The storage core and the creator claim dispatch through it, so neither depends on a backend and each backend depends on both.
pub trait Backend: Send + Sync {
    fn require_successful_child_retirement(&self, custody: &dyn Any, cleanup: &dyn Any, enrollment: &dyn Any, request: &dyn Any) -> Result<(), String>;
    fn require_failed_birth_retirement(&self, owner: &dyn Any, enrollment: &dyn Any, request: &dyn Any) -> Result<(), String>;
    fn require_recovered_claim(&self, custody: &dyn Any, cleanup: &dyn Any, enrollment: &dyn Any, request: &dyn Any, claim: Option<&dyn Any>, removed: bool) -> Result<(), String>;
    fn require_removed_birth_claim(&self, owner: &dyn Any, enrollment: &dyn Any, claim: &dyn Any, request: &dyn Any) -> Result<(), String>;
}

/// 🏷️ Which backend binds: the persistent one when the selected storage backend is a kernel-mounted image.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Kind { Persistent, Fixed }

/// 🔗️ The bound backends of one process.
#[derive(Default)]
pub struct Bindings { bound: HashMap<Kind, Arc<dyn Backend>> }

impl Bindings {
    /// 🔗️ Binds one backend's checks.
    pub fn bind(&mut self, kind: Kind, backend: Arc<dyn Backend>) { self.bound.insert(kind, backend); }

    /// 🪪️ The backend of this platform; an unbound backend is a wiring fault.
    pub fn current(&self, mounted_volume: bool) -> Result<Arc<dyn Backend>, String> {
        let kind = if mounted_volume { Kind::Persistent } else { Kind::Fixed };
        self.bound.get(&kind).cloned().ok_or_else(|| format!("Native storage retirement backend is unbound: {}", if mounted_volume { "persistent" } else { "fixed" }))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
