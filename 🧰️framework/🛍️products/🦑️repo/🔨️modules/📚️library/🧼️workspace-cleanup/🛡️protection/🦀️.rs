//! 🛡️ What the cleaner may never remove: managed storage, native images, open tickets, links and unreadable subtrees.
//!
//! @see ../🧪️tests/🦀️.rs

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

pub const SEMIO_ROOT: &str = ".\u{1F9EC}semio";
pub const REPO_META: &str = "\u{1F991}\u{FE0F}repo";
pub const HUB: &str = "\u{1F310}hub";
pub const SPACE: &str = "\u{1F517}space";
pub const MAP: &str = "\u{1F5FA}\u{FE0F}map";
pub const TICKETS: &str = "\u{1F3AB}\u{FE0F}tickets";
pub const CACHE: &str = "\u{26A1}\u{FE0F}cache";
pub const MANIFEST: &str = "\u{1F3AB}\u{FE0F}ticket.json";
const GENERATED_DIRS: [&str; 5] = ["\u{1F5D1}\u{FE0F}generated", "\u{1F5D1}\u{FE0F}temp", "\u{1F9FE}\u{FE0F}runs", "\u{1F9EA}\u{FE0F}runs", "\u{1F9FE}\u{FE0F}taxonomy-transaction"];
const PROBE_PREFIXES: [&str; 3] = ["\u{1F9EA}\u{FE0F}purity-", "\u{1F9EA}\u{FE0F}cli-", "\u{1F9EA}\u{FE0F}inventory-"];
pub const RUST_INCREMENTAL_MAX_BYTES: u64 = 1 << 30;
const STORAGE_POLICY: &str = include_str!("../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json");

/// 🏷️ The class of one planned removal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Misplaced,
    Gitignore,
    BuildArtifact,
    TicketGenerated,
    WindowsIllegal,
    RootTransient,
    MarkerOnlyFolder,
    EmptyFolder,
    CargoIncremental,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Misplaced => "misplaced",
            Kind::Gitignore => "gitignore",
            Kind::BuildArtifact => "build-artifact",
            Kind::TicketGenerated => "ticket-generated",
            Kind::WindowsIllegal => "windows-illegal",
            Kind::RootTransient => "root-transient",
            Kind::MarkerOnlyFolder => "marker-only-folder",
            Kind::EmptyFolder => "empty-folder",
            Kind::CargoIncremental => "cargo-incremental",
        }
    }
}

/// 🗑️ One planned removal: a workspace-relative path and the bytes it frees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removal {
    pub kind: Kind,
    pub path: String,
    pub bytes: u64,
}

/// 👁️ What one path is, without following links.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Directory,
    File,
    Symlink,
    Missing,
    Unreadable,
}

pub fn kind_of(path: &Path) -> NodeKind {
    match std::fs::symlink_metadata(path) {
        Ok(state) if state.file_type().is_symlink() => NodeKind::Symlink,
        Ok(state) if state.is_dir() => NodeKind::Directory,
        Ok(state) if state.is_file() => NodeKind::File,
        Ok(_) => NodeKind::Unreadable,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => NodeKind::Missing,
        Err(_) => NodeKind::Unreadable,
    }
}

pub fn is_real_directory(path: &Path) -> bool {
    kind_of(path) == NodeKind::Directory
}

/// 📖️ The entry names of a directory in byte order, or `None` when it cannot be read.
pub fn children(path: &Path) -> Option<Vec<String>> {
    let mut names: Vec<String> = std::fs::read_dir(path).ok()?.map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned())).collect::<Result<_, _>>().ok()?;
    names.sort_unstable();
    Some(names)
}

/// 🧭️ Lexical normalisation without touching the disk.
pub fn lexical(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => { if !result.pop() { result.push(".."); } }
            other => result.push(other.as_os_str()),
        }
    }
    result
}

pub fn resolve(base: &Path, path: &Path) -> PathBuf {
    lexical(&base.join(path))
}

/// 📐️ The path of `to` below `from`, `None` where it lies elsewhere; equal paths give an empty path.
pub fn relative(from: &Path, to: &Path) -> Option<PathBuf> {
    lexical(to).strip_prefix(lexical(from)).ok().map(Path::to_path_buf)
}

pub fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

pub fn file_name(path: &Path) -> String {
    path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}

