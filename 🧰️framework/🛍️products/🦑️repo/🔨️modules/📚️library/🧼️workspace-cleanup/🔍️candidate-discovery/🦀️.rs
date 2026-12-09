//! 🔍️ Finds everything the cleaner may remove, class by class, before the protection gate judges it.
//!
//! @see ../🛡️protection/🦀️.rs

use crate::protection::*;
use crate::tools::{Control, Stop, Tools};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const BUILD_ARTIFACT_MAX_BYTES: u64 = 10 * 1024 * 1024 * 1024;
pub const OVERSIZED_IGNORED_FILE_MAX_BYTES: u64 = 100 * 1024 * 1024;
pub const GENERATED_OVERSIZED_FILE_BYTES: u64 = 5 * 1024 * 1024;
pub const GENERATED_OVERSIZED_FOLDER_BYTES: u64 = 10 * 1024 * 1024;
pub const GENERATED_LIVE_WRITER_MS: i128 = 600_000;
const LEASE_MAX_AGE_MS: i128 = 120_000;
const LEASE_DIRECTORY_PREFIX: &str = ".exact-cargo-laws-active-";

/// 🧭️ Everything a discovery needs: the workspace, the outside tools and the owner's control.
pub struct Scan<'a> {
    pub root: &'a Path,
    pub tools: &'a dyn Tools,
    pub control: &'a Control<'a>,
    pub now_ms: i128,
}

/// 🚶️ What a directory walk does with one directory.
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Visit {
    Enter,
    Skip,
}

impl Scan<'_> {
    /// 🚶️ Visits every real directory below `start` depth-first, never following links.
    pub fn walk_dirs(&self, start: &Path, visit: &mut dyn FnMut(&Path, &str) -> Result<Visit, Stop>) -> Result<(), Stop> {
        let mut stack = vec![start.to_path_buf()];
        let mut visited = 0usize;
        while let Some(directory) = stack.pop() {
            self.control.check()?;
            let Some(names) = children(&directory) else { continue };
            for name in names {
                let path = directory.join(&name);
                if !is_real_directory(&path) { continue; }
                visited += 1;
                if visited % 20_000 == 0 { (self.control.progress)(&format!("[clean progress] {visited} directories scanned")); }
                if visit(&path, &name)? == Visit::Enter { stack.push(path); }
            }
        }
        Ok(())
    }

    fn git(&self, args: &[&str], timeout: Duration) -> Option<Vec<String>> {
        self.tools.git_paths(self.root, args, timeout, self.control.cancelled)
    }
}

fn skipped_name(name: &str) -> bool {
    name == "node_modules" || name == ".git" || name == CACHE || name == MAP || name == HUB || name == SPACE
}

fn row(root: &Path, kind: Kind, path: &Path, bytes: u64) -> Removal {
    let local = relative(root, path).map(|path| text(&path)).unwrap_or_default();
    Removal { kind, path: if local.is_empty() { ".".to_owned() } else { local }, bytes }
}

pub fn collect_misplaced(scan: &Scan<'_>, prefixes: &[PathBuf]) -> Result<Vec<Removal>, Stop> {
    let mut out: Vec<Removal> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut push = |path: &Path, out: &mut Vec<Removal>| {
        if intersects_protected(path, prefixes) || !seen.insert(path.to_path_buf()) { return; }
        out.push(row(scan.root, Kind::Misplaced, path, path_bytes(path)));
    };
    let root_misplaced = scan.root.join(REPO_META);
    if root_misplaced.exists() { push(&root_misplaced, &mut out); }
    scan.walk_dirs(scan.root, &mut |path, name| {
        if skipped_name(name) || is_build_artifact_dir_name(name) { return Ok(Visit::Skip); }
        if !is_semio_root_name(name) { return Ok(Visit::Enter); }
        let Some(kids) = children(path) else { return Ok(Visit::Skip) };
        let mut found: Vec<PathBuf> = Vec::new();
        for kid in kids {
            let kid_path = path.join(&kid);
            if !is_real_directory(&kid_path) { continue; }
            if is_misplaced_repo_dir(&kid) { found.push(kid_path.clone()); }
            if kid == REPO_META {
                for tickets in children(&kid_path).unwrap_or_default() {
                    if is_misplaced_tickets_dir(&tickets) && is_real_directory(&kid_path.join(&tickets)) { found.push(kid_path.join(&tickets)); }
                }
            }
        }
        for item in found { push(&item, &mut out); }
        Ok(Visit::Skip)
    })?;
    Ok(out)
}

