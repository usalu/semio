//! 🪪️ Decides which published dispatcher a machine signing requirement lets replace the installed one.
use std::{io, path::Path, process::Command};

/// 🔏️ The code-signing requirement of this machine for a published dispatcher.
pub(super) struct Identity { requirement: String }

impl Identity {
    /// 🔎️ Whether the file satisfies the requirement; a platform without a verifier never satisfies it.
    pub(super) fn matches(&self, file: &Path) -> bool {
        cfg!(target_os = "macos") && Command::new("codesign").arg("--verify").arg(format!("-R={}", self.requirement)).arg(file)
            .status().is_ok_and(|status| status.success())
    }
}

/// 🏷️ The requirement a publication must satisfy, from `SEMIO_INSTALL_SIGNING_REQUIREMENT`; unset means the machine requires none.
pub(super) fn for_publication() -> io::Result<Option<Identity>> {
    match std::env::var("SEMIO_INSTALL_SIGNING_REQUIREMENT") {
        Ok(requirement) if !requirement.trim().is_empty() => Ok(Some(Identity { requirement })),
        Ok(_) | Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => Err(io::Error::new(io::ErrorKind::InvalidInput, "Unicode signing requirement required")),
    }
}

/// 🚀️ What a new dispatcher does to the installed one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Promotion { Keep, Promote, Replace }

/// 🧭️ A prototype never replaces a dispatcher; a release replaces a prototype; between releases the installed one is replaced only under an active requirement it does not satisfy. `approved(true)` reports whether a requirement is active, `approved(false)` whether the installed dispatcher satisfies it.
pub(super) fn promotion(installed_release: bool, incoming_release: bool, approved: impl Fn(bool) -> bool) -> Promotion {
    if !incoming_release { Promotion::Keep }
    else if !installed_release { Promotion::Promote }
    else if approved(true) && !approved(false) { Promotion::Replace }
    else { Promotion::Keep }
}
