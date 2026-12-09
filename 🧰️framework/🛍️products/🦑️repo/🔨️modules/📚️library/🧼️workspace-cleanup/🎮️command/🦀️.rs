//! 🎮️ `repo clean`: decodes the closed command, runs the cleaning and prints its report; owner-specific modes delegate to their owners.
//!
//! @see ../../../../../../.agents/skills/clean/SKILL.md

use crate::discovery::Scan;
use crate::empty_folders::collect_empty_folder_removals;
use crate::marker_only_folders::{collect_marker_only_folder_removals, load_marker_filenames};
use crate::protection::*;
use crate::removal::{remove_path, run_workspace_clean};
use crate::tools::{Control, Stop, Tools};
use serde_json::Value;
use std::path::{Path, PathBuf};

const LIBRARY: &str = "\u{1F9F0}\u{FE0F}framework/\u{1F6CD}\u{FE0F}products/\u{1F991}\u{FE0F}repo/\u{1F528}\u{FE0F}modules/\u{1F4DA}\u{FE0F}library";
const SCRIPT: &str = "\u{1F4DC}\u{FE0F}script.ts";
const COVERAGE: &str = "\u{1F4CA}\u{FE0F}metrics";
const TAXONOMY: &str = "\u{1F523}\u{FE0F}taxonomy.json";
const CLEANUP: &str = "\u{1F9FC}\u{FE0F}workspace-cleanup";
const CACHING: &str = "\u{26A1}\u{FE0F}caching";
const TEXTS: &str = include_str!("../📖️texts/🔣️.json");

/// 🧭️ What one `clean` invocation does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Workspace,
    Taxonomy,
    Test,
    Coverage,
    EmptyFolders,
    MarkerOnlyFolders,
}

/// 📥️ The decoded command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub mode: Mode,
    pub dry: bool,
    pub arguments: Vec<String>,
}

/// 🏁️ How a cleaning ended.
pub type Outcome = Result<i32, Stop>;

/// 🗣️ A catalog text in one language, English where the language is unknown.
pub fn message(key: &str, language: &str) -> String {
    let texts: Value = serde_json::from_str(TEXTS).expect("cleanup texts");
    texts[key][language].as_str().or_else(|| texts[key]["en"].as_str()).unwrap_or(key).to_owned()
}

/// 🗣️ A progress line with its phase named in the requested language.
pub fn progress_text(line: &str, language: &str) -> String {
    match line.strip_prefix("[clean progress] ") {
        Some(phase) if message(&format!("progress.{phase}"), "en") != format!("progress.{phase}") => format!("[clean progress] {}", message(&format!("progress.{phase}"), language)),
        _ => line.to_owned(),
    }
}

/// 🧭️ Decodes the complete command before observing or changing anything.
pub fn parse_entry(segments: &[String], language: &str) -> Result<Entry, String> {
    let marker = |value: &str| value == "--dry" || value == "dry";
    let closed = || message("closedCommand", language);
    let Some(first) = segments.first() else { return Ok(Entry { mode: Mode::Workspace, dry: false, arguments: Vec::new() }) };
    if first == "taxonomy" || first == "test" {
        return Ok(Entry { mode: if first == "test" { Mode::Test } else { Mode::Taxonomy }, dry: false, arguments: segments[1..].to_vec() });
    }
    let (mode, tail) = if marker(first) { ("workspace", segments) } else { (first.as_str(), &segments[1..]) };
    let mode = match mode {
        "workspace" => Mode::Workspace,
        "coverage" => Mode::Coverage,
        "empty-folders" => Mode::EmptyFolders,
        "marker-only-folders" => Mode::MarkerOnlyFolders,
        _ => return Err(closed()),
    };
    if tail.len() > 1 || tail.iter().any(|value| !marker(value)) { return Err(closed()); }
    Ok(Entry { mode, dry: tail.len() == 1, arguments: Vec::new() })
}

