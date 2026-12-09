//! 🔓️ Reclaims a stale `.git/index.lock` of one repository; a lock with a live git process of this repository is never touched. Twin of the TypeScript reclaimer.
//! @see https://git-scm.com/docs/git-status#_background_refresh

use std::{fs, io::Read, path::{Path, PathBuf}, process::{Command, Stdio}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

/// ⏱️ A lock younger than this is never touched: a signing commit or a refresh of a 300 000 file index may hold it that long.
pub const STALE_INDEX_LOCK_MILLISECONDS: f64 = 120_000.0;

/// 🧾️ One running process: its id, its full command line and its working directory (`None` when the operating system does not tell it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessEntry { pub pid: u64, pub command: String, pub cwd: Option<String> }

/// 🔎️ What was seen of a lock file: identity, size and modification time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LockSight { pub ino: f64, pub size: f64, pub mtime_ms: f64 }

/// ⚖️ Why a lock is removed or kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason { Stale, Young, Growing, Holder, TableUnavailable, Changed }

impl Reason {
    /// 🏷️ The name of the reason in the shared fixtures.
    pub fn name(self) -> &'static str { match self { Reason::Stale => "stale", Reason::Young => "young", Reason::Growing => "growing", Reason::Holder => "holder", Reason::TableUnavailable => "table-unavailable", Reason::Changed => "changed" } }
}

/// ⚖️ The decision about a lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Verdict { pub remove: bool, pub reason: Reason }

fn insensitive(platform: &str) -> bool { platform == "darwin" || platform == "win32" }

fn fold(text: &str, platform: &str) -> String {
    let text = if insensitive(platform) { text.to_lowercase() } else { text.to_owned() };
    text.replace('\\', "/").trim_end_matches('/').to_owned()
}

fn executable_of(command: &str) -> String {
    let rest = command.trim_start();
    let first = if let Some(quoted) = rest.strip_prefix('"') { quoted.find('"').filter(|end| *end > 0).map(|end| &quoted[..end]) } else { None };
    let first = first.unwrap_or_else(|| rest.split(char::is_whitespace).next().unwrap_or(""));
    let name = first.rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
    name.strip_suffix(".exe").map_or(name.clone(), str::to_owned)
}

fn names_git_path(command: &str) -> bool {
    let head: String = command.chars().take(400).collect();
    let bytes = head.as_bytes();
    (0..bytes.len()).any(|at| {
        if bytes[at] != b'/' && bytes[at] != b'\\' { return false; }
        let rest = &bytes[at + 1..];
        if rest.len() < 3 || !rest[..3].eq_ignore_ascii_case(b"git") { return false; }
        let after = &rest[3..];
        let boundary = |tail: &[u8]| tail.is_empty() || (tail[0] as char).is_ascii_whitespace() || tail[0] == 0x0b || tail[0] == 0x0c;
        boundary(after) || (after.len() >= 4 && after[..4].eq_ignore_ascii_case(b".exe") && boundary(&after[4..]))
    })
}

/// 🧪️ Whether a command line is a git process (`git`, `git-remote-https`, `git.exe`, also with an unquoted path that has spaces).
pub fn is_git_command(command: &str) -> bool { let name = executable_of(command); name == "git" || name.starts_with("git-") || names_git_path(command) }

/// 🏠️ Whether a git process works on this repository: its working directory is inside it, its command line names it, or its working directory is unknown (the safe answer).
pub fn works_on(entry: &ProcessEntry, root: &str, platform: &str) -> bool {
    let Some(cwd) = &entry.cwd else { return true };
    let (base, cwd) = (fold(root, platform), fold(cwd, platform));
    cwd == base || cwd.starts_with(&format!("{base}/")) || fold(&entry.command, platform).contains(&base)
}

/// ⚖️ The input of one decision.
pub struct Judging<'a> { pub age_ms: f64, pub sight: LockSight, pub previous: Option<LockSight>, pub table: Option<&'a [ProcessEntry]>, pub root: &'a str, pub platform: &'a str, pub min_age_ms: Option<f64> }

