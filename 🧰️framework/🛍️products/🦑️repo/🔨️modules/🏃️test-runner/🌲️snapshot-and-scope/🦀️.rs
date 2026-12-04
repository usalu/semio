//! 🌲️ Snapshot and scope: the in-memory filesystem snapshot and the resolution of a scope id to a test scope.
//!
//! Holds the `🌲️Snapshot`, `🔭️Scope` regions of the crate root; the root re-exports its items.

use super::*;

//#region 🌲️Snapshot
/// 🗂️ Whether a snapshot entry is a file or a directory.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    /// 📃️ A regular file.
    File,
    /// 📂️ A directory.
    Directory,
}

/// 📸️ One path in a planning snapshot, with contents only where a planning rule reads them.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SnapshotEntry {
    /// 🛤️ Repository-relative or absolute path, always forward-slashed.
    pub path: String,
    /// 📇️ File or directory.
    pub kind: EntryKind,
    /// 📖️ Text contents, present only for files a planning rule inspects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contents: Option<String>,
}

/// 📷️ The two bundle fields planning needs, projected from `📐️model`'s richer `Bundle`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SnapshotBundle {
    /// 🏷️ `technology/bundle` name.
    pub name: String,
    /// 👑️ Repository-relative bundle root.
    pub root: String,
}

impl From<&semio_framework_repo_model::Bundle> for SnapshotBundle {
    fn from(bundle: &semio_framework_repo_model::Bundle) -> Self {
        Self { name: bundle.name.clone(), root: bundle.root.clone() }
    }
}

/// 🌍️ Everything planning is allowed to know about the world.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct FilesystemSnapshot {
    /// 🏠️ Repository root every relative path is joined onto.
    #[serde(default)]
    pub root: String,
    /// 📋️ Every path the plan may probe.
    #[serde(default)]
    pub entries: Vec<SnapshotEntry>,
    /// 📦️ The bundle table Go reads through `LoadBundles`.
    #[serde(default)]
    pub bundles: Vec<SnapshotBundle>,
    /// 🐍️ Whether `uv` is on `PATH` — Go `uvExists`.
    #[serde(rename = "uvAvailable", default)]
    pub uv_available: bool,
}

impl FilesystemSnapshot {
    /// 🧭️ Absolute form of a repository-relative path.
    pub fn absolute(&self, path: &str) -> String {
        if is_absolute_path(path) {
            clean_path(path)
        } else {
            join_path(&self.root, path)
        }
    }

    /// ✅️ Go `FileExists`: true only for a present regular file.
    pub fn file_exists(&self, path: &str) -> bool {
        let wanted = clean_path(path);
        self.entries.iter().any(|entry| entry.kind == EntryKind::File && clean_path(&entry.path) == wanted)
    }

    /// 📁️ Whether a directory is present.
    pub fn directory_exists(&self, path: &str) -> bool {
        let wanted = clean_path(path);
        self.entries.iter().any(|entry| entry.kind == EntryKind::Directory && clean_path(&entry.path) == wanted)
    }

    /// 📝️ Contents of a recorded file.
    pub fn read_text(&self, path: &str) -> Option<&str> {
        let wanted = clean_path(path);
        self.entries
            .iter()
            .find(|entry| entry.kind == EntryKind::File && clean_path(&entry.path) == wanted)
            .and_then(|entry| entry.contents.as_deref())
    }

    /// 🔎️ Go `filepath.Glob(dir + "/" + pattern)`: non-recursive, direct children only.
    pub fn glob_children(&self, directory: &str, pattern: &str) -> Vec<String> {
        let directory = clean_path(directory);
        let mut matched: Vec<String> = self
            .entries
            .iter()
            .filter(|entry| entry.kind == EntryKind::File)
            .map(|entry| clean_path(&entry.path))
            .filter(|path| dir_name(path) == directory)
            .filter(|path| semio_framework_repo_workspace::glob_match(pattern, &base_name(path)).unwrap_or(false))
            .collect();
        matched.sort();
        matched
    }