/// 📏️ The logical bytes below a path; links count as themselves and unreadable nodes as zero.
pub fn path_bytes(path: &Path) -> u64 {
    let Ok(state) = std::fs::symlink_metadata(path) else { return 0 };
    if state.file_type().is_symlink() || state.is_file() { return state.len(); }
    if !state.is_dir() { return 0; }
    std::fs::read_dir(path).map(|entries| entries.flatten().map(|entry| path_bytes(&entry.path())).sum()).unwrap_or(0)
}

pub fn ends_with_ascii(name: &str, ascii: &str) -> bool {
    name.ends_with(ascii)
}

pub fn is_misplaced_repo_dir(name: &str) -> bool {
    ends_with_ascii(name, "repo") && name != REPO_META
}

pub fn is_misplaced_tickets_dir(name: &str) -> bool {
    ends_with_ascii(name, "tickets") && name != TICKETS
}

pub fn is_cargo_target_dir_name(name: &str) -> bool {
    name == "target" || name.starts_with("target-")
}

pub fn is_build_artifact_dir_name(name: &str) -> bool {
    matches!(name, "target" | "dist" | "build" | "out") || is_cargo_target_dir_name(name)
}

/// 🏷️ Cargo stamps every target and build dir with `CACHEDIR.TAG`.
pub fn is_cargo_target_dir(path: &Path, name: &str) -> bool {
    is_cargo_target_dir_name(name) && path.join("CACHEDIR.TAG").exists()
}

pub fn is_semio_root_name(name: &str) -> bool {
    name == SEMIO_ROOT || (name.starts_with(".\u{1F9EC}") && name.ends_with("semio"))
}

pub fn is_root_transient_name(name: &str) -> bool {
    name == ".w-g3-ticket" || (name.starts_with(".generation3d-") && name.ends_with("-link") && name.len() > ".generation3d--link".len())
}

/// 🪟️ Whether a path component is forbidden on Windows file systems.
pub fn is_windows_illegal_name(name: &str) -> bool {
    if name.is_empty() { return true; }
    if name == "." || name == ".." { return false; }
    if name.trim().is_empty() || name.ends_with(' ') || name.ends_with('.') || name.starts_with(' ') { return true; }
    if name.chars().any(|character| matches!(character, '<' | '>' | ':' | '"' | '|' | '?' | '*') || (character as u32) < 0x20) { return true; }
    let stem = name.split('.').next().unwrap_or_default().to_lowercase();
    let numbered = |prefix: &str| stem.strip_prefix(prefix).is_some_and(|rest| { let mut chars = rest.chars(); matches!(chars.next(), Some('1'..='9' | '\u{B9}' | '\u{B2}' | '\u{B3}')) && chars.next().is_none() });
    matches!(stem.as_str(), "con" | "prn" | "aux" | "nul") || numbered("com") || numbered("lpt")
}

pub fn is_ticket_generated_output_dir(name: &str) -> bool {
    GENERATED_DIRS.contains(&name) || PROBE_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
}

/// 🏪️ The enforcing storage partitions and their control directory.
pub fn managed_storage_prefixes(root: &Path) -> Vec<PathBuf> {
    let policy: serde_json::Value = serde_json::from_str(STORAGE_POLICY).expect("storage policy");
    let mut prefixes: Vec<PathBuf> = policy["partitions"].as_object().into_iter().flatten().filter_map(|(_, partition)| partition["directory"].as_str()).map(|directory| resolve(root, Path::new(directory))).collect();
    prefixes.push(resolve(root, Path::new(".cache/b/c")));
    prefixes
}

pub fn protected_prefixes(root: &Path) -> Vec<PathBuf> {
    let semio = root.join(SEMIO_ROOT);
    let mut prefixes = vec![semio.join(MAP), semio.join(HUB), semio.join(SPACE), semio.join(REPO_META).join(CACHE)];
    prefixes.extend(managed_storage_prefixes(root));
    prefixes.iter().map(|prefix| lexical(prefix)).collect()
}

pub fn is_protected(path: &Path, prefixes: &[PathBuf]) -> bool {
    let resolved = lexical(path);
    prefixes.iter().any(|prefix| resolved.starts_with(prefix))
}

pub fn intersects_protected(path: &Path, prefixes: &[PathBuf]) -> bool {
    let candidate = lexical(path);
    prefixes.iter().any(|prefix| candidate.starts_with(prefix) || prefix.starts_with(&candidate))
}