/// ⚖️ The pure decision: a lock is reclaimed when it is older than the minimum age, no git process of the table works on the repository, and it is empty or has not changed since the previous sight. Nothing is removed when the table is unavailable.
pub fn judge_index_lock(input: &Judging<'_>) -> Verdict {
    let keep = |reason| Verdict { remove: false, reason };
    if input.age_ms <= input.min_age_ms.unwrap_or(STALE_INDEX_LOCK_MILLISECONDS) { return keep(Reason::Young); }
    if input.sight.size > 0.0 && input.previous != Some(input.sight) { return keep(Reason::Growing); }
    let Some(table) = input.table else { return keep(Reason::TableUnavailable) };
    if table.iter().any(|entry| is_git_command(&entry.command) && works_on(entry, input.root, input.platform)) { return keep(Reason::Holder); }
    Verdict { remove: true, reason: Reason::Stale }
}

fn run(file: &str, args: &[&str]) -> Option<String> {
    let mut child = Command::new(file).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut out = child.stdout.take()?;
    let reader = std::thread::spawn(move || { let mut text = Vec::new(); let _ = out.read_to_end(&mut text); text });
    let deadline = Instant::now() + Duration::from_secs(15);
    let status = loop {
        match child.try_wait().ok()? {
            Some(status) => break status,
            None if Instant::now() >= deadline => { let _ = child.kill(); let _ = child.wait(); let _ = reader.join(); return None; }
            None => std::thread::sleep(Duration::from_millis(5)),
        }
    };
    let text = reader.join().ok()?;
    status.success().then(|| String::from_utf8_lossy(&text).into_owned())
}

fn working_directories(pids: &[u64], platform: &str) -> std::collections::HashMap<u64, String> {
    let mut found = std::collections::HashMap::new();
    if pids.is_empty() { return found; }
    if platform == "linux" { for pid in pids { if let Ok(path) = fs::read_link(format!("/proc/{pid}/cwd")) { found.insert(*pid, path.to_string_lossy().into_owned()); } } return found; }
    let list = pids.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
    let mut pid = 0u64;
    for line in run("lsof", &["-a", "-d", "cwd", "-Fpn", "-p", &list]).unwrap_or_default().lines() {
        if let Some(value) = line.strip_prefix('p') { pid = value.parse().unwrap_or(0); } else if let Some(path) = line.strip_prefix('n') { if pid > 0 { found.insert(pid, path.to_owned()); } }
    }
    found
}

/// 📋️ The platform name of the shared fixtures (`darwin`, `linux`, `win32`).
pub fn platform_name() -> &'static str { if cfg!(target_os = "macos") { "darwin" } else if cfg!(windows) { "win32" } else { "linux" } }

/// 📋️ Reads the git processes of this machine with `ps` (macOS, Linux; the working directory from `/proc` or `lsof`) or PowerShell (Windows, no working directory); `None` when the listing fails.
pub fn read_process_table(platform: &str) -> Option<Vec<ProcessEntry>> {
    if platform == "win32" {
        let out = run("powershell.exe", &["-NoProfile", "-NonInteractive", "-Command", "Get-CimInstance Win32_Process | Where-Object { $_.Name -like 'git*' } | ForEach-Object { \"$($_.ProcessId)`t$($_.CommandLine)\" }"])?;
        return Some(out.lines().filter_map(|line| { let (pid, command) = line.split_once('\t')?; Some(ProcessEntry { pid: pid.trim().parse().ok().filter(|pid| *pid > 0)?, command: command.to_owned(), cwd: None }) }).collect());
    }
    let out = run("ps", &["-axww", "-o", "pid=,command="])?;
    let listed: Vec<(u64, String)> = out.lines().filter_map(|line| {
        let line = line.trim_start();
        let end = line.find(|c: char| !c.is_ascii_digit())?;
        if end == 0 || !line[end..].starts_with(char::is_whitespace) { return None; }
        let rest = line[end..].trim_start();
        if !is_git_command(rest) { return None; }
        Some((line[..end].parse().ok()?, rest.to_owned()))
    }).collect();
    let cwds = working_directories(&listed.iter().map(|row| row.0).collect::<Vec<_>>(), platform);
    Some(listed.into_iter().map(|(pid, command)| ProcessEntry { pid, cwd: cwds.get(&pid).cloned(), command }).collect())
}

/// 🧹️ The outcome of one sweep.
#[derive(Clone, Debug, PartialEq)]
pub enum Sweep { None, Kept { reason: Reason, age_seconds: u64, bytes: u64 }, Removed { age_seconds: u64, bytes: u64 } }