pub fn collect_root_transient(scan: &Scan<'_>, prefixes: &[PathBuf]) -> Vec<Removal> {
    children(scan.root).unwrap_or_default().into_iter().filter(|name| is_root_transient_name(name)).map(|name| scan.root.join(name)).filter(|path| !intersects_protected(path, prefixes)).map(|path| row(scan.root, Kind::RootTransient, &path, path_bytes(&path))).collect()
}

pub fn discover_ticket_roots(scan: &Scan<'_>) -> Result<Vec<PathBuf>, Stop> {
    let mut roots = Vec::new();
    scan.walk_dirs(scan.root, &mut |path, name| {
        if skipped_name(name) || is_build_artifact_dir_name(name) { return Ok(Visit::Skip); }
        if name == TICKETS {
            roots.push(path.to_path_buf());
            return Ok(Visit::Skip);
        }
        Ok(Visit::Enter)
    })?;
    Ok(roots)
}

/// 📂 Individual ticket slug folders (`…/YY/MM/DD/SLUG`), never year/month/day parents.
pub fn discover_ticket_folders(scan: &Scan<'_>, tickets_root: &Path) -> Result<Vec<PathBuf>, Stop> {
    let mut folders = Vec::new();
    scan.walk_dirs(tickets_root, &mut |path, _| {
        let depth = relative(tickets_root, path).map_or(0, |local| local.components().count());
        if depth == 4 { folders.push(path.to_path_buf()); return Ok(Visit::Skip); }
        Ok(if depth > 4 { Visit::Skip } else { Visit::Enter })
    })?;
    Ok(folders)
}

fn modified_ms(path: &Path) -> Option<i128> {
    let elapsed = std::fs::symlink_metadata(path).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH);
    Some(match elapsed { Ok(after) => after.as_millis() as i128, Err(before) => -(before.duration().as_millis() as i128) })
}

fn fresh(path: &Path, now: i128, limit: i128) -> bool {
    modified_ms(path).is_some_and(|modified| now - modified <= limit && modified - now <= 5_000)
}

/// 🛡️ Recognizes fresh process-bound output of exact Cargo and managed verification owners.
pub fn generated_output_has_live_lease(tools: &dyn Tools, root: &Path, now: i128) -> bool {
    let mut stack = vec![(root.to_path_buf(), 0u8)];
    while let Some((directory, depth)) = stack.pop() {
        let Some(names) = children(&directory) else { continue };
        for name in names {
            let path = directory.join(&name);
            if name == "state.json" && text(&directory).contains(&format!("{}managed-verification{}", std::path::MAIN_SEPARATOR, std::path::MAIN_SEPARATOR)) {
                let alive = (|| -> Option<bool> {
                    let state = std::fs::symlink_metadata(&path).ok().filter(|state| state.is_file() && state.len() <= 65_536)?;
                    let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).ok()?).ok()?;
                    let status = manifest["status"].as_str()?;
                    let pid = manifest["pid"].as_u64().filter(|pid| *pid >= 1)?;
                    if !matches!(status, "scheduled" | "running") { return None; }
                    let output = if status == "scheduled" { path.clone() } else { directory.join("output.log") };
                    let _ = state;
                    std::fs::symlink_metadata(&output).ok().filter(|file| file.is_file())?;
                    if !fresh(&output, now, LEASE_MAX_AGE_MS) { return None; }
                    tools.process_alive(pid).filter(|alive| *alive)
                })();
                if alive == Some(true) { return true; }
                continue;
            }
            if !is_real_directory(&path) { continue; }
            if name.starts_with(LEASE_DIRECTORY_PREFIX) {
                let manifest_path = path.join("lease.json");
                let alive = (|| -> Option<bool> {
                    let state = std::fs::symlink_metadata(&manifest_path).ok().filter(|state| state.is_file() && state.len() <= 128)?;
                    let _ = state;
                    if !fresh(&manifest_path, now, LEASE_MAX_AGE_MS) { return None; }
                    let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(&manifest_path).ok()?).ok()?;
                    let pid = manifest["pid"].as_u64().filter(|pid| *pid >= 1 && manifest["version"] == 1)?;
                    tools.process_alive(pid).filter(|alive| *alive)
                })();
                if alive == Some(true) { return true; }
            } else if depth < 4 {
                stack.push((path, depth + 1));
            }
        }
    }
    false
}

/// 🎚️ Which part of an eligible generated folder is removed.
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Selection {
    Oversized,
    Generated,
}