    /// 🚶️ Every recorded file at or below `root`, in recorded order — Go `filepath.Walk` order after sorting.
    pub fn walk_files(&self, root: &str, recursive: bool) -> Vec<String> {
        let root = clean_path(root);
        let prefix = format!("{}/", root.trim_end_matches('/'));
        let mut found: Vec<String> = self
            .entries
            .iter()
            .filter(|entry| entry.kind == EntryKind::File)
            .map(|entry| clean_path(&entry.path))
            .filter(|path| *path == root || path.starts_with(&prefix))
            .filter(|path| recursive || dir_name(path) == root)
            .collect();
        found.sort();
        found
    }

    /// 🔤️ Go `findBundleByName`: exact name first, then flattened equality.
    pub fn bundle_by_name(&self, name: &str) -> Option<&SnapshotBundle> {
        self.bundles.iter().find(|bundle| bundle.name == name || flat(&bundle.name) == flat(name))
    }

    /// 📍️ Go `GetBundleByPath`: the longest bundle root that prefixes the path.
    pub fn bundle_by_path(&self, path: &str) -> Option<&SnapshotBundle> {
        let path = clean_path(&normalize_separators(path));
        self.bundles
            .iter()
            .filter(|bundle| {
                let root = clean_path(&bundle.root);
                path == root || path.starts_with(&format!("{}/", root.trim_end_matches('/')))
            })
            .max_by_key(|bundle| clean_path(&bundle.root).len())
    }
}

/// 🗣️ Go `detectBundleLanguage`: manifest probing in a fixed, order-sensitive sequence.
pub fn detect_bundle_language(snapshot: &FilesystemSnapshot, bundle_root: &str) -> String {
    let absolute = snapshot.absolute(bundle_root);
    if snapshot.file_exists(&join_path(&absolute, "go.mod")) {
        return "go".to_string();
    }
    if snapshot.file_exists(&join_path(&absolute, "Cargo.toml")) {
        return "rust".to_string();
    }
    if !snapshot.glob_children(&absolute, "*.csproj").is_empty() {
        return "csharp".to_string();
    }
    if !snapshot.glob_children(&absolute, "*.sln").is_empty() {
        return "csharp".to_string();
    }
    if snapshot.file_exists(&join_path(&absolute, "package.json")) {
        return "typescript".to_string();
    }
    if snapshot.file_exists(&join_path(&absolute, "pyproject.toml")) || snapshot.file_exists(&join_path(&absolute, "requirements.txt")) {
        return "python".to_string();
    }
    String::new()
}
//#endregion 🌲️Snapshot

//#region 🔭️Scope
/// 🔭️ How wide a test run reaches — Go `testScopeKind`.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ScopeKind {
    /// 🌐️ Every bundle with a detectable language.
    #[default]
    All,
    /// 🧰️ Every bundle of one technology.
    Technology,
    /// ⌨️ One bundle.
    Bundle,
    /// 🥼️ One file.
    File,
    /// 🔖️ One section of one file.
    Section,
    /// 🔬️ One test function.
    Definition,
}

/// 🧪️ A resolved scope — Go `testScope`.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct TestScope {
    /// 🎯️ Granularity.
    pub kind: ScopeKindField,
    /// 🌳️ Bundle root, or the technology name for a technology scope.
    #[serde(default)]
    pub bundle_root: String,
    /// 🧷️ File path.
    #[serde(default)]
    pub file_path: String,
    /// 📑️ Section name.
    #[serde(default)]
    pub section: String,
    /// 🪪️ Flat test name.
    #[serde(default)]
    pub test_name: String,
    /// 💬️ Language.
    #[serde(default)]
    pub language: String,
}

/// 🛠️ `ScopeKind` with `All` as the serde default, so a fixture may omit it.
pub type ScopeKindField = ScopeKind;

impl TestScope {
    /// 🕳️ The workspace scope selected by an empty operand list.
    pub fn all() -> Self {
        Self { kind: ScopeKind::All, ..Self::default() }
    }
}

/// 🔎️ An explicit operand that names no supported test scope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownTestSelector(pub String);

impl std::fmt::Display for UnknownTestSelector {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "unknown test selector: {}", self.0)
    }
}

/// 🔗️ Go `resolveTestScopes`: no selector means one `all` scope.
pub fn resolve_test_scopes(ids: &[String], snapshot: &FilesystemSnapshot, identity: &dyn EntityIdentity, languages: &dyn LanguageTable) -> Result<Vec<TestScope>, UnknownTestSelector> {
    resolve_test_scopes_with(ids, snapshot, identity, languages, &|path| snapshot.selector_entry(path))
}