/// 🧲️ True when a path is a native image backing or its receipt directory or direct child.
pub fn is_native_image_path(path: &Path) -> bool {
    let holds = |directory: &Path| directory.join("image.json").exists() && ["fixed.dir", "fixed.dmg"].iter().any(|name| directory.join(name).exists());
    let resolved = lexical(path);
    if matches!(file_name(&resolved).as_str(), "fixed.dir" | "fixed.dmg") || holds(&resolved) { return true; }
    resolved.parent().is_some_and(|parent| parent != resolved && holds(parent))
}

pub fn ticket_manifest_is_closed(directory: &Path) -> bool {
    let path = directory.join(MANIFEST);
    kind_of(&path) == NodeKind::File
        && std::fs::read(&path).ok().and_then(|bytes| String::from_utf8(bytes).ok()).and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok()).is_some_and(|manifest| manifest.get("status").is_some_and(|status| status == "closed"))
}

pub fn is_ticket_folder_boundary(root: &Path, directory: &Path) -> bool {
    let Some(rest) = relative(root, directory) else { return false };
    let segments: Vec<String> = rest.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect();
    segments.iter().enumerate().any(|(index, name)| name.ends_with("tickets") && segments.len() - index - 1 == 4)
}

pub fn ticket_folder_for_path(root: &Path, path: &Path) -> Option<PathBuf> {
    let mut ancestor = path.parent()?.to_path_buf();
    loop {
        let local = relative(root, &ancestor)?;
        if local.as_os_str().is_empty() { return None; }
        if is_ticket_folder_boundary(root, &ancestor) { return Some(lexical(&ancestor)); }
        let parent = ancestor.parent()?.to_path_buf();
        if parent == ancestor { return None; }
        ancestor = parent;
    }
}

/// 🎫️ A generated-output directory of an open ticket holds live evidence: protects the candidate when it is, lies inside, or contains one.
pub fn open_ticket_generated_output_protection(root: &Path, candidate: &Path) -> Vec<PathBuf> {
    let target = resolve(root, candidate);
    if let Some(ticket) = ticket_folder_for_path(root, &target) {
        if !ticket_manifest_is_closed(&ticket) {
            let inside = relative(&ticket, &target).unwrap_or_default();
            if inside.components().any(|segment| is_ticket_generated_output_dir(&segment.as_os_str().to_string_lossy())) { return vec![target]; }
        }
    }
    if kind_of(&target) != NodeKind::Directory { return Vec::new(); }
    let mut stack = vec![target];
    while let Some(directory) = stack.pop() {
        let Some(names) = children(&directory) else { return vec![directory] };
        for name in names {
            let child = directory.join(&name);
            if kind_of(&child) != NodeKind::Directory { continue; }
            if is_ticket_generated_output_dir(&name) {
                if let Some(owner) = ticket_folder_for_path(root, &child) {
                    if !ticket_manifest_is_closed(&owner) { return vec![child]; }
                }
                continue;
            }
            stack.push(child);
        }
    }
    Vec::new()
}

/// 🔒️ A candidate inside the folder of a ticket that is not closed is protected whatever removes it and whatever it is (a build cache, a log, a generated folder): only closing that ticket prunes its own outputs.
pub fn open_ticket_protection(root: &Path, candidate: &Path) -> Vec<PathBuf> {
    let target = resolve(root, candidate);
    ticket_folder_for_path(root, &target).filter(|ticket| !ticket_manifest_is_closed(ticket)).into_iter().collect()
}

/// 🔗️ Whether a candidate lies inside a generated-output folder of a ticket, where a nested link is unlinked with its folder.
pub fn is_inside_ticket_generated_output(root: &Path, path: &Path) -> bool {
    ticket_folder_for_path(root, path).is_some_and(|ticket| relative(&ticket, path).unwrap_or_default().components().any(|segment| is_ticket_generated_output_dir(&segment.as_os_str().to_string_lossy())))
}