/// 🗑️ One planned removal below a generated folder.
pub struct GeneratedRemoval {
    pub path: PathBuf,
    pub directory: bool,
    pub bytes: u64,
}

/// ⏭️ Why a whole generated folder is left alone.
#[derive(Debug, PartialEq, Eq)]
pub enum GeneratedSkip {
    LiveWriter,
    SymlinkRoot,
    NotDirectory,
    TrackedUnknown,
}

/// 🧮️ Plans the removal below one generated folder: never a link, never a tracked file, never a folder holding one, nothing while a file is younger than the live-writer window.
pub fn plan_generated_directory(scan: &Scan<'_>, generated: &Path, selection: Selection) -> Result<Result<Vec<GeneratedRemoval>, GeneratedSkip>, Stop> {
    match kind_of(generated) {
        NodeKind::Missing => return Ok(Ok(Vec::new())),
        NodeKind::Symlink => return Ok(Err(GeneratedSkip::SymlinkRoot)),
        NodeKind::Directory => {}
        _ => return Ok(Err(GeneratedSkip::NotDirectory)),
    }
    let slash = |path: &Path| relative(scan.root, path).map(|local| text(&local).replace(std::path::MAIN_SEPARATOR, "/")).unwrap_or_default();
    let Some(known) = scan.git(&["--cached", "--", &slash(generated)], Duration::from_secs(120)) else { return Ok(Err(GeneratedSkip::TrackedUnknown)) };
    let known: HashSet<String> = known.into_iter().collect();
    let mut directories = vec![generated.to_path_buf()];
    let mut files: Vec<(PathBuf, u64, bool)> = Vec::new();
    let mut newest = i128::MIN;
    let mut index = 0;
    while index < directories.len() {
        scan.control.check()?;
        let directory = directories[index].clone();
        index += 1;
        let names = children(&directory).ok_or_else(|| Stop::Failed(format!("read {}", directory.display())))?;
        for name in names {
            let path = directory.join(name);
            match kind_of(&path) {
                NodeKind::Directory => directories.push(path),
                NodeKind::File => {
                    let size = std::fs::symlink_metadata(&path).map_or(0, |state| state.len());
                    newest = newest.max(modified_ms(&path).unwrap_or(i128::MIN));
                    let tracked = known.contains(&slash(&path));
                    files.push((path, size, tracked));
                }
                _ => {}
            }
        }
    }
    if !files.is_empty() && scan.now_ms - newest < GENERATED_LIVE_WRITER_MS { return Ok(Err(GeneratedSkip::LiveWriter)); }
    let everything = selection == Selection::Generated;
    let mut bytes: std::collections::HashMap<PathBuf, u64> = std::collections::HashMap::new();
    let mut holds_tracked: HashSet<PathBuf> = HashSet::new();
    for (path, size, tracked) in &files {
        let mut folder = path.parent();
        while let Some(current) = folder {
            *bytes.entry(current.to_path_buf()).or_default() += size;
            if *tracked { holds_tracked.insert(current.to_path_buf()); }
            if current == generated { break; }
            folder = current.parent();
        }
    }
    directories.sort_by(|left, right| left.components().count().cmp(&right.components().count()).then_with(|| left.as_os_str().as_encoded_bytes().cmp(right.as_os_str().as_encoded_bytes())));
    let mut removals = Vec::new();
    let mut removed: Vec<PathBuf> = Vec::new();
    for folder in &directories {
        if (folder == generated && !everything) || removed.iter().any(|path| folder.starts_with(path)) || holds_tracked.contains(folder) { continue; }
        let size = bytes.get(folder).copied().unwrap_or(0);
        if everything || size > GENERATED_OVERSIZED_FOLDER_BYTES {
            removed.push(folder.clone());
            removals.push(GeneratedRemoval { path: folder.clone(), directory: true, bytes: size });
        }
    }
    for (path, size, tracked) in files {
        if removed.iter().any(|folder| path.starts_with(folder)) || tracked { continue; }
        if everything || size > GENERATED_OVERSIZED_FILE_BYTES { removals.push(GeneratedRemoval { path, directory: false, bytes: size }); }
    }
    Ok(Ok(removals))
}