pub(crate) fn resolve_test_scopes_with(ids: &[String], snapshot: &FilesystemSnapshot, identity: &dyn EntityIdentity, languages: &dyn LanguageTable, entry: &dyn Fn(&str) -> Option<EntryKind>) -> Result<Vec<TestScope>, UnknownTestSelector> {
    if ids.is_empty() {
        return Ok(vec![TestScope::all()]);
    }
    ids.iter().map(|raw| resolve_test_scope_with(raw, snapshot, identity, languages, entry)).collect()
}

/// 🔷️ Resolves the repository test URI against an immutable filesystem snapshot.
pub fn resolve_test_scope(raw: &str, snapshot: &FilesystemSnapshot, identity: &dyn EntityIdentity, languages: &dyn LanguageTable) -> Result<TestScope, UnknownTestSelector> {
    resolve_test_scope_with(raw, snapshot, identity, languages, &|path| snapshot.selector_entry(path))
}

fn resolve_test_scope_with(raw: &str, snapshot: &FilesystemSnapshot, identity: &dyn EntityIdentity, languages: &dyn LanguageTable, entry: &dyn Fn(&str) -> Option<EntryKind>) -> Result<TestScope, UnknownTestSelector> {
    let raw_uri = raw.trim();
    let uri = if raw_uri.starts_with("repo://") { raw_uri.to_owned() } else {
        let normalized = raw_uri.replace(['\u{FE0E}', '\u{FE0F}'], "");
        if normalized.starts_with("repo://") { normalized } else { identity.id_to_uri(&normalized) }
    };
    if uri.is_empty() {
        return Err(UnknownTestSelector(raw.to_owned()));
    }
    let path = uri.strip_prefix("repo://").unwrap_or(&uri).to_string();

    if let Some(rest) = path.strip_prefix("p/") {
        let parts = split_n(rest, '/', 3);
        if parts.len() == 2 {
            return Ok(TestScope { kind: ScopeKind::Technology, bundle_root: identity.path_from_uri_path(&parts[1]), ..TestScope::default() });
        }
        if parts.len() >= 3 {
            if let Some(bundle_rest) = parts[2].strip_prefix("b/") {
                let bundle_parts = split_n(bundle_rest, '/', 3);
                if bundle_parts.len() >= 2 {
                    let technology = identity.path_from_uri_path(&parts[1]);
                    let bundle = identity.path_from_uri_path(&bundle_parts[1]);
                    let bundle_name = format!("{}/{}", technology.trim_start_matches('@'), bundle);
                    let bundle_root = snapshot.bundle_by_name(&bundle_name).map_or(bundle_name, |found| found.root.clone());
                    if bundle_parts.len() == 2 {
                        let language = detect_bundle_language(snapshot, &bundle_root);
                        return Ok(TestScope { kind: ScopeKind::Bundle, bundle_root, language, ..TestScope::default() });
                    }
                    return Ok(resolve_bundle_selector(&bundle_root, &bundle_parts[2], snapshot, identity, languages, entry));
                }
            }
        }
    }

    if let Some(rest) = path.strip_prefix("f/") {
        return Ok(resolve_file_selector("", rest, snapshot, identity, languages, entry));
    }

    Err(UnknownTestSelector(raw.to_owned()))
}

/// 🪓️ Resolves an authored bundle subpath against the snapshot's file and directory entries.
pub fn resolve_test_scope_from_bundle_sub_path(
    bundle_root: &str,
    sub_path: &str,
    snapshot: &FilesystemSnapshot,
    identity: &dyn EntityIdentity,
    languages: &dyn LanguageTable,
) -> TestScope {
    resolve_bundle_selector(bundle_root, sub_path, snapshot, identity, languages, &|path| snapshot.selector_entry(path))
}

impl FilesystemSnapshot {
    fn selector_entry(&self, path: &str) -> Option<EntryKind> {
        let wanted = self.absolute(path);
        self.entries.iter().find(|row| clean_path(&row.path) == wanted).map(|row| row.kind)
    }
}

