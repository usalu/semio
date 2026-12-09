//! 🛡️ What a machine can say about the inputs of its own view: the volume probes, the spelling of tracked paths against the disk listing and the guards measured under the pins.
//! @see ../🧬️schema/🔣️.json

use crate::{heal::{git, git_present, probe_symlinks, tracked_entries, Tracked}, pins_hash, runner::{resolve_git, token, Run, Runner}};
use semio_framework_replica_boundary::{normalize::nfc, fold::fold_name, ignore::case_dependent_ignores, policy::{absolute_units, link_refusal, path_budget, refuse_path}};
use std::{collections::{BTreeMap, BTreeSet}, fs, path::Path, process::{Command, Stdio}};

/// 🧿️ What the worktree volume does with names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Volume { pub case_insensitive: bool, pub normalisation_insensitive: bool, pub symlinks: bool }

/// 🧿️ Probes the volume with three probe files below `.cache/f/tmp`, removed at once.
pub fn volume(worktree: &Path) -> Volume {
    let directory = worktree.join(".cache").join("f").join("tmp");
    let _ = fs::create_dir_all(&directory);
    let name = token();
    let file = directory.join(format!("Ab{name}.\u{e9}"));
    let (mut case, mut normal) = (false, false);
    if fs::write(&file, "").is_ok() {
        case = directory.join(format!("aB{name}.\u{e9}")).exists();
        normal = directory.join(format!("Ab{name}.e\u{301}")).exists();
    }
    let _ = fs::remove_file(&file);
    Volume { case_insensitive: case, normalisation_insensitive: normal, symlinks: probe_symlinks(worktree) }
}

/// 🔤️ The spelling of tracked paths against the names the disk lists.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Spelling { pub absent: Vec<String>, pub variants: Vec<String>, pub composed: Vec<String> }

/// 🔤️ Compares tracked paths with the names the disk lists; the walk descends only through exactly spelled directories.
pub fn spelling(worktree: &Path, paths: &[String]) -> Spelling {
    let mut listings: BTreeMap<String, Option<BTreeSet<String>>> = BTreeMap::new();
    let mut found = Spelling::default();
    let mut previous: Vec<&str> = Vec::new();
    for path in paths {
        let parts: Vec<&str> = path.split('/').collect();
        let mut common = 0;
        while common + 1 < previous.len() && common + 1 < parts.len() && previous[common] == parts[common] { common += 1; }
        for level in common + 1..previous.len() { listings.remove(&previous[..level].join("/")); }
        previous = parts.clone();
        let mut prefix = String::new();
        for part in &parts {
            let listing = listings.entry(prefix.clone()).or_insert_with(|| fs::read_dir(if prefix.is_empty() { worktree.to_owned() } else { worktree.join(&prefix) }).ok().map(|list| list.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).collect()));
            let Some(listing) = listing else { found.absent.push(path.clone()); break };
            if listing.contains(*part) { prefix = if prefix.is_empty() { (*part).to_owned() } else { format!("{prefix}/{part}") }; continue; }
            found.absent.push(path.clone());
            let wanted = fold_name(part);
            let near: Vec<&String> = listing.iter().filter(|candidate| fold_name(candidate) == wanted).collect();
            if !near.is_empty() {
                found.variants.push(path.clone());
                if near.iter().all(|candidate| nfc(candidate) == *part) { found.composed.push(path.clone()); }
            }
            break;
        }
    }
    found
}

/// 🔢️ The version of the resolved git; `None` without git.
pub fn git_version() -> Option<String> {
    let file = resolve_git()?;
    let done = Command::new(file).arg("--version").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).output().ok()?;
    let text = String::from_utf8_lossy(&done.stdout).into_owned();
    let version: String = text.split("git version ").nth(1)?.chars().take_while(|character| character.is_ascii_digit() || *character == '.').collect();
    (!version.is_empty()).then_some(version.trim_end_matches('.').to_owned())
}

/// 🛡️ The guards of one worktree, all measured under the pins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guards { pub version: Option<String>, pub pins: String, pub volume: Volume, pub long_paths: Option<bool>, pub info_exclude: usize, pub case_ignore: usize, pub case_mismatch: usize, pub tracked_ignored: usize, pub tracked_refused: usize, pub links: usize, pub over_budget: usize, pub mode_mismatch: Option<usize>, pub samples: Vec<String> }

/// 🔗️ Options of a guard run: the platform name, the Windows long-path policy and whether the executable bit is skipped.
#[derive(Clone, Debug, Default)]
pub struct GuardOptions { pub platform: Option<String>, pub long_paths: Option<bool>, pub modeless: Option<bool> }

fn list_of(done: Option<crate::runner::Outcome>) -> Option<Vec<String>> { done.filter(|done| done.code == 0).map(|done| String::from_utf8_lossy(&done.out).split('\0').filter(|item| !item.is_empty()).map(str::to_owned).collect()) }

