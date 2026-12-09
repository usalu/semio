//! 🔌️ The native storage port contracts: the enforcing port that owns platform enforcement, identity revalidation and complete physical retirement, its privately captured cleanup port, and the detached journal observation. Types and traits only, so platform adapters (mounted image, directory partition) and their scripted test doubles depend on this leaf and never on the storage index.
//! @see ../📜️journal/🦀️.rs

use semio_framework_native_storage_journal::{Allocation, State};

/// 🎛️ The caller authority every storage operation preserves: cancellation, the remaining deadline and awaited progress.
pub trait Control {
    fn check(&self) -> Result<(), String>;
    fn remaining_milliseconds(&self) -> Option<u64>;
    fn publish(&self, resource: &str, exclusive: bool, elapsed_milliseconds: u64);
}

/// 🗜️ A real enforcing backing and its complete bounded host allocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backing { pub identity: String, pub root: String, pub maximum_physical_bytes: u64 }

/// 💾️ One fixed managed allocation envelope; its lease directory fixes the sole queue catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy { pub root: String, pub lease_directory: String, pub capacity_bytes: u64, pub maximum_workspace_bytes: u64, pub maximum_artifact_bytes: u64 }

/// 📏️ The kind of a measurement taken against the enforcing backing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure { Reserve, Commit, Recheck }

/// 🛟️ What a captured cleanup port may do while its operation holds.
pub trait CleanupAccess {
    fn backing(&self) -> &Backing;
    fn recheck(&self) -> Result<(), String>;
    fn sync_metadata(&self, directory: &str) -> Result<(), String>;
}

/// 🛟️ Exists only when privately captured from the original enforcing port before its body ends.
pub trait CleanupPort {
    fn with_operation(&self, body: &mut dyn FnMut(&dyn CleanupAccess) -> Result<(), String>) -> Result<(), String>;
    fn close(&self) -> Result<(), String>;
}

/// 💻️ Owns actual platform enforcement, identity revalidation and complete physical retirement.
pub trait Port {
    fn with_journal(&self, control: &dyn Control, run: &mut dyn FnMut(&dyn Control) -> Result<(), String>) -> Result<(), String>;
    fn with_operation(&self, control: &dyn Control, run: &mut dyn FnMut(&dyn Control) -> Result<(), String>) -> Result<(), String>;
    fn observe(&self, policy: &Policy, control: &dyn Control) -> Result<Option<Backing>, String>;
    fn recheck(&self, backing: &Backing, control: &dyn Control) -> Result<(), String>;
    fn sync_metadata(&self, backing: &Backing, directory: &str, control: &dyn Control) -> Result<(), String>;
    fn retire(&self, allocation: &Allocation, backing: &Backing, control: &dyn Control) -> Result<(), String>;
    fn measure(&self, _backing: &Backing, _mode: Measure, _request_bytes: u64, _control: &dyn Control) -> Result<(), String> { Ok(()) }
}

/// 📚️ Detached current journal DATA, never an allocation or a writer continuation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalObservation { pub backing: Backing, pub state: State, pub journal_sha256: String, pub journal_bytes: u64 }

/// 🧱️ The directory, lease root and byte bounds one fixed native platform image is opened with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedPlatformOptions { pub directory: String, pub lease_directory: String, pub filesystem_bytes: u64, pub maximum_physical_bytes: u64, pub maximum_lease_database_bytes: Option<u64> }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