fn resolve_bundle_selector(bundle_root: &str, sub_path: &str, snapshot: &FilesystemSnapshot, identity: &dyn EntityIdentity, languages: &dyn LanguageTable, entry: &dyn Fn(&str) -> Option<EntryKind>) -> TestScope {
    let mut path = sub_path;
    while let Some(rest) = path.strip_prefix("fd/") {
        let Some((_, name)) = rest.split_once('/') else { break };
        let Some((_, tail)) = name.split_once('/') else { break };
        path = tail;
    }
    if let Some(tail) = path.strip_prefix("f/") {
        return resolve_file_selector(bundle_root, tail, snapshot, identity, languages, entry);
    }
    let mut scope = resolve_test_scope_from_file_sub_path("", &detect_bundle_language(snapshot, bundle_root), path, identity);
    if scope.kind == ScopeKind::File { scope.kind = ScopeKind::Bundle; }
    scope.bundle_root = bundle_root.to_owned();
    scope
}

/// 📄️ Applies a complete terminal selector to an already resolved file.
pub fn resolve_test_scope_from_file_sub_path(file_path: &str, language: &str, sub_path: &str, identity: &dyn EntityIdentity) -> TestScope {
    let parts: Vec<&str> = sub_path.split('/').collect();
    let (_, section, name) = terminal_file_selectors(&parts).find(|(cut, _, _)| *cut == 0).unwrap_or((0, "", ""));
    file_scope("", file_path.to_owned(), language.to_owned(), section, name, identity)
}

fn resolve_file_selector(bundle_root: &str, tail: &str, snapshot: &FilesystemSnapshot, identity: &dyn EntityIdentity, languages: &dyn LanguageTable, entry: &dyn Fn(&str) -> Option<EntryKind>) -> TestScope {
    let path_of = |value: &str| {
        let path = identity.path_from_uri_path(value);
        if bundle_root.is_empty() { path } else { join_path(bundle_root, &path) }
    };
    let parts: Vec<_> = tail.split('/').collect();
    let path = path_of(tail);
    let language = languages.language_of(&path);
    let mut selected = None;
    let mut selectors = terminal_file_selectors(&parts).peekable();
    if selectors.peek().is_some() && entry(&path).is_none() {
        for (cut, section, name) in selectors.filter(|(cut, _, _)| *cut > 0) {
            let candidate = path_of(&parts[..cut].join("/"));
            let candidate_language = languages.language_of(&candidate);
            let kind = entry(&candidate);
            if kind == Some(EntryKind::File) {
                selected = Some((candidate, candidate_language, section, name));
                break;
            }
            if language.is_none() && candidate_language.is_some() && kind.is_none() {
                selected = Some((candidate, candidate_language, section, name));
            }
        }
    }
    let (path, language, section, name) = selected.unwrap_or((path, language, "", ""));
    let language = language.unwrap_or_else(|| if bundle_root.is_empty() { String::new() } else { detect_bundle_language(snapshot, bundle_root) });
    file_scope(bundle_root, path, language, section, name, identity)
}

fn terminal_file_selectors<'a>(parts: &'a [&'a str]) -> impl Iterator<Item = (usize, &'a str, &'a str)> {
    let mut cut = parts.len();
    let mut section = "";
    let mut definition = "";
    std::iter::from_fn(move || {
        if cut == parts.len() && cut >= 3 && parts[cut - 3] == "d" && !parts[cut - 2].is_empty() && !parts[cut - 1].is_empty() {
            definition = parts[cut - 1];
            cut -= 3;
        } else if cut >= 2 && parts[cut - 2] == "s" && !parts[cut - 1].is_empty() {
            if section.is_empty() { section = parts[cut - 1]; }
            cut -= 2;
        } else {
            return None;
        }
        Some((cut, section, definition))
    })
}

fn file_scope(bundle_root: &str, file_path: String, language: String, section: &str, name: &str, identity: &dyn EntityIdentity) -> TestScope {
    let kind = if !name.is_empty() { ScopeKind::Definition } else if !section.is_empty() { ScopeKind::Section } else { ScopeKind::File };
    TestScope { kind, bundle_root: bundle_root.to_owned(), file_path, language, section: identity.path_from_uri_path(section), test_name: identity.path_from_uri_path(name) }
}

/// ✂️ Go `strings.SplitN`: at most `n` pieces, the last one keeping every remaining separator.
fn split_n(value: &str, separator: char, n: usize) -> Vec<String> {
    value.splitn(n, separator).map(str::to_string).collect()
}
//#endregion 🔭️Scope