/// 🔗️ The paths among the given links whose target the link policy refuses.
pub fn unsafe_links(runner: &dyn Runner, worktree: &Path, links: &[&Tracked], cancelled: &dyn Fn() -> bool) -> Vec<String> {
    if links.is_empty() { return Vec::new(); }
    let input = format!("{}\n", links.iter().map(|entry| entry.oid.as_str()).collect::<Vec<_>>().join("\n"));
    let Some(done) = runner.run(worktree, &["cat-file", "--batch"], &Run { stdin: Some(input.as_bytes()), ..Run::default() }, cancelled).filter(|done| done.code == 0) else { return Vec::new() };
    let (mut found, mut offset) = (Vec::new(), 0usize);
    for entry in links {
        let Some(end) = done.out[offset..].iter().position(|byte| *byte == 10).map(|at| at + offset) else { break };
        let size: usize = String::from_utf8_lossy(&done.out[offset..end]).split(' ').nth(2).and_then(|size| size.parse().ok()).unwrap_or(0);
        let target = String::from_utf8_lossy(&done.out[(end + 1).min(done.out.len())..(end + 1 + size).min(done.out.len())]).into_owned();
        offset = end + 1 + size + 1;
        if link_refusal(&entry.path, &target).is_some() { found.push(entry.path.clone()); }
    }
    found
}

/// 🛡️ Measures `Guards` for one worktree; `None` without git, a repository or when a git step fails. Read-only (`--no-optional-locks`).
pub fn git_guards(runner: &dyn Runner, worktree: &Path, options: &GuardOptions, cancelled: &dyn Fn() -> bool) -> Option<Guards> {
    if !git_present(runner, worktree, cancelled) { return None; }
    let platform = options.platform.clone().unwrap_or_else(|| if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" }.to_owned());
    let quiet = Run { view: true, env: vec![("GIT_OPTIONAL_LOCKS".into(), "0".into())], ..Run::default() };
    let tracked = tracked_entries(runner, worktree, cancelled)?;
    let untracked = list_of(runner.run(worktree, &["--no-optional-locks", "ls-files", "-z", "--others", "--exclude-standard"], &quiet, cancelled))?;
    let ignored = list_of(runner.run(worktree, &["--no-optional-locks", "ls-files", "-z", "--cached", "--ignored", "--exclude-standard"], &quiet, cancelled))?;
    if cancelled() { return None; }
    let mut samples: Vec<String> = Vec::new();
    let volume = volume(worktree);
    let ignore_text = fs::read_to_string(worktree.join(".gitignore")).unwrap_or_default();
    let exclude = fs::read_to_string(worktree.join(".git").join("info").join("exclude")).unwrap_or_default();
    let all: Vec<String> = tracked.iter().map(|entry| entry.path.clone()).chain(untracked).collect();
    let case_ignore = case_dependent_ignores(&ignore_text, &all, cancelled)?;
    samples.extend(case_ignore.iter().take(3).map(|path| format!("case-ignore {path}")));
    let spelled = spelling(worktree, &tracked.iter().map(|entry| entry.path.clone()).collect::<Vec<_>>());
    samples.extend(spelled.variants.iter().take(3).map(|path| format!("case-mismatch {path}")));
    let budget = path_budget(&platform, options.long_paths == Some(true));
    let (mut refused, mut over_budget, mut mode_mismatch) = (0usize, 0usize, Some(0usize));
    let mut folds: BTreeMap<String, usize> = BTreeMap::new();
    let mut links: Vec<&Tracked> = Vec::new();
    let root = worktree.to_string_lossy().into_owned();
    for entry in &tracked {
        *folds.entry(fold_name(&entry.path)).or_default() += 1;
        if entry.mode == "160000" { continue; }
        if refuse_path(&entry.path).is_some() { refused += 1; if samples.len() < 10 { samples.push(format!("refused {}", entry.path)); } }
        if entry.mode == "120000" { links.push(entry); }
        if absolute_units(budget, &root, &entry.path) > budget.1 { over_budget += 1; if samples.len() < 10 { samples.push(format!("over-budget {}", entry.path)); } }
    }
    refused += folds.values().filter(|count| **count > 1).sum::<usize>();
    for path in unsafe_links(runner, worktree, &links, cancelled) { refused += 1; if samples.len() < 10 { samples.push(format!("unsafe-link {path}")); } }
    if options.modeless.unwrap_or(platform == "win32") { mode_mismatch = None; } else {
        for entry in tracked.iter().filter(|entry| entry.mode == "100644" || entry.mode == "100755") {
            if cancelled() { return None; }
            let Ok(info) = fs::symlink_metadata(worktree.join(entry.path.split('/').collect::<std::path::PathBuf>())) else { continue };
            #[cfg(unix)]
            let executable = std::os::unix::fs::PermissionsExt::mode(&info.permissions()) & 0o111 != 0;
            #[cfg(not(unix))]
            let executable = entry.mode == "100755";
            if info.is_file() && executable != (entry.mode == "100755") { mode_mismatch = mode_mismatch.map(|count| count + 1); if samples.len() < 10 { samples.push(format!("mode {}", entry.path)); } }
        }
    }
    let info_exclude = exclude.lines().filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#')).count();
    Some(Guards { version: git_version(), pins: pins_hash(), volume, long_paths: options.long_paths, info_exclude, case_ignore: case_ignore.len(), case_mismatch: spelled.variants.len(), tracked_ignored: ignored.len(), tracked_refused: refused, links: links.len(), over_budget, mode_mismatch, samples })
}

/// 🏃️ Runs one plain git call; re-exported for the callers of the guards.
pub fn run_plain(runner: &dyn Runner, worktree: &Path, args: &[&str], cancelled: &dyn Fn() -> bool) -> Option<crate::runner::Outcome> { git(runner, worktree, args, cancelled) }
