//! 🩹️ The local healing of a git root: presence, the pinned config of a worktree, the per-machine `info/exclude`, repairs of a broken config or shallow boundary, the tracked entries of the stage and the small stage facts (unmerged entries, the rebase request).
//! @see ../🧬️schema/🔣️.json

use crate::runner::{is_oid, text, token, Outcome, Run, Runner};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

fn quiet() -> Run<'static> { Run { view: true, env: vec![("GIT_OPTIONAL_LOCKS".into(), "0".into())], ..Run::default() } }

/// 🏃️ Runs one git call with default options.
pub fn git(runner: &dyn Runner, worktree: &Path, args: &[&str], cancelled: &dyn Fn() -> bool) -> Option<Outcome> { runner.run(worktree, args, &Run::default(), cancelled) }

/// 🏠️ Whether a usable git accepts the root: `.git` is a directory with a `HEAD` and `rev-parse --git-dir` succeeds.
pub fn git_present(runner: &dyn Runner, worktree: &Path, cancelled: &dyn Fn() -> bool) -> bool {
    let root = worktree.join(".git");
    root.is_dir() && root.join("HEAD").exists() && text(git(runner, worktree, &["rev-parse", "--git-dir"], cancelled)).is_some()
}

fn temporary_directory(worktree: &Path) -> Option<PathBuf> {
    let directory = worktree.join(".cache").join("f").join("tmp");
    fs::create_dir_all(&directory).ok().map(|()| directory)
}

/// 🔗️ Whether a symbolic link can be created below the worktree.
pub fn probe_symlinks(worktree: &Path) -> bool {
    let Some(directory) = temporary_directory(worktree) else { return false };
    let target = directory.join(format!("probe-{}", token()));
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink("probe", &target).is_ok();
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file("probe", &target).is_ok();
    #[cfg(not(any(unix, windows)))]
    let made = false;
    let _ = fs::remove_file(&target);
    made
}

/// 🔠️ Whether the volume of the worktree finds a name under another case.
pub fn probe_case(worktree: &Path) -> bool {
    let Some(directory) = temporary_directory(worktree) else { return false };
    let name = format!("CaSe{}", token());
    let file = directory.join(&name);
    let found = fs::write(&file, "").is_ok() && directory.join(name.to_lowercase()).exists();
    let _ = fs::remove_file(&file);
    found
}

fn now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

