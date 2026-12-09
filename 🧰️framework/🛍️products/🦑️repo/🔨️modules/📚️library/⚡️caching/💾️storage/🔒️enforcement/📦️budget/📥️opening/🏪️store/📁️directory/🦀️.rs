//! 📁️ Verifies an existing directory-backed store attachment without changing its state.

use crate::{GraphReservationError, StoreIdentity};
use std::path::{Path, PathBuf};

/// 🎚️ Reports why no original attached partition was established.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectoryAttachmentError { Unavailable, Changed, Cancelled, Invalid, Unsupported }

impl From<DirectoryAttachmentError> for GraphReservationError {
    fn from(error: DirectoryAttachmentError) -> Self {
        match error {
            DirectoryAttachmentError::Unavailable => Self::Unavailable(crate::UnavailableCheck::DirectoryAttachment),
            DirectoryAttachmentError::Changed => Self::Changed,
            DirectoryAttachmentError::Cancelled => Self::Cancelled,
            DirectoryAttachmentError::Invalid => Self::Invalid,
            DirectoryAttachmentError::Unsupported => Self::Unsupported,
        }
    }
}

/// 📂️ The observed partition, physical backing, and canonical journal lease resource.
#[derive(Debug)]
pub struct DirectoryAttachment {
    root: PathBuf,
    backing: PathBuf,
    identity: StoreIdentity,
    maximum_physical_bytes: u64,
    journal_resource: String,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    observed: observation::Observation,
}

impl DirectoryAttachment {
    /// 🧭️ Reads an already attached directory partition under the caller's image and mapping custody.
    pub fn observe(directory: &Path, filesystem_bytes: u64, maximum_physical_bytes: u64, cancelled: &dyn Fn() -> bool) -> Result<Self, DirectoryAttachmentError> {
        if cancelled() { return Err(DirectoryAttachmentError::Cancelled); }
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        { observation::observe(directory, filesystem_bytes, maximum_physical_bytes, cancelled) }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        {
            let _ = (directory, filesystem_bytes, maximum_physical_bytes);
            Err(DirectoryAttachmentError::Unsupported)
        }
    }

    /// 🏠️ Returns the canonical attached volume path, named m.
    pub fn root(&self) -> &Path { &self.root }

    /// 📎️ Returns the canonical original anchor path.
    pub fn backing(&self) -> &Path { &self.backing }

    /// 🪪️ Returns the attached root and backing identities used by the store reader.
    pub fn identity(&self) -> StoreIdentity { self.identity }

    /// 📏️ Returns the original maximum allocated bytes imposed on this volume.
    pub fn maximum_physical_bytes(&self) -> u64 { self.maximum_physical_bytes }

    /// 🧷️ Returns the exact journal queue resource derived from the verified attachment.
    pub fn journal_resource(&self) -> &str { &self.journal_resource }

    /// 🔁️ Tests the original receipt, attachment, placeholder and absence of an interrupted transition.
    pub fn recheck(&self, cancelled: &dyn Fn() -> bool) -> Result<(), DirectoryAttachmentError> {
        if cancelled() { return Err(DirectoryAttachmentError::Cancelled); }
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        { self.observed.recheck(cancelled) }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        { Err(DirectoryAttachmentError::Unsupported) }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[path = "📋️observation/🦀️.rs"]
mod observation;

#[cfg(any(windows, test))]
#[path = "🪟️windows/🦀️.rs"]
mod windows_path;