pub fn ticket_generated_output_removals(scan: &Scan<'_>, ticket: &Path, prefixes: &[PathBuf]) -> Result<Vec<Removal>, Stop> {
    let mut out = Vec::new();
    if !ticket_manifest_is_closed(ticket) { return Ok(out); }
    let applicable: Vec<PathBuf> = prefixes.iter().filter(|prefix| lexical(prefix) != lexical(ticket)).cloned().collect();
    scan.walk_dirs(ticket, &mut |path, name| {
        if !is_ticket_generated_output_dir(name) { return Ok(Visit::Enter); }
        if intersects_protected(path, &applicable) || is_protected(path, &applicable) || generated_output_has_live_lease(scan.tools, path, scan.now_ms) { return Ok(Visit::Skip); }
        match plan_generated_directory(scan, path, Selection::Generated) {
            Ok(Ok(removals)) => out.extend(removals.into_iter().map(|removal| row(scan.root, Kind::TicketGenerated, &removal.path, removal.bytes))),
            Ok(Err(_)) => {}
            Err(stop) => return Err(stop),
        }
        Ok(Visit::Skip)
    })?;
    Ok(out)
}

pub fn oversized_ignored_removals(scan: &Scan<'_>, prefixes: &[PathBuf]) -> Vec<Removal> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for raw in scan.git(&["--others", "-i", "--exclude-standard", "--directory"], Duration::from_secs(900)).unwrap_or_default() {
        let relative_path = raw.trim_end_matches('/').to_owned();
        if relative_path.is_empty() || seen.contains(&relative_path) { continue; }
        if (relative_path.starts_with("node_modules/") || relative_path.contains("/node_modules/")) && !relative_path.starts_with("node_modules/.cache/") { continue; }
        let path = scan.root.join(&relative_path);
        if ticket_folder_for_path(scan.root, &path).is_some() || intersects_protected(&path, prefixes) { continue; }
        if is_native_image_path(&path) || !open_ticket_generated_output_protection(scan.root, &path).is_empty() { continue; }
        let Ok(state) = std::fs::symlink_metadata(&path) else { continue };
        if state.is_dir() || state.len() <= OVERSIZED_IGNORED_FILE_MAX_BYTES { continue; }
        seen.insert(relative_path.clone());
        out.push(Removal { kind: Kind::Gitignore, path: relative_path, bytes: state.len() });
    }
    out
}

pub fn collect_windows_illegal(scan: &Scan<'_>, prefixes: &[PathBuf]) -> Result<Vec<Removal>, Stop> {
    let mut out = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut stack = vec![scan.root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        scan.control.check()?;
        for name in children(&directory).unwrap_or_default() {
            if name == ".git" || name == "node_modules" || name == CACHE || name == MAP || name == HUB || name == SPACE || is_build_artifact_dir_name(&name) { continue; }
            let path = directory.join(&name);
            if intersects_protected(&path, prefixes) { continue; }
            if is_windows_illegal_name(&name) {
                if seen.insert(path.clone()) { out.push(row(scan.root, Kind::WindowsIllegal, &path, path_bytes(&path))); }
                continue;
            }
            if is_real_directory(&path) { stack.push(path); }
        }
    }
    for file in scan.git(&["--cached"], Duration::from_secs(60)).unwrap_or_default() {
        if file.split('/').any(is_windows_illegal_name) {
            let path = scan.root.join(&file);
            if !intersects_protected(&path, prefixes) && seen.insert(path.clone()) { out.push(Removal { kind: Kind::WindowsIllegal, path: file, bytes: path_bytes(&path) }); }
        }
    }
    Ok(out)
}

fn config_directory(text: &str, key: &str) -> Option<String> {
    let mut in_build = false;
    for line in text.lines() {
        let line = line.trim();
        if let Some(table) = line.strip_prefix('[') { in_build = table.trim_end_matches(']').trim() == "build"; continue; }
        let Some((name, value)) = line.split_once('=').filter(|_| in_build) else { continue };
        if name.trim() != key { continue; }
        let value = value.trim();
        let quote = value.chars().next().filter(|quote| matches!(quote, '"' | '\''))?;
        return value[1..].split(quote).next().map(str::to_owned);
    }
    None
}

/// 🧭️ Cargo's effective `(target, build)` directories: environment over the repository `.cargo/config.toml`.
pub fn cargo_directories(root: &Path) -> (PathBuf, PathBuf) {
    let environment = |name: &str| std::env::var(name).ok();
    let configuration = std::fs::read_to_string(root.join(".cargo").join("config.toml")).unwrap_or_default();
    let target = resolve(root, Path::new(&environment("CARGO_TARGET_DIR").or_else(|| environment("CARGO_BUILD_TARGET_DIR")).or_else(|| config_directory(&configuration, "target-dir")).unwrap_or_else(|| "target".to_owned())));
    let build = environment("CARGO_BUILD_BUILD_DIR").or_else(|| config_directory(&configuration, "build-dir")).map_or_else(|| target.clone(), |directory| resolve(root, Path::new(&directory)));
    (target, build)
}

