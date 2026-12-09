//! 🔎️ Resolves the resident `repo-watch` executable through the tool registry of the selected checkout.

use crate::{Text, WatcherLocator};
use semio_framework_tool_registry::resolve::{Host, Resolver};
use semio_framework_tool_registry::execution;
use std::path::{Path, PathBuf};

const REGISTRY_PATH: &str = "🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json";
const TOOL: &str = "repo-watch";

/// 🏠️ Locates the installed watcher of one checkout; setup provisions it, this never builds.
pub struct RegistryWatcher<'a> {
    pub root: &'a Path,
}

fn partition(root: &Path, name: &str, env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    machine_state::path(root, [name], env)
}

impl WatcherLocator for RegistryWatcher<'_> {
    fn locate(&self) -> Result<PathBuf, Text> {
        let missing = || Text::new(
            "The resident watcher is not installed; run `repo tools setup` first",
            "Der residente Watcher ist nicht installiert; zuerst `repo tools setup` ausführen",
        );
        let environment = |name: &str| std::env::var(name).ok();
        let bytes = std::fs::read(self.root.join(REGISTRY_PATH)).map_err(|_| missing())?;
        let registry = execution(&bytes).ok_or_else(missing)?;
        let entry = registry["tools"].as_array().and_then(|tools| tools.iter().find(|row| row["id"] == TOOL)).ok_or_else(missing)?;
        let command = Resolver::new(self.root, registry, Host::current(None, &environment), partition).command(entry, None).command.ok_or_else(missing)?;
        if !command.prefix.is_empty() || !command.suffix.is_empty() { return Err(missing()); }
        Ok(PathBuf::from(command.path))
    }
}
