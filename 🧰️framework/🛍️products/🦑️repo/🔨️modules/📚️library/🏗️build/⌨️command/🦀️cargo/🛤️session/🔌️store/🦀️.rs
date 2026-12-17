//! 🔌️ The one gate to the Rust directory store `.cache/b/r/m`: every writer of the store obtains its root here, so nothing is ever written below an unpublished or unverified compiler partition.
//! @see ../../../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json

use std::path::{Path, PathBuf};

/// 🧭️ The host effects of the gate: the verification of the published Darwin compiler directory.
pub(in super::super) trait Host {
    fn directory(&self, partition: &Path, dedicated: bool) -> Result<PathBuf, String>;
}

/// 🍎️ The real host: the partition must hold an original case-sensitive published directory receipt.
pub(in super::super) struct System;

impl Host for System {
    fn directory(&self, partition: &Path, dedicated: bool) -> Result<PathBuf, String> {
        #[cfg(target_os = "macos")]
        {
            use semio_framework_repo_cache_custody::DirectoryAttachment;
            let parent = partition.parent().ok_or("Compiler partition parent required")?;
            let canonical = |path: &Path| path.canonicalize().map_err(|error| error.to_string());
            let parent = if dedicated {
                let base = canonical(parent.parent().ok_or("Compiler volume host required")?)?;
                base.join(parent.file_name().ok_or("Compiler volume name required")?)
            } else {
                canonical(parent)?
            };
            let directory = parent.join(partition.file_name().ok_or("Compiler partition name required")?);
            let attachment = DirectoryAttachment::observe_published(&directory, &|| false)
                .map_err(|error| format!("Published Darwin compiler directory required: {error:?}"))?;
            if attachment.maximum_physical_bytes().checked_sub(attachment.filesystem_bytes()) != Some(1_048_576) {
                return Err("Exact Darwin compiler directory reservation required".to_owned());
            }
            attachment.require_darwin_case_sensitive(dedicated.then_some(parent.as_path()), &|| false)
                .map_err(|error| format!("Case-sensitive Darwin compiler directory required: {error:?}"))?;
            Ok(attachment.root().to_path_buf())
        }
        #[cfg(not(target_os = "macos"))]
        { let _ = (partition, dedicated); Err("Darwin compiler directory receiver required".to_owned()) }
    }
}

/// 🔒️ Answers the store root `<partition>/m`; on Darwin it requires the published, case-sensitive directory receipt of the partition first, so a refusal happens before anything is written.
pub(in super::super) fn require_at(partition: &Path, host: &dyn Host, darwin: bool, dedicated: bool) -> Result<PathBuf, String> {
    if !darwin { return Ok(partition.join("m")); }
    host.directory(partition, dedicated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Fake { accepts: bool, dedicated: Cell<Option<bool>> }

    impl Host for Fake {
        fn directory(&self, partition: &Path, dedicated: bool) -> Result<PathBuf, String> {
            self.dedicated.set(Some(dedicated));
            self.accepts.then(|| partition.join("m")).ok_or_else(|| "invalid compiler directory".to_owned())
        }
    }

    fn fake(accepts: bool) -> Fake { Fake { accepts, dedicated: Cell::new(None) } }

    #[test]
    fn a_platform_without_directory_receipts_keeps_its_plain_directory() {
        let host = fake(false);
        assert_eq!(require_at(Path::new("p"), &host, false, true).unwrap(), Path::new("p").join("m"));
        assert_eq!(host.dedicated.get(), None);
    }

    #[test]
    fn a_darwin_store_requires_its_published_directory_receipt() {
        let host = fake(true);
        assert_eq!(require_at(Path::new("p"), &host, true, false).unwrap(), Path::new("p").join("m"));
        assert_eq!(host.dedicated.get(), Some(false));
        let refused = fake(false);
        assert_eq!(require_at(Path::new("p"), &refused, true, false).unwrap_err(), "invalid compiler directory");
    }

    #[test]
    fn a_dedicated_mount_requires_its_directory_receipt() {
        let host = fake(true);
        assert!(require_at(Path::new("p"), &host, true, true).is_ok());
        assert_eq!(host.dedicated.get(), Some(true));
    }
}