const INCREMENTAL_HEAVY: [&str; 3] = ["build", "deps", ".fingerprint"];

fn incremental_bytes(scan: &Scan<'_>, path: &Path) -> u64 {
    scan.tools.disk_usage(path).unwrap_or_else(|| path_bytes(path))
}

fn incremental_directory_removals(scan: &Scan<'_>, incremental: &Path, max_bytes: u64) -> Vec<Removal> {
    let Some(entries) = children(incremental) else { return Vec::new() };
    let mut crates: Vec<IncrementalCrate> = Vec::new();
    for name in entries {
        let krate = incremental.join(&name);
        if !is_real_directory(&krate) { continue; }
        let Some(kids) = children(&krate) else { continue };
        let directories: Vec<String> = kids.into_iter().filter(|kid| is_real_directory(&krate.join(kid))).collect();
        let working = directories.iter().any(|kid| kid.ends_with("-working"));
        let session = directories.iter().any(|kid| kid.starts_with("s-") && !kid.ends_with(".lock"));
        if session { crates.push(IncrementalCrate { name, bytes: 0, working }); }
    }
    if crates.is_empty() { return Vec::new(); }
    let path = relative(scan.root, incremental).map(|local| text(&local).replace(std::path::MAIN_SEPARATOR, "/")).unwrap_or_default();
    let measured: Vec<IncrementalCrate> = if crates.iter().any(|krate| krate.working) {
        crates.into_iter().map(|krate| IncrementalCrate { bytes: incremental_bytes(scan, &incremental.join(&krate.name)), ..krate }).collect()
    } else {
        vec![IncrementalCrate { name: "profile".to_owned(), bytes: incremental_bytes(scan, incremental), working: false }]
    };
    let total: u64 = measured.iter().map(|krate| krate.bytes).sum();
    select_huge_rust_incremental(&path, &measured, max_bytes).into_iter().map(|item| {
        let bytes = if item == path { total } else { measured.iter().find(|krate| item.rsplit('/').next() == Some(krate.name.as_str())).map_or(0, |krate| krate.bytes) };
        Removal { kind: Kind::CargoIncremental, path: item.replace('/', std::path::MAIN_SEPARATOR_STR), bytes }
    }).collect()
}

/// 🦀️ Reclaims rustc `incremental` directories larger than `max_bytes` under cargo output roots; in-progress `-working` sessions stay.
pub fn collect_rust_incremental_removals(scan: &Scan<'_>, max_bytes: u64) -> Result<Vec<Removal>, Stop> {
    let mut out: Vec<Removal> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    for search_root in rust_incremental_search_roots(scan.root) {
        let mut stack = vec![(search_root.clone(), 0u8)];
        while let Some((directory, depth)) = stack.pop() {
            scan.control.check()?;
            for name in children(&directory).unwrap_or_default() {
                if name == "node_modules" || name == ".git" { continue; }
                let path = directory.join(&name);
                if !is_real_directory(&path) { continue; }
                if name == "incremental" {
                    for removal in incremental_directory_removals(scan, &path, max_bytes) {
                        if seen.insert(resolve(scan.root, Path::new(&removal.path))) { out.push(removal); }
                    }
                    continue;
                }
                if depth >= 8 || (INCREMENTAL_HEAVY.contains(&name.as_str()) && path.parent() != Some(search_root.as_path())) { continue; }
                stack.push((path, depth + 1));
            }
        }
    }
    Ok(out)
}

pub fn build_artifact_removals(scan: &Scan<'_>, prefixes: &[PathBuf]) -> Result<Vec<Removal>, Stop> {
    let mut out = Vec::new();
    scan.walk_dirs(scan.root, &mut |path, name| {
        if skipped_name(name) || name == TICKETS || is_protected(path, prefixes) { return Ok(Visit::Skip); }
        if is_build_artifact_dir_name(name) {
            if intersects_protected(path, prefixes) { return Ok(Visit::Skip); }
            let bytes = path_bytes(path);
            if is_cargo_target_dir(path, name) || bytes > BUILD_ARTIFACT_MAX_BYTES { out.push(row(scan.root, Kind::BuildArtifact, path, bytes)); }
            return Ok(Visit::Skip);
        }
        Ok(Visit::Enter)
    })?;
    Ok(out)
}
