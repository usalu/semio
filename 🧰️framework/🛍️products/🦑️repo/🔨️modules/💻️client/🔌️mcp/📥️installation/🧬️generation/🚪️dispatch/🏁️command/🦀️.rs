//! 🏁️ Selects a verified installation and hands its raw invocation to a native launch port.

use super::{dispatcher, installed_root, refused, same_path, Platform, Store};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// 🧭️ A managed native invocation bound to the exact generation selected at dispatch.
#[derive(Clone)]
pub struct InstalledDispatch {
    executable: PathBuf,
    root: PathBuf,
    frontend: PathBuf,
}

/// 📬️ Raw process arguments and the client context for the optional MCP front.
#[derive(Clone, Copy)]
pub struct InstalledInvocation<'a> {
    pub arguments: &'a [OsString],
    pub profile: Option<&'a str>,
    pub front_active: bool,
}

impl InstalledDispatch {
    /// 📍️ Selects the active immutable generation for the running stable native entry.
    pub fn current() -> io::Result<Option<Self>> {
        Self::for_executable(std::env::current_exe()?)
    }

    /// 📍️ Selects the active immutable generation for the given stable native entry.
    pub fn for_executable(executable: PathBuf) -> io::Result<Option<Self>> {
        let Some(root) = installed_root(&executable) else { return Ok(None) };
        let Some(frontend) = selected_frontend(&root)? else { return Ok(None) };
        Ok(Some(Self { executable, root, frontend }))
    }

    /// 🗂️ The installation root used for managed frontend state.
    pub fn root(&self) -> &Path { &self.root }

    /// 📌️ The immutable frontend selected for this invocation.
    pub fn frontend(&self) -> &Path { &self.frontend }

    /// 🔁️ Resolves the latest verified activation for a restarted MCP backend.
    pub fn resolve_frontend(&self) -> io::Result<PathBuf> {
        selected_frontend(&self.root)?.ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "No active generation / Keine aktive Generation")
        })
    }

    /// 🚪️ Offers the untouched invocation to an MCP front, then delegates to the owning platform launch.
    pub fn run(
        &self,
        invocation: InstalledInvocation<'_>,
        front: impl FnOnce(InstalledInvocation<'_>, &Self) -> io::Result<Option<i32>>,
        launch: impl FnOnce(Command) -> io::Result<i32>,
    ) -> io::Result<i32> {
        if let Some(status) = front(invocation, self)? { return Ok(status); }
        let target = self.frontend.canonicalize()?;
        if self.executable.canonicalize().is_ok_and(|entry| same_path(&entry, &target)) {
            return Err(refused("Installed dispatcher cannot launch itself / Installierter Starter kann sich nicht selbst starten"));
        }
        let mut command = Command::new(&self.frontend);
        command.args(invocation.arguments);
        launch(command)
    }
}

pub(super) fn selected_frontend(root: &Path) -> io::Result<Option<PathBuf>> {
    let store = match Store::open(root, Platform::host()) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        other => other?,
    };
    if dispatcher(&store, "nativeDispatch")?.is_none() && dispatcher(&store, "dispatch")?.is_none() {
        return Ok(None);
    }
    store.active()?.map(|selected| Some(selected.frontend))
        .ok_or_else(|| refused("Managed repository installation must have an active generation"))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