/// 🔓️ The reclaimer of a stale `.git/index.lock`: each `sweep` looks at the lock, decides with `judge_index_lock`, looks again immediately before the removal and writes one bilingual line to `notice` when it removes the file.
pub struct Reclaimer<'a> { root: PathBuf, lock: PathBuf, platform: String, min_age_ms: Option<f64>, notice: Box<dyn FnMut(&str) + 'a>, table: Box<dyn FnMut() -> Option<Vec<ProcessEntry>> + 'a>, now: Box<dyn FnMut() -> f64 + 'a>, previous: Option<LockSight>, announced: bool }

fn sight_of(lock: &Path) -> Option<LockSight> {
    let info = fs::metadata(lock).ok().filter(|info| info.is_file())?;
    #[cfg(unix)]
    let ino = { use std::os::unix::fs::MetadataExt; info.ino() as f64 };
    #[cfg(not(unix))]
    let ino = 0.0;
    let mtime_ms = info.modified().ok()?.duration_since(UNIX_EPOCH).map_or(0.0, |elapsed| elapsed.as_secs_f64() * 1000.0);
    Some(LockSight { ino, size: info.len() as f64, mtime_ms })
}

impl<'a> Reclaimer<'a> {
    /// 🔓️ A reclaimer of the repository at `root` with the real process table and clock.
    pub fn new(root: &Path, notice: impl FnMut(&str) + 'a) -> Self {
        let platform = platform_name().to_owned();
        let table_platform = platform.clone();
        Self::with(root, &platform, None, notice, move || read_process_table(&table_platform), || SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |elapsed| elapsed.as_secs_f64() * 1000.0))
    }

    /// 🔓️ A reclaimer with injected table, clock, platform and minimum age.
    pub fn with(root: &Path, platform: &str, min_age_ms: Option<f64>, notice: impl FnMut(&str) + 'a, table: impl FnMut() -> Option<Vec<ProcessEntry>> + 'a, now: impl FnMut() -> f64 + 'a) -> Self {
        Self { root: root.to_owned(), lock: root.join(".git").join("index.lock"), platform: platform.to_owned(), min_age_ms, notice: Box::new(notice), table: Box::new(table), now: Box::new(now), previous: None, announced: false }
    }

    /// 🧹️ Looks at the lock once and removes it when it is stale.
    pub fn sweep(&mut self) -> Sweep {
        if !fs::symlink_metadata(self.root.join(".git")).is_ok_and(|info| info.is_dir()) { return Sweep::None; }
        let Some(sight) = sight_of(&self.lock) else { self.previous = None; self.announced = false; return Sweep::None };
        let min_age = self.min_age_ms.unwrap_or(STALE_INDEX_LOCK_MILLISECONDS);
        let age_ms = ((self.now)() - sight.mtime_ms).max(0.0);
        let table = if age_ms > min_age { (self.table)() } else { Some(Vec::new()) };
        let root = self.root.to_string_lossy().into_owned();
        let verdict = judge_index_lock(&Judging { age_ms, sight, previous: self.previous, table: table.as_deref(), root: &root, platform: &self.platform, min_age_ms: self.min_age_ms });
        self.previous = Some(sight);
        let (age_seconds, bytes) = ((age_ms / 1000.0).floor() as u64, sight.size as u64);
        if !verdict.remove {
            if verdict.reason == Reason::Holder && !self.announced { self.announced = true; (self.notice)(&format!("The .git/index.lock ({age_seconds} s old) is held by a running git process of this repository and stays / Das .git/index.lock ({age_seconds} s alt) wird von einem laufenden git-Prozess dieses Repositorys gehalten und bleibt")); }
            return Sweep::Kept { reason: verdict.reason, age_seconds, bytes };
        }
        if sight_of(&self.lock) != Some(sight) { return Sweep::Kept { reason: Reason::Changed, age_seconds, bytes }; }
        let _ = fs::remove_file(&self.lock);
        self.previous = None;
        self.announced = false;
        (self.notice)(&format!("Removed the stale .git/index.lock ({age_seconds} s old, {bytes} bytes, no git process works on this repository) / Das verwaiste .git/index.lock wurde entfernt ({age_seconds} s alt, {bytes} Bytes, kein git-Prozess arbeitet an diesem Repository)"));
        Sweep::Removed { age_seconds, bytes }
    }
}