/// 🔎️ Whether a command line starts an Nx build of a Semio Tech target.
pub fn is_active_build(command: &str) -> bool {
    let bytes = command.as_bytes();
    command.match_indices("nx").any(|(start, _)| {
        let boundary = start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let mut rest = &command[start + 2..];
        rest = rest.strip_prefix(".js").unwrap_or(rest);
        rest = rest.strip_prefix(['"', '\'']).unwrap_or(rest);
        let spaced = rest.trim_start();
        if !boundary || spaced.len() == rest.len() { return false; }
        let Some(after_run) = spaced.strip_prefix("run") else { return false };
        let target = after_run.trim_start();
        target.len() != after_run.len() && target.strip_prefix(['"', '\'']).unwrap_or(target).starts_with("@semio-tech/")
    })
}

fn counted(rows: &[Removal], kind: Kind) -> (usize, u64) {
    let selected: Vec<&Removal> = rows.iter().filter(|row| row.kind == kind).collect();
    (selected.len(), selected.iter().map(|row| row.bytes).sum())
}

fn library(root: &Path) -> PathBuf {
    root.join(LIBRARY)
}

fn apply_folders(scan: &Scan<'_>, label: &str, rows: &[Removal], prefixes: &[PathBuf], dry: bool, blocked: &mut Vec<String>, out: &mut dyn FnMut(&str)) -> Result<(u64, usize), Stop> {
    let (mut bytes, mut count) = (0, 0);
    for row in rows {
        scan.control.check()?;
        if remove_path(scan, &resolve(scan.root, Path::new(&row.path)), dry, prefixes, false, false)? {
            bytes += row.bytes;
            count += 1;
            if label == "empty-folders" { out(&format!("[clean empty-folders] {} {} ({})", if dry { "would-remove" } else { "removed" }, row.path, row.bytes)); }
        } else {
            blocked.push(row.path.clone());
        }
    }
    Ok((bytes, count))
}