/// 🗑️ Rejects a removal intersecting any non-closed ticket, unsafe path, or unreadable subtree without following symlinks.
pub fn removal_protection(root: &Path, candidate: &Path, unlink_nested_links: bool) -> Vec<PathBuf> {
    let workspace = lexical(root);
    let target = resolve(&workspace, candidate);
    let Some(local) = relative(&workspace, &target).filter(|local| !local.as_os_str().is_empty()) else { return vec![target] };
    if intersects_protected(&target, &managed_storage_prefixes(&workspace)) || is_native_image_path(&target) { return vec![target]; }
    let mut protected: Vec<PathBuf> = Vec::new();
    let mut closed: Vec<PathBuf> = Vec::new();
    let mut ancestors: Vec<(PathBuf, NodeKind)> = vec![(workspace.clone(), NodeKind::Directory)];
    let inspect = |directory: &Path, protected: &mut Vec<PathBuf>, closed: &mut Vec<PathBuf>| {
        if !is_ticket_folder_boundary(&workspace, directory) && kind_of(&directory.join(MANIFEST)) == NodeKind::Missing { return; }
        if ticket_manifest_is_closed(directory) { closed.push(directory.to_path_buf()); } else if !protected.iter().any(|path| path == directory) { protected.push(directory.to_path_buf()); }
    };
    if kind_of(&workspace) != NodeKind::Directory { return vec![workspace]; }
    inspect(&workspace, &mut protected, &mut closed);
    let mut ancestor = workspace.clone();
    for segment in local.components() {
        ancestor = ancestor.join(segment);
        if is_native_image_path(&ancestor) { return vec![target]; }
        let kind = kind_of(&ancestor);
        if matches!(kind, NodeKind::Symlink | NodeKind::Missing | NodeKind::Unreadable) || (ancestor != target && kind != NodeKind::Directory) { return vec![ancestor]; }
        ancestors.push((ancestor.clone(), kind));
        if kind == NodeKind::Directory { inspect(&ancestor, &mut protected, &mut closed); }
    }
    if !protected.is_empty() { return protected; }
    let mut stack = if kind_of(&target) == NodeKind::Directory { vec![target.clone()] } else { Vec::new() };
    while let Some(directory) = stack.pop() {
        if is_native_image_path(&directory) { protected.push(target.clone()); continue; }
        inspect(&directory, &mut protected, &mut closed);
        if protected.contains(&directory) { continue; }
        let Some(names) = children(&directory) else {
            protected.push(directory);
            continue;
        };
        for name in names {
            if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\']) {
                protected.push(directory.clone());
                continue;
            }
            let child = directory.join(&name);
            match kind_of(&child) {
                NodeKind::Directory => stack.push(child),
                NodeKind::File if is_native_image_path(&child) => protected.push(target.clone()),
                NodeKind::File => {}
                NodeKind::Symlink if unlink_nested_links => {}
                _ => protected.push(child),
            }
        }
    }
    for (path, kind) in &ancestors { if kind_of(path) != *kind { protected.push(path.clone()); } }
    for directory in &closed { if kind_of(directory) != NodeKind::Directory || !ticket_manifest_is_closed(directory) { protected.push(directory.clone()); } }
    protected
}

fn utf16_length(text: &str) -> usize {
    text.encode_utf16().count()
}

fn locale_order(left: &str, right: &str) -> std::cmp::Ordering {
    left.to_lowercase().cmp(&right.to_lowercase()).then_with(|| right.cmp(left))
}

/// 👪️ Keeps the shallowest of nested removals: a parent removal absorbs its nested hits.
pub fn dedupe_prefer_shallowest(mut removals: Vec<Removal>) -> Vec<Removal> {
    removals.sort_by(|left, right| utf16_length(&left.path).cmp(&utf16_length(&right.path)).then_with(|| locale_order(&left.path, &right.path)));
    let mut kept: HashSet<String> = HashSet::new();
    let mut rows = Vec::new();
    for row in removals {
        let covered = kept.contains(&row.path) || row.path.match_indices('/').any(|(index, _)| kept.contains(&row.path[..index]));
        if covered { continue; }
        kept.insert(row.path.clone());
        rows.push(row);
    }
    rows
}

/// ➖️ Keeps the deepest path of nested removals so `target/` wins over year/month parents.
pub fn dedupe_prefer_deepest(mut removals: Vec<Removal>) -> Vec<Removal> {
    removals.sort_by(|left, right| utf16_length(&right.path).cmp(&utf16_length(&left.path)).then_with(|| locale_order(&left.path, &right.path)));
    let mut kept: Vec<Removal> = Vec::new();
    for row in removals {
        if kept.iter().any(|other| other.path == row.path || other.path.starts_with(&format!("{}/", row.path))) { continue; }
        kept.push(row);
    }
    kept
}

/// 🔎️ Cargo output roots whose `incremental` directories may be reclaimed.
pub fn rust_incremental_search_roots(root: &Path) -> Vec<PathBuf> {
    let workspace = lexical(root);
    let directories = crate::discovery::cargo_directories(&workspace);
    let cache = workspace.join(SEMIO_ROOT).join(REPO_META).join(CACHE).join("cargo");
    let mut inside: Vec<PathBuf> = Vec::new();
    for candidate in [cache, directories.0, directories.1] {
        let absolute = resolve(&workspace, &candidate);
        if !relative(&workspace, &absolute).is_some_and(|local| !local.as_os_str().is_empty()) || !is_real_directory(&absolute) || inside.contains(&absolute) { continue; }
        inside.push(absolute);
    }
    inside.iter().filter(|path| !inside.iter().any(|other| other != *path && path.starts_with(other))).cloned().collect()
}

