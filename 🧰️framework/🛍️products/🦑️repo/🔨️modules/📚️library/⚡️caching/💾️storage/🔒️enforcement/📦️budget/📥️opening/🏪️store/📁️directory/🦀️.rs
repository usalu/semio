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
    filesystem_bytes: u64,
    case_sensitive: bool,
    journal_resource: String,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    observed: observation::Observation,
}

impl DirectoryAttachment {
    /// 🧭️ Reads an already attached directory partition under the caller's image and mapping custody.
    pub fn observe(directory: &Path, filesystem_bytes: u64, maximum_physical_bytes: u64, cancelled: &dyn Fn() -> bool) -> Result<Self, DirectoryAttachmentError> {
        if cancelled() { return Err(DirectoryAttachmentError::Cancelled); }
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        { observation::observe(directory, Some((filesystem_bytes, maximum_physical_bytes)), cancelled) }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        {
            let _ = (directory, filesystem_bytes, maximum_physical_bytes);
            Err(DirectoryAttachmentError::Unsupported)
        }
    }

    /// 📌️ Resolves the exact existing envelope from the original directory anchor and its matching published receipt.
    #[cfg(target_os = "macos")]
    pub fn observe_published(directory: &Path, cancelled: &dyn Fn() -> bool) -> Result<Self, DirectoryAttachmentError> {
        observation::observe(directory, None, cancelled)
    }

    /// 🔠️ Requires the published case mode and the actual Darwin volume capability through the same attached directory.
    #[cfg(target_os = "macos")]
    pub fn require_darwin_case_sensitive(&self, dedicated_mount: Option<&Path>, cancelled: &dyn Fn() -> bool) -> Result<(), DirectoryAttachmentError> {
        self.recheck(cancelled)?;
        if !self.declares_case_sensitive() || !darwin_case::observe(&self.root, self.identity.physical_root(), dedicated_mount)? {
            return Err(DirectoryAttachmentError::Unsupported);
        }
        self.recheck(cancelled)
    }

    /// 🏠️ Returns the canonical attached volume path, named m.
    pub fn root(&self) -> &Path { &self.root }

    /// 📎️ Returns the canonical original anchor path.
    pub fn backing(&self) -> &Path { &self.backing }

    /// 🪪️ Returns the attached root and backing identities used by the store reader.
    pub fn identity(&self) -> StoreIdentity { self.identity }

    /// 📏️ Returns the original maximum allocated bytes imposed on this volume.
    pub fn maximum_physical_bytes(&self) -> u64 { self.maximum_physical_bytes }

    /// 📐️ Returns the filesystem bytes from the original envelope.
    pub fn filesystem_bytes(&self) -> u64 { self.filesystem_bytes }

    /// 🔡️ Returns the case mode declared at birth in the canonical anchor.
    pub fn declares_case_sensitive(&self) -> bool { self.case_sensitive }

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

#[cfg(any(target_os = "macos", test))]
#[path = "🍎️case/🦀️.rs"]
pub(crate) mod darwin_case;

#[cfg(any(windows, test))]
#[path = "🪟️windows/🦀️.rs"]
mod windows_path;
