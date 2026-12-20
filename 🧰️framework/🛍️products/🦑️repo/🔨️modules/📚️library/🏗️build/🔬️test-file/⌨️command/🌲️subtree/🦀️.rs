//! 🌲️ Bounded physical discovery for a native test-file dry run.

use super::{affected, cases, direct_change, repository_path, resolved_argument, runner, suites, table_ownership,
    text, JsonValue, TableOwnership, Value, Workspace, DOCUMENT_SCHEMA, MAXIMUM_METADATA, POLICY};
use semio_framework_filesystem_workspace::{Entry, ErrorKind};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{LazyLock, atomic::{AtomicBool, Ordering}};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Limits {
    maximum_entries: usize,
    maximum_directories: usize,
    maximum_classification_bytes: u64,
}

static LIMITS: LazyLock<Limits> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(DOCUMENT_SCHEMA).expect("test-file schema");
    serde_json::from_value(schema["definitions"]["Subtree"]["const"].clone()).expect("subtree planning limits")
});

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refusal { Boundary, TooWide, Unavailable }

impl Refusal {
    pub(super) fn render(&self, language: &str, directory: &str) -> String {
        let key = match self {
            Self::Boundary => "subtree.boundary",
            Self::TooWide => "subtree.too-wide",
            Self::Unavailable => "subtree.unavailable",
        };
        text(language, key, &[("directory", directory)])
    }
}

fn coordinate(root: &Path, cwd: &Path, operand: &str, workspace: &Workspace, cancelled: &dyn Fn() -> bool) -> Option<String> {
    let name = Path::new(operand);
    let cwd = cwd.canonicalize().ok()?;
    let local = resolved_argument(&cwd, name)?;
    #[cfg(windows)]
    let root = semio_framework_repo_workspace::strip_verbatim(root);
    #[cfg(windows)]
    let root = root.as_path();
    #[cfg(windows)]
    let local = semio_framework_repo_workspace::strip_verbatim(&local);
    let local_relative = repository_path(local.strip_prefix(root).ok()?)?;
    let selected = match workspace.entry_facts(&local_relative, cancelled).ok()? {
        None => resolved_argument(root, name)?,
        Some(_) => local,
    };
    #[cfg(windows)]
    let selected = semio_framework_repo_workspace::strip_verbatim(&selected);
    let relative = repository_path(selected.strip_prefix(root).ok()?)?;
    (!relative.is_empty() && !relative.split('/').any(affected::skipped)).then_some(relative)
}

fn files(
    directory: &str,
    limits: &Limits,
    maximum_files: usize,
    list: &mut dyn FnMut(&str) -> Result<Vec<Entry>, Refusal>,
    candidate: &mut dyn FnMut(&str) -> Result<bool, Refusal>,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<String>, Refusal> {
    let mut pending = BTreeSet::from([directory.to_owned()]);
    let mut found = BTreeSet::new();
    let (mut entries, mut directories) = (0, 0);
    while let Some(directory) = pending.pop_first() {
        if cancelled() { return Err(Refusal::Unavailable); }
        directories += 1;
        if directories > limits.maximum_directories { return Err(Refusal::TooWide); }
        let rows = list(&directory)?;
        entries += rows.len();
        if entries > limits.maximum_entries { return Err(Refusal::TooWide); }
        for row in rows {
            if cancelled() { return Err(Refusal::Unavailable); }
            if affected::skipped(&row.name) { continue; }
            if row.directory {
                pending.insert(row.path);
            } else if candidate(&row.path)? {
                found.insert(row.path);
                if found.len() > maximum_files { return Err(Refusal::TooWide); }
            }
        }
    }
    Ok(found.into_iter().collect())
}

pub(super) fn select(
    root: &Path,
    cwd: &Path,
    operand: &str,
    workspace: &Workspace,
    tables: &[(&str, &Value, JsonValue)],
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<String>, Refusal> {
    let directory = coordinate(root, cwd, operand, workspace, cancelled).ok_or(Refusal::Boundary)?;
    if !workspace.entry_facts(&directory, cancelled).ok().flatten().is_some_and(|entry| entry.directory) {
        return Err(Refusal::Boundary);
    }
    let tests = POLICY["affected"]["testDirectory"].as_str().ok_or(Refusal::Unavailable)?;
    let script = POLICY["runners"].as_array().and_then(|rows| rows.iter().find(|row| row["id"] == "bun-test"))
        .ok_or(Refusal::Unavailable)?;
    let maximum_files = POLICY["limits"]["maximumFiles"].as_u64().ok_or(Refusal::Unavailable)? as usize;
    let mut remaining = LIMITS.maximum_classification_bytes;
    let mut directories = Vec::new();
    let mut scripts = Vec::new();
    let found = files(&directory, &LIMITS, maximum_files, &mut |path| {
        let initial = workspace.entry_facts(path, cancelled).ok().flatten().ok_or(Refusal::Unavailable)?;
        let stop = AtomicBool::new(cancelled());
        let rows = workspace.list(path, &stop, &mut |_| stop.store(cancelled(), Ordering::Release))
            .map_err(|error| if error.kind == ErrorKind::TooManyEntries {
                Refusal::TooWide
            } else { Refusal::Unavailable })?;
        directories.push((path.to_owned(), initial));
        Ok(rows)
    }, &mut |file| {
        let owner = tables.iter().find_map(|(root, _, table)| {
            let module = file.strip_prefix(*root)?.strip_prefix('/')?;
            Some((table_ownership(table, module), module))
        });
        if matches!(owner.as_ref(), Some((TableOwnership::Helper, _))) { return Ok(false); }
        if direct_change(file) && cases::candidate(file, tests) && file.ends_with(".feature") { return Ok(true); }
        if direct_change(file) && (file.ends_with(".rs") || file.ends_with("_test.go")) {
            if let Some(feature) = runner::case_feature(file, tests) {
                return workspace.entry_facts(&feature, cancelled).map(|facts| facts.is_none())
                    .map_err(|_| Refusal::Unavailable);
            }
            return Ok(true);
        }
        if !super::has_extension(script, file) { return Ok(false); }
        if let Some((TableOwnership::Suite(suites), module)) = owner {
            if suites.iter().any(|suite| suites::lists(suite, "files", module)) { return Ok(true); }
        }
        let mut source = Vec::new();
        let facts = workspace.observe_file_bytes(file, MAXIMUM_METADATA.min(remaining), cancelled, &mut |part| source.extend_from_slice(part))
            .map_err(|error| if error.kind == ErrorKind::TooLarge { Refusal::TooWide } else { Refusal::Unavailable })?;
        remaining -= source.len() as u64;
        scripts.push((file.to_owned(), facts));
        let source = std::str::from_utf8(&source).map_err(|_| Refusal::Unavailable)?;
        affected::registered_script(source, cancelled).ok_or(Refusal::Unavailable)
    }, cancelled)?;
    for (path, initial) in directories.into_iter().chain(scripts) {
        if workspace.entry_facts(&path, cancelled).ok().flatten().as_ref() != Some(&initial) {
            return Err(Refusal::Unavailable);
        }
    }
    Ok(found)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
