//! 🧭️ The roster rules of the TypeScript workspace walk restated natively: which directories are entered and which files are project candidates.
//! @see ../🧭️roster/🟨️.mjs

use super::policy::{shared::SHARED, POLICY};
use std::collections::HashSet;

/// 🧭️ The project basename of an authored project configuration.
pub const PROJECT_BASENAME: &str = "📋️project.json";

/// 👻️ Whether any path segment is a reserved preservation payload or retirement journal name.
pub fn is_opaque(path: &str) -> bool {
    path.split(['/', '\\']).any(|name| SHARED.opaque_prefixes.iter().any(|prefix| {
        name.strip_prefix(prefix.as_str()).is_some_and(|rest| rest.len() == SHARED.opaque_digits && rest.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
    }))
}

/// 🧭️ The pure walk and admission rules of one repository.
pub struct Roster { excluded: HashSet<String> }

impl Default for Roster {
    fn default() -> Self { Self::new() }
}

impl Roster {
    /// 🧭️ Builds the rules from the declared policies.
    pub fn new() -> Self {
        let fixed = [".git", ".🧬semio", ".nx", ".cache", ".r", "node_modules", "dist", "target", ".venv", "venv", "__pycache__", ".pytest_cache", ".next", ".turbo", "temp", "🗑️generated"];
        let excluded = SHARED.generated.iter().cloned().chain(fixed.iter().map(|name| (*name).to_owned())).chain(SHARED.never_names.iter().cloned()).collect();
        Self { excluded }
    }

    /// 🪪️ A value that changes whenever a rule that decides the walk changes.
    pub fn fingerprint(&self) -> serde_json::Value {
        let sorted = |items: &mut Vec<String>| { items.sort(); items.clone() };
        serde_json::json!([sorted(&mut self.excluded.iter().cloned().collect()), SHARED.never_prefixes, sorted(&mut SHARED.collections.iter().cloned().collect()), SHARED.module_member, SHARED.opaque_prefixes, SHARED.opaque_digits,
            POLICY.extension_host_prefix, POLICY.roster_suffixes, POLICY.source_extensions])
    }

    /// 🚶️ Whether the walk enters a directory.
    pub fn descends(&self, name: &str, path: &str, parent: &str) -> bool {
        !is_opaque(path) && !self.excluded.contains(name) && !SHARED.never_prefixes.iter().any(|prefix| name.starts_with(prefix.as_str()))
            && !name.starts_with(POLICY.extension_host_prefix.as_str())
            && !(SHARED.collections.contains(name) && parent.rsplit('/').next() != Some(SHARED.module_member.as_str()))
            && path != "compose"
    }

    /// 🧫️ Whether a path lies below an example collection that is no module member.
    pub fn in_collection(&self, path: &str) -> bool {
        let parts: Vec<&str> = path.split('/').collect();
        parts.iter().enumerate().any(|(index, part)| SHARED.collections.contains(*part) && (index == 0 || parts[index - 1] != SHARED.module_member))
    }

    fn under_generated(path: &str) -> bool { path.split('/').any(|part| SHARED.generated.contains(part)) }

    /// 🛡️ The textual part of the admission of a candidate path.
    pub fn admits_candidate(&self, supplied: &str) -> bool {
        if supplied.is_empty() || supplied.contains(['\0', '\u{FFFD}']) { return false; }
        let path = supplied.replace('\\', "/");
        let drive = path.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && path.as_bytes().get(1) == Some(&b':');
        if is_opaque(&path) || self.in_collection(&path) || path.starts_with('/') || drive { return false; }
        if path.split('/').any(|part| part.is_empty() || part == "." || part == ".." || part == ".🧬semio" || SHARED.generated.contains(part)) { return false; }
        !(path.starts_with("compose/") || path.starts_with("temp/compose/"))
    }

    /// 📋️ Whether a candidate is an authored project configuration.
    pub fn is_authored_project_config(path: &str) -> bool {
        !is_opaque(path) && path.ends_with(PROJECT_BASENAME) && !path.contains('\u{FFFD}') && !path.contains(".🧬semio") && !Self::under_generated(path)
    }

    /// 🦀️ Whether a candidate Cargo manifest is considered for a native project.
    pub fn admits_manifest(path: &str) -> bool {
        !is_opaque(path) && !path.contains('\u{FFFD}') && !path.starts_with("compose/") && !path.starts_with("temp/compose/") && !path.contains(".🧬semio") && !Self::under_generated(path)
    }

    /// 🧭️ The authored project files and Cargo manifests among the files of a workspace.
    pub fn candidates<'a>(&self, files: impl IntoIterator<Item = &'a str>) -> (Vec<&'a str>, Vec<&'a str>) {
        let (mut projects, mut cargo) = (Vec::new(), Vec::new());
        for file in files {
            if !self.admits_candidate(file) { continue; }
            if Self::is_authored_project_config(file) { projects.push(file); } else if file.ends_with("Cargo.toml") && Self::admits_manifest(file) { cargo.push(file); }
        }
        (projects, cargo)
    }
}

/// 📁️ The directory of a workspace-relative path, empty for the root.
pub fn dir_of(path: &str) -> &str { path.rfind('/').map_or("", |cut| &path[..cut]) }