fn rules_of(text: &str) -> Vec<String> { text.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')).map(str::to_owned).collect() }

/// 🧹 Clears `.git/info/exclude`: the rules are kept in `.cache/f/lost/<ms>-info-exclude` and a one-line note replaces the file; returns the rules and the kept file, `None` when there was nothing to clear.
pub fn clear_info_exclude(worktree: &Path) -> Option<(Vec<String>, PathBuf)> {
    let exclude = worktree.join(".git").join("info").join("exclude");
    let content = fs::read_to_string(&exclude).unwrap_or_default();
    let rules = rules_of(&content);
    if rules.is_empty() { return None; }
    let kept = worktree.join(".cache").join("f").join("lost").join(format!("{:013}-info-exclude", now_ms()));
    let temporary = exclude.with_extension(format!("{}.tmp", token()));
    let done = (|| -> std::io::Result<()> {
        fs::create_dir_all(kept.parent().unwrap())?;
        fs::write(&kept, &content)?;
        fs::write(&temporary, "# semio fleet: rules of this file hide files from the git status of this machine only, so they are not used; the previous rules are under .cache/f/lost\n")?;
        fs::rename(&temporary, &exclude)
    })();
    if done.is_err() { let _ = fs::remove_file(&temporary); return None; }
    Some((rules, kept))
}

/// ⚙️ Pins the local config of a worktree to the keys the fleet needs and returns the names it changed (`info/exclude` and `commit.template` included); empty without git.
pub fn normalise_git_config(runner: &dyn Runner, worktree: &Path, platform: &str, cancelled: &dyn Fn() -> bool) -> Vec<String> {
    if !git_present(runner, worktree, cancelled) { return Vec::new(); }
    let Some(listing) = git(runner, worktree, &["config", "--local", "--list", "-z"], cancelled) else { return Vec::new() };
    let fresh = listing.code != 0 && !worktree.join(".git").join("config").exists();
    if listing.code != 0 && !fresh { return Vec::new(); }
    let mut current: BTreeMap<String, String> = BTreeMap::new();
    if !fresh { for item in String::from_utf8_lossy(&listing.out).split('\0') { if let Some(cut) = item.find('\n').filter(|cut| *cut > 0) { current.insert(item[..cut].to_lowercase(), item[cut + 1..].to_owned()); } } }
    let mut wanted: Vec<(&str, String)> = vec![("core.autocrlf", "false".into()), ("core.safecrlf", "false".into()), ("core.eol", "lf".into()), ("core.filemode", (platform != "win32").to_string()), ("core.symlinks", probe_symlinks(worktree).to_string()), ("core.ignorecase", probe_case(worktree).to_string()), ("core.protectNTFS", "true".into()), ("core.protectHFS", "true".into()), ("core.fsmonitor", (platform == "darwin" || platform == "win32").to_string()), ("core.untrackedCache", "true".into()), ("index.version", "4".into()), ("gc.auto", "0".into()), ("gc.autoPackLimit", "0".into()), ("gc.autoDetach", "false".into()), ("gc.writeCommitGraph", "false".into()), ("fetch.writeCommitGraph", "false".into()), ("receive.autogc", "false".into()), ("maintenance.auto", "false".into()), ("core.logallrefupdates", "true".into())];
    if platform == "win32" { wanted.push(("core.longpaths", "true".into())); }
    if platform == "darwin" { wanted.push(("core.precomposeunicode", "true".into())); }
    let mut changed = Vec::new();
    for (key, value) in &wanted {
        if current.get(&key.to_lowercase()) == Some(value) { continue; }
        if git(runner, worktree, &["config", "--local", key, value], cancelled).is_some_and(|done| done.code == 0) { changed.push((*key).to_owned()); }
    }
    if clear_info_exclude(worktree).is_some() { changed.push("info/exclude".into()); }
    if let Some(template) = current.get("commit.template") {
        let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default();
        let expanded = if let Some(rest) = template.strip_prefix('~') { format!("{home}{rest}") } else { template.clone() };
        let path = worktree.join(&expanded);
        let inside = !expanded.starts_with("..") && (Path::new(&expanded).is_relative() || Path::new(&expanded).starts_with(worktree)) && !path.components().any(|part| part == std::path::Component::ParentDir);
        if !inside && git(runner, worktree, &["config", "--local", "--unset-all", "commit.template"], cancelled).is_some_and(|done| done.code == 0) { changed.push("commit.template".into()); }
    }
    changed
}

/// 🩹️ Why a repository cannot be read on this machine, in the order git meets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broken { HeadUnreadable, ConfigUnreadable, HeadUnresolvable, TipMissing, IndexMissing }

impl Broken {
    /// 🏷️ The name of the verdict in the schema.
    pub fn name(self) -> &'static str { match self { Self::HeadUnreadable => "head-unreadable", Self::ConfigUnreadable => "config-unreadable", Self::HeadUnresolvable => "head-unresolvable", Self::TipMissing => "tip-missing", Self::IndexMissing => "index-missing" } }
}

/// 🚑️ Names the first thing that keeps `HEAD` from resolving to a readable commit; `None` when sound or there is no root `.git` directory.
pub fn git_broken(runner: &dyn Runner, worktree: &Path, cancelled: &dyn Fn() -> bool) -> Option<Broken> {
    if !worktree.join(".git").is_dir() { return None; }
    if fs::read_to_string(worktree.join(".git").join("HEAD")).unwrap_or_default().trim().is_empty() { return Some(Broken::HeadUnreadable); }
    match git(runner, worktree, &["config", "--local", "--get", "core.bare"], cancelled) { Some(done) if done.code <= 1 => {} _ => return Some(Broken::ConfigUnreadable) }
    let Some(tip) = text(git(runner, worktree, &["rev-parse", "-q", "--verify", "HEAD"], cancelled)).filter(|tip| is_oid(tip)) else { return Some(Broken::HeadUnresolvable) };
    if git(runner, worktree, &["cat-file", "-e", &format!("{tip}^{{commit}}")], cancelled).is_none_or(|done| done.code != 0) { return Some(Broken::TipMissing); }
    if !worktree.join(".git").join("index").exists() { return Some(Broken::IndexMissing); }
    None
}

fn contains_any(text: &str, needles: &[&str]) -> bool { let lower = text.to_lowercase(); needles.iter().any(|needle| lower.contains(needle)) }

/// 🔧️ Replaces a `.git/config` that git cannot parse by a minimal valid one (the broken file is kept in `lost`) and pins the keys again; returns whether it was replaced.
pub fn repair_git_config(runner: &dyn Runner, worktree: &Path, now: u64, cancelled: &dyn Fn() -> bool) -> bool {
    let Some(probe) = git(runner, worktree, &["config", "--local", "--get", "core.bare"], cancelled) else { return false };
    if probe.code <= 1 || contains_any(&probe.err, &["dubious ownership", "safe.directory"]) || !contains_any(&probe.err, &["bad config", "bad boolean", "bad numeric", "unable to read config", "invalid config", "key does not contain"]) { return false; }
    let file = worktree.join(".git").join("config");
    let lost = worktree.join(".cache").join("f").join("lost").join(format!("{now:013}-git-config"));
    let temporary = file.with_extension(format!("{}.tmp", token()));
    let done = (|| -> std::io::Result<()> {
        fs::create_dir_all(&lost)?;
        let _ = fs::copy(&file, lost.join("config"));
        fs::write(&temporary, "[core]\n\trepositoryformatversion = 0\n\tbare = false\n")?;
        fs::rename(&temporary, &file)
    })();
    if done.is_err() { let _ = fs::remove_file(&temporary); return false; }
    normalise_git_config(runner, worktree, if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" }, cancelled);
    true
}

/// 🪢 Removes a `.git/shallow` that cuts history this machine holds in full (the file is kept in `lost`); returns whether it was removed.
pub fn repair_git_shallow(runner: &dyn Runner, worktree: &Path, now: u64, cancelled: &dyn Fn() -> bool) -> bool {
    let file = worktree.join(".git").join("shallow");
    let Ok(listed) = fs::read_to_string(&file) else { return false };
    let mut parents: Vec<String> = Vec::new();
    for oid in listed.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let Some(raw) = is_oid(oid).then(|| git(runner, worktree, &["cat-file", "commit", oid], cancelled)).flatten().filter(|done| done.code == 0) else { return false };
        let body = String::from_utf8_lossy(&raw.out).into_owned();
        for line in body.split("\n\n").next().unwrap_or("").lines() { if let Some(parent) = line.strip_prefix("parent ") { parents.push(parent.trim().to_owned()); } }
    }
    if !parents.is_empty() {
        let mut args = vec!["rev-list", "--objects", "--quiet"];
        args.extend(parents.iter().map(String::as_str));
        if git(runner, worktree, &args, cancelled).is_none_or(|done| done.code != 0) { return false; }
    }
    let lost = worktree.join(".cache").join("f").join("lost").join(format!("{now:013}-git-shallow"));
    fs::create_dir_all(&lost).is_ok() && fs::copy(&file, lost.join("shallow")).is_ok() && fs::remove_file(&file).is_ok()
}

/// 📚️ One tracked entry of the stage; `oid` is kept for symbolic links only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tracked { pub mode: String, pub oid: String, pub path: String }

/// 📚️ Lists the stage with `git ls-files -z --stage` (unmerged entries once); `None` when git fails.
pub fn tracked_entries(runner: &dyn Runner, worktree: &Path, cancelled: &dyn Fn() -> bool) -> Option<Vec<Tracked>> {
    let done = runner.run(worktree, &["--no-optional-locks", "ls-files", "-z", "--stage"], &quiet(), cancelled).filter(|done| done.code == 0)?;
    let (mut entries, mut last): (Vec<Tracked>, String) = (Vec::new(), String::new());
    for record in String::from_utf8_lossy(&done.out).split('\0') {
        let Some(cut) = record.find('\t') else { continue };
        let mut head = record[..cut].split(' ');
        let (Some(mode), Some(oid)) = (head.next(), head.next()) else { continue };
        let path = &record[cut + 1..];
        if path == last { continue; }
        last = path.to_owned();
        entries.push(Tracked { mode: mode.to_owned(), oid: if mode == "120000" { oid.to_owned() } else { String::new() }, path: path.to_owned() });
    }
    Some(entries)
}

/// 🐚️ Lists the tracked shell scripts that contain a carriage return; `None` without git.
pub fn crlf_scripts(runner: &dyn Runner, worktree: &Path, cancelled: &dyn Fn() -> bool) -> Option<Vec<String>> {
    let tracked = tracked_entries(runner, worktree, cancelled)?;
    Some(tracked.into_iter().filter(|entry| entry.path.ends_with(".sh") && (entry.mode == "100644" || entry.mode == "100755")).filter(|entry| fs::read(worktree.join(entry.path.split('/').collect::<PathBuf>())).is_ok_and(|bytes| bytes.contains(&13))).map(|entry| entry.path).collect())
}

/// 🛟️ Counts the unmerged entries of the stage; 0 when git fails.
pub fn unmerged(runner: &dyn Runner, worktree: &Path, cancelled: &dyn Fn() -> bool) -> usize {
    git(runner, worktree, &["ls-files", "-u", "-z"], cancelled).filter(|done| done.code == 0).map_or(0, |done| String::from_utf8_lossy(&done.out).split('\0').filter(|item| !item.is_empty()).count())
}

fn rebase_request(worktree: &Path) -> PathBuf { worktree.join(".cache").join("f").join("index-rebase") }

/// 🧲️ Whether this machine was asked to publish its stage as the new base.
pub fn rebase_requested(worktree: &Path) -> bool { fs::symlink_metadata(rebase_request(worktree)).is_ok() }

/// 🪝️ Asks the running replica to publish the current stage as the new base.
pub fn request_rebase(worktree: &Path) -> std::io::Result<()> {
    fs::create_dir_all(worktree.join(".cache").join("f"))?;
    fs::write(rebase_request(worktree), "")
}