/// 🛡️ True when a removal is exactly one rustc `incremental` directory, or one crate directory inside it, under a cargo output root.
pub fn is_rust_incremental_removal_path(root: &Path, path: &Path, search_roots: &[PathBuf]) -> bool {
    let resolved = resolve(root, path);
    let Some(local) = relative(root, &resolved).filter(|local| !local.as_os_str().is_empty()) else { return false };
    let parts: Vec<String> = local.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect();
    let Some(at) = parts.iter().rposition(|part| part == "incremental") else { return false };
    if parts.len() != at + 1 && parts.len() != at + 2 { return false; }
    search_roots.iter().any(|base| resolved.starts_with(lexical(base)))
}

/// 🔒️ True when rustc still has a `-working` session under this incremental directory or crate directory.
pub fn rust_incremental_has_working_session(path: &Path) -> bool {
    let own = file_name(path) == "incremental";
    let child_directories = |directory: &Path| -> Option<Vec<PathBuf>> {
        let mut found = Vec::new();
        for name in children(directory)? {
            if name.is_empty() || name == "." || name == ".." { return None; }
            let child = directory.join(name);
            match kind_of(&child) {
                NodeKind::Directory => found.push(child),
                NodeKind::Unreadable | NodeKind::Missing => return None,
                _ => {}
            }
        }
        Some(found)
    };
    let crates = if own { match child_directories(path) { Some(crates) => crates, None => return true } } else { vec![path.to_path_buf()] };
    crates.iter().any(|krate| match child_directories(krate) {
        None => true,
        Some(children) => children.iter().any(|child| file_name(child).ends_with("-working")),
    })
}

/// 🧼️ One rustc incremental crate directory with its measured size.
pub struct IncrementalCrate {
    pub name: String,
    pub bytes: u64,
    pub working: bool,
}

/// 📂️ Selects disposable rustc incremental paths once the profile cache exceeds `max_bytes`; a crate with a `-working` session stays.
pub fn select_huge_rust_incremental(path: &str, crates: &[IncrementalCrate], max_bytes: u64) -> Vec<String> {
    let base = path.replace('\\', "/").trim_end_matches('/').to_owned();
    let total: u64 = crates.iter().map(|krate| krate.bytes).sum();
    if total <= max_bytes { return Vec::new(); }
    let idle: Vec<&IncrementalCrate> = crates.iter().filter(|krate| !krate.working).collect();
    if idle.is_empty() { return Vec::new(); }
    if idle.len() == crates.len() { return vec![base]; }
    let mut selected: Vec<String> = idle.iter().map(|krate| format!("{base}/{}", krate.name)).collect();
    selected.sort_unstable();
    selected
}

/// 🧮️ Removes unsafe candidates before shallow deduplication so a protected parent cannot absorb eligible siblings.
pub fn project_removals(root: &Path, removals: Vec<Removal>, prefixes: &[PathBuf], on_protected: &mut dyn FnMut(&Path)) -> Vec<Removal> {
    let rows = removals.into_iter().filter(|row| {
        let absolute = resolve(root, Path::new(&row.path));
        if row.kind == Kind::CargoIncremental {
            let open = open_ticket_protection(root, &absolute);
            open.iter().for_each(|path| on_protected(path));
            let allowed = open.is_empty() && is_rust_incremental_removal_path(root, &absolute, &rust_incremental_search_roots(root));
            if !allowed && open.is_empty() { on_protected(&absolute); }
            return allowed;
        }
        if is_native_image_path(&absolute) {
            on_protected(&absolute);
            return false;
        }
        let open = open_ticket_generated_output_protection(root, &absolute);
        if !open.is_empty() {
            open.iter().for_each(|path| on_protected(path));
            return false;
        }
        let protected = if intersects_protected(&absolute, prefixes) { vec![absolute.clone()] } else { removal_protection(root, Path::new(&row.path), is_inside_ticket_generated_output(root, &absolute)) };
        protected.iter().for_each(|path| on_protected(path));
        protected.is_empty()
    }).collect();
    dedupe_prefer_shallowest(rows)
}