/// 🧼️ Runs one decoded command; every line of the report goes through `out`.
pub fn run(root: &Path, entry: &Entry, tools: &dyn Tools, control: &Control<'_>, language: &str, now_ms: i128, out: &mut dyn FnMut(&str)) -> Outcome {
    let scan = Scan { root, tools, control, now_ms };
    let dry = entry.dry;
    let state = if dry { "dry-run" } else { "applied" };
    let verb = if dry { "would-remove" } else { "removed" };
    match entry.mode {
        Mode::Taxonomy => {
            let mut arguments = vec!["taxonomy".to_owned()];
            arguments.extend(entry.arguments.iter().cloned());
            Ok(tools.run_script(&library(root).join(CLEANUP).join(SCRIPT), &arguments, root))
        }
        Mode::Test => {
            let text = std::fs::read_to_string(library(root).join(TAXONOMY)).map_err(|error| Stop::Failed(error.to_string()))?;
            let taxonomy: Value = serde_json::from_str(&text).map_err(|error| Stop::Failed(error.to_string()))?;
            let domain = taxonomy["testDomainPath"].as_str().filter(|domain| !domain.is_empty()).ok_or_else(|| Stop::Failed(message("noTestDomain", language)))?;
            let mut arguments = vec!["clean".to_owned()];
            arguments.extend(entry.arguments.iter().cloned());
            Ok(tools.run_script(&root.join(domain).join(SCRIPT), &arguments, &root.join(domain)))
        }
        Mode::Coverage => {
            let mut removed = Vec::new();
            for kind in ["js", "rust", "go", "py", "dotnet"] {
                let directory = root.join(SEMIO_ROOT).join(REPO_META).join(COVERAGE).join("coverage").join(kind);
                std::fs::create_dir_all(&directory).map_err(|error| Stop::Failed(format!("{}: {error}", directory.display())))?;
                removed.push(relative(root, &directory).map(|local| text(&local)).unwrap_or_default());
                if !dry { std::fs::remove_dir_all(&directory).map_err(|error| Stop::Failed(format!("{}: {error}", directory.display())))?; }
            }
            out(&format!("[clean coverage] {state} removals={}", removed.len()));
            removed.iter().for_each(|path| out(&format!("[clean coverage] {verb} {path}")));
            Ok(0)
        }
        Mode::MarkerOnlyFolders => {
            let prefixes = protected_prefixes(root);
            let names = load_marker_filenames(root)?;
            let pending = collect_marker_only_folder_removals(&scan, &prefixes, &names)?;
            let mut blocked: Vec<String> = Vec::new();
            let removals = project_removals(root, pending, &prefixes, &mut |path| blocked.push(text(path)));
            let (bytes, _) = apply_folders(&scan, "marker-only-folders", &removals, &prefixes, dry, &mut blocked, out)?;
            out(&format!("[clean marker-only-folders] {state} removals={} bytes={bytes}", removals.len()));
            removals.iter().for_each(|row| out(&format!("[clean marker-only-folders] {verb} {} ({})", row.path, row.bytes)));
            blocked.iter().for_each(|path| out(&format!("[clean marker-only-folders] protected {path}")));
            Ok(0)
        }
        Mode::EmptyFolders => {
            let prefixes = protected_prefixes(root);
            let (mut total_bytes, mut total) = (0u64, 0usize);
            let mut blocked: Vec<String> = Vec::new();
            loop {
                let pending = collect_empty_folder_removals(&scan, &prefixes)?;
                if pending.is_empty() { break; }
                let removals = project_removals(root, pending, &prefixes, &mut |path| blocked.push(text(path)));
                let (bytes, count) = apply_folders(&scan, "empty-folders", &removals, &prefixes, dry, &mut blocked, out)?;
                total_bytes += bytes;
                total += count;
                if count == 0 || dry { break; }
            }
            out(&format!("[clean empty-folders] {state} removals={total} bytes={total_bytes}"));
            blocked.iter().for_each(|path| out(&format!("[clean empty-folders] protected {path}")));
            Ok(0)
        }
        Mode::Workspace => {
            let report = run_workspace_clean(&scan, dry, RUST_INCREMENTAL_MAX_BYTES)?;
            let total: u64 = report.removals.iter().map(|row| row.bytes).sum();
            out(&format!("[clean] {state} removals={} bytes={total}", report.removals.len()));
            for kind in [Kind::Misplaced, Kind::RootTransient, Kind::Gitignore, Kind::TicketGenerated, Kind::BuildArtifact, Kind::CargoIncremental, Kind::WindowsIllegal] {
                let (count, bytes) = counted(&report.removals, kind);
                out(&format!("[clean] {}: {count} (bytes={bytes})", kind.as_str()));
            }
            report.removals.iter().for_each(|row| out(&format!("[clean] {verb} {} {} ({})", row.kind.as_str(), row.path, row.bytes)));
            report.skipped_protected.iter().for_each(|path| out(&format!("[clean] protected {path}")));
            if !dry {
                let code = tools.run_script(&library(root).join(CLEANUP).join(SCRIPT), &["dependency-preservations".to_owned()], root);
                if code != 0 { return Ok(code); }
            }
            let Some(processes) = tools.process_commands() else {
                out(&format!("[clean] {}", message("processTableUnreadable", language)));
                return Ok(0);
            };
            if processes.iter().any(|command| is_active_build(command)) {
                out(&format!("[clean] {}", message("activeBuild", language)));
                return Ok(0);
            }
            let caching = library(root).join(CACHING);
            let arguments: Vec<String> = ["cache-prune"].into_iter().chain(dry.then_some("--dry-run")).map(str::to_owned).collect();
            let code = tools.run_script(&caching.join(SCRIPT), &arguments, &caching);
            if code != 0 { return Ok(code); }
            out(&format!("[clean] cache-prune ok {}", root.join(SEMIO_ROOT).join(REPO_META).join(CACHE).display()));
            Ok(0)
        }
    }
}
