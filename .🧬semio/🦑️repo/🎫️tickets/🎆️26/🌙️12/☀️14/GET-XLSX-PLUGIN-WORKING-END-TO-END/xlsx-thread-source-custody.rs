//! 🔐️ Exact Store-issued snapshot custody for provisional thread projection.

use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_value_snapshot_read::SnapshotRead;

fn stale() -> ValueError {
    ValueError::literal(ValueRefusalKind::Canceled, "original thread projection source changed")
}

/// 🪪️ A borrowed original read and its exact issuer generation, revision and lease identity.
/// A result produced here is a locator; writes must revalidate their own Store source and author.
pub struct ThreadOriginal<'a, T: ?Sized> {
    read: &'a SnapshotRead<T>,
    generation: u64,
    revision: [u8; 32],
    lease: (usize, u16, u64),
}

impl<'a, T: ?Sized> ThreadOriginal<'a, T> {
    /// 📥️ Binds only a currently issued captured Store read.
    pub fn bind(read: &'a SnapshotRead<T>, generation: u64, revision: [u8; 32]) -> Result<Self, ValueError> {
        let lease = read.lease_identity().ok_or_else(stale)?;
        if !read.commit_authority_matches(generation, revision) { return Err(stale()) }
        Ok(Self { read, generation, revision, lease })
    }

    /// ✅️ Checks the original lease and current Store issuer before and after each bounded turn.
    pub fn check(&self) -> Result<(), ValueError> {
        if self.read.lease_identity() != Some(self.lease) ||
            !self.read.commit_authority_matches(self.generation, self.revision) {
            return Err(stale())
        }
        Ok(())
    }

    /// 🔎️ Executes one bounded owner turn only while the same Store issuer remains current.
    pub fn turn<R>(&self, action: impl for<'b> FnOnce(&'b T) -> Result<R, ValueError>) -> Result<R, ValueError> {
        self.check()?;
        let result = action(self.read.try_get().ok_or_else(stale)?);
        self.check()?;
        result
    }

    pub fn base_revision(&self) -> [u8; 32] { self.revision }
}
