//! ✈️ One install per machine: every stale caller takes the same advisory lock in the installation root; the holder installs and records the result with the source snapshot it ran on, every other caller waits and then observes that record instead of installing again, and a failed install is not run again while the snapshot is unchanged.
//! @see ../../🧬️schema/🔁️reinstall.json

use super::{number, step, text, Observation, Outcome, Step, POLICY};
use serde_json::{json, Value};
use std::fs::{File, OpenOptions, TryLockError};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// 🕰 Milliseconds since the epoch.
pub(super) fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

fn strings(key: &str) -> Vec<&'static str> { POLICY[key].as_array().expect("snapshot list").iter().filter_map(Value::as_str).collect() }

struct Discovery { entries: u64, deadline: Instant }

impl Discovery {
    fn new() -> Self {
        Self { entries: number("snapshotMaximumEntries"), deadline: Instant::now() + Duration::from_secs(number("quietMaximumSeconds")) }
    }

    fn next(&mut self, cancelled: &dyn Fn() -> bool) -> bool {
        if self.entries == 0 || cancelled() || Instant::now() >= self.deadline { return false; }
        self.entries -= 1;
        true
    }
}

/// 📸 The source snapshot of a checkout: SHA-256 over the sorted path, size and modification time of every file below `root` except build output (the lists of the scheduler policy), `unbounded` plus the time when the walk exceeds its bound, so such a snapshot never repeats.
pub(super) fn snapshot(root: &Path, now: u64, cancelled: &dyn Fn() -> bool) -> Option<String> {
    snapshot_with_budget(root, now, &mut Discovery::new(), cancelled)
}

fn snapshot_with_budget(root: &Path, now: u64, budget: &mut Discovery, cancelled: &dyn Fn() -> bool) -> Option<String> {
    let (skips, prefixes) = (strings("snapshotSkips"), strings("snapshotSkipPrefixes"));
    let bounded = || (!cancelled()).then(|| format!("unbounded:{now}"));
    let (mut rows, mut pending) = (Vec::<String>::new(), vec![root.to_path_buf()]);
    while let Some(directory) = pending.pop() {
        if !budget.next(cancelled) { return bounded(); }
        let Ok(entries) = std::fs::read_dir(&directory) else { return Some(format!("unreadable:{now}")) };
        for entry in entries.map_while(Result::ok) {
            if !budget.next(cancelled) { return bounded(); }
            let name = entry.file_name().to_string_lossy().into_owned();
            if skips.contains(&name.as_str()) || prefixes.iter().any(|prefix| name.starts_with(prefix)) { continue; }
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() { pending.push(entry.path()); continue; }
            let Ok(meta) = entry.metadata() else { continue };
            let at = meta.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |elapsed| elapsed.as_millis());
            rows.push(format!("{}\0{}\0{at}", entry.path().strip_prefix(root).unwrap_or(&entry.path()).display(), meta.len()));
        }
    }
    rows.sort();
    (!cancelled()).then(|| semio_framework_hash::sha256_hex(format!("{}\n{}", root.display(), rows.join("\n")).as_bytes()))
}

/// 🧩 The directories whose edits can change what the install builds: the module directory (the parent of its `📦️packages` directory) of the repo-cli manifest and of every path dependency below it, plus the declared extra directories of the TypeScript loader closure; an edit anywhere else of the shared tree does not matter to the install.
pub(super) fn closure(root: &Path, cancelled: &dyn Fn() -> bool) -> Option<Vec<PathBuf>> {
    let mut scopes = closure_of(&root.join(text("closureManifest")), &mut Discovery::new(), cancelled)?;
    scopes.extend(strings("closureExtra").into_iter().map(|extra| root.join(extra)));
    scopes.sort();
    scopes.dedup();
    Some(scopes)
}

/// 🧩 The module directories of one manifest and of every path dependency below it.
fn closure_of(manifest: &Path, budget: &mut Discovery, cancelled: &dyn Fn() -> bool) -> Option<Vec<PathBuf>> {
    let (mut seen, mut pending, mut scopes) = (std::collections::HashSet::<PathBuf>::new(), vec![manifest.to_path_buf()], Vec::<PathBuf>::new());
    while let Some(manifest) = pending.pop() {
        if !budget.next(cancelled) { return None; }
        let Some(directory) = manifest.parent().and_then(|path| path.canonicalize().ok()) else { continue };
        if !seen.insert(directory.clone()) { continue; }
        let Ok(file) = File::open(directory.join("Cargo.toml")) else { continue };
        let maximum = number("closureMaximumManifestBytes");
        let mut body = String::new();
        if file.take(maximum + 1).read_to_string(&mut body).is_err() { continue; }
        if body.len() as u64 > maximum { return None; }
        let scope: PathBuf = directory.components().take_while(|part| part.as_os_str() != "📦️packages").collect();
        scopes.push(scope);
        for line in body.lines() {
            let Some(at) = line.find("path = \"") else { continue };
            if !budget.next(cancelled) { return None; }
            let Some(relative) = line[at + 8..].split('"').next() else { continue };
            let target = directory.join(relative);
            if target.join("Cargo.toml").is_file() { pending.push(target.join("Cargo.toml")); }
        }
    }
    Some(scopes)
}

/// 🤫 The first source file below one of `scopes` (build output skipped like the snapshot does) that was modified within the last `window_ms` milliseconds, `None` when the closure has been quiet that long: a peer's half-done edit is still in flight there.
pub(super) fn recent_edit(scopes: &[PathBuf], now_ms: u64, window_ms: u64, stopped: &dyn Fn() -> bool) -> Option<PathBuf> {
    let (skips, prefixes) = (strings("snapshotSkips"), strings("snapshotSkipPrefixes"));
    let mut pending: Vec<PathBuf> = scopes.to_vec();
    let mut budget = Discovery::new();
    while let Some(directory) = pending.pop() {
        if !budget.next(stopped) { return None; }
        let Ok(entries) = std::fs::read_dir(&directory) else { continue };
        for entry in entries.map_while(Result::ok) {
            if !budget.next(stopped) { return None; }
            let name = entry.file_name().to_string_lossy().into_owned();
            if skips.contains(&name.as_str()) || prefixes.iter().any(|prefix| name.starts_with(prefix)) { continue; }
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() { pending.push(entry.path()); continue; }
            if modified_ms(&entry.path()).saturating_add(window_ms) > now_ms { return Some(entry.path()); }
        }
    }
    None
}

/// 🕰️ The modification time of a file in milliseconds since the epoch, 0 when unreadable.
pub(super) fn modified_ms(path: &Path) -> u64 {
    std::fs::metadata(path).ok().and_then(|meta| meta.modified().ok()).and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |elapsed| elapsed.as_millis() as u64)
}

/// 🔎 The files named by the compiler errors of a build output (the location line that follows an `error` header), in order of appearance without repeats, so a failure can be attributed to an edit that landed after the capture.
pub(super) fn compile_error_files(output: &str) -> Vec<String> {
    let (mut files, mut open) = (Vec::<String>::new(), false);
    for line in output.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("error") && !trimmed.starts_with("error: aborting") && !trimmed.starts_with("error: could not compile") { open = true; continue; }
        let Some(location) = trimmed.strip_prefix("--> ") else { continue };
        if !open { continue; }
        open = false;
        let parts: Vec<&str> = location.rsplitn(3, ':').collect();
        let file = if parts.len() == 3 { parts[2] } else { location }.to_owned();
        if !files.contains(&file) { files.push(file); }
    }
    files
}

/// 🧾 What the last install on this machine came to.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Record { pub snapshot: String, pub ok: bool, pub at_ms: u64, pub output: String }

/// 🧾 The record of the last install on this machine, `None` before the first one.
pub(super) fn last(directory: &Path) -> Option<Record> {
    let row: Value = serde_json::from_slice(&std::fs::read(directory.join(text("recordFile"))).ok()?).ok()?;
    Some(Record { snapshot: row["snapshot"].as_str()?.to_owned(), ok: row["ok"].as_bool()?, at_ms: row["atMs"].as_u64()?, output: row["output"].as_str()?.to_owned() })
}

fn write_record(directory: &Path, record: &Record) {
    let (path, scratch) = (directory.join(text("recordFile")), directory.join(format!("{}.{}", text("recordFile"), std::process::id())));
    let row = json!({"snapshot": record.snapshot, "ok": record.ok, "atMs": record.at_ms, "output": record.output});
    if std::fs::write(&scratch, row.to_string()).is_ok() && std::fs::rename(&scratch, &path).is_err() { let _ = std::fs::remove_file(&scratch); }
}

/// 🔁 What a caller that arrived after this record may do: observe a success written since it began, observe a failure only of its own snapshot (written since it began, or still inside the backoff), or run the install: a failure of another snapshot says nothing about the sources the caller wants installed, so a flight never inherits the failure of a background install that began on older sources.
fn observe(record: Option<&Record>, began: u64, now: u64, snapshot: Option<&str>, binary: &dyn Fn() -> PathBuf) -> Option<Outcome> {
    let record = record?;
    let since = record.at_ms >= began;
    let same = snapshot == Some(record.snapshot.as_str());
    let held = !record.ok && same && now.saturating_sub(record.at_ms) < number("failureBackoffSeconds") * 1000;
    match (record.ok, since, held) {
        (true, true, _) => Some(Outcome::Installed(binary())),
        (false, true, _) if same => Some(Outcome::Failed(record.output.clone())),
        (false, _, true) => Some(Outcome::Failed(record.output.clone())),
        _ => None,
    }
}

/// 🪪 The live holder of the flight: its pid and the nonce only its own install child receives, recorded in the lock file while the lock is held.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Holder { pub pid: u64, pub nonce: String }

/// 👁 The record the holder keeps in the lock file, `None` while nobody holds the flight or the record is unreadable.
pub(super) fn holder(directory: &Path) -> Option<Holder> {
    let row: Value = serde_json::from_slice(&std::fs::read(directory.join(text("lockFile"))).ok()?).ok()?;
    Some(Holder { pid: row["pid"].as_u64()?, nonce: row["nonce"].as_str()?.to_owned() })
}

/// 🔏 Whether a marker proves a call is the install child of the live holder: the nonce equals the live holder's and the holder is an ancestor of the caller (`ancestor` observes it); a stale, copied or forged marker proves nothing.
pub(super) fn proven(directory: &Path, marker: &str, ancestor: &dyn Fn(u64) -> bool) -> bool {
    holder(directory).is_some_and(|record| record.nonce == marker && ancestor(record.pid))
}

fn nonce() -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
    let here = 0u8;
    semio_framework_hash::sha256_hex(format!("{}\0{now}\0{:p}", std::process::id(), &here).as_bytes())
}

fn record_holder(file: &File, nonce: &str) {
    use std::io::Write;
    let mut writer = file;
    if file.set_len(0).is_ok() { let _ = std::io::Seek::seek(&mut writer, std::io::SeekFrom::Start(0)); let _ = writer.write_all(json!({"pid": std::process::id(), "nonce": nonce}).to_string().as_bytes()); }
}

/// 🔒 Runs a nonwaiting decision under the same advisory lock as an explicit install.
pub(super) fn try_owned<T>(directory: &Path, decide: impl FnOnce() -> T) -> std::io::Result<Option<T>> {
    let file = open(directory)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(decide())),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

#[cfg(test)]
pub(super) fn held(directory: &Path) -> bool {
    try_owned(directory, || ()).is_ok_and(|result| result.is_none())
}

/// 🐌 The progress of the install the flight holder runs: the CPU time of the whole process tree of its install child, and since when it last grew by `progressCpuMilliseconds`. Output of any kind (heartbeats included) is never progress; a running compiler or linker always is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Progress { pub since_ms: u64, pub cpu_ms: u64 }

impl Progress {
    /// 🌱 The progress of an install that has just started.
    pub(super) fn begin(now: u64, cpu_ms: u64) -> Self { Self { since_ms: now, cpu_ms } }
    /// 👁 Takes one sample of the tree: only a gain of `step` CPU milliseconds moves `since_ms`.
    pub(super) fn observe(self, now: u64, cpu_ms: u64, step: u64) -> Self { if cpu_ms >= self.cpu_ms.saturating_add(step) { Self { since_ms: now, cpu_ms } } else { self } }
    /// 🐌 Whether the install made no progress for `stall` seconds.
    pub(super) fn stalled(self, now: u64, stall: u64) -> bool { now.saturating_sub(self.since_ms) >= stall * 1000 }
}

/// 🌳 `root` and all its descendants in a table of `(pid, parent, cpu_ms)` rows.
pub(super) fn subtree(rows: &[(u32, u32, u64)], root: u32) -> Vec<u32> {
    let mut members = vec![root];
    let mut index = 0;
    while index < members.len() {
        let pid = members[index];
        index += 1;
        let children: Vec<u32> = rows.iter().filter(|row| row.1 == pid && !members.contains(&row.0)).map(|row| row.0).collect();
        members.extend(children);
    }
    members
}

/// 🧮 The CPU milliseconds of `root` and all its descendants.
pub(super) fn subtree_cpu(rows: &[(u32, u32, u64)], root: u32) -> u64 {
    let members = subtree(rows, root);
    rows.iter().filter(|row| members.contains(&row.0)).map(|row| row.2).fold(0u64, u64::saturating_add)
}

/// ⏳ Whether a process of the install tree stands in the queue of the host capacity gate: a request waiting for memory uses no CPU and is not stuck.
pub(super) fn tree_waits(queued: &[u64], tree: &[u32]) -> bool { queued.iter().any(|pid| tree.iter().any(|member| u64::from(*member) == *pid)) }

/// 📥 The pids that wait in the queue of the host capacity gate (`queue/*.json`, field `pid`); the directory is the gate's own (`SEMIO_HOST_CAPACITY_DIRECTORY` or `host-capacity` in the user cache).
/// @see ../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧬️schema/ledger.json `queueDirectory`
fn capacity_queue() -> Vec<u64> {
    let env = |name: &str| std::env::var(name).ok();
    let directory = env(text("capacityDirectoryEnvironment")).filter(|value| !value.is_empty()).map(PathBuf::from)
        .unwrap_or_else(|| crate::repo_cli::session_store::cache(&env).join(text("capacityDirectory")));
    let Ok(entries) = std::fs::read_dir(directory.join(text("capacityQueue"))) else { return Vec::new() };
    entries.filter_map(Result::ok).filter(|entry| entry.path().extension().is_some_and(|extension| extension == "json"))
        .filter_map(|entry| serde_json::from_slice::<Value>(&std::fs::read(entry.path()).ok()?).ok()?["pid"].as_u64()).collect()
}

/// 🕐 CPU milliseconds of a `ps` time (`[[dd-]hh:]mm:ss[.ff]`).
pub(super) fn parse_cpu_time(text: &str) -> Option<u64> {
    let (days, rest) = text.split_once('-').map_or((0u64, text), |(days, rest)| (days.parse().unwrap_or(0), rest));
    let mut seconds = 0f64;
    for part in rest.split(':') { seconds = seconds * 60.0 + part.parse::<f64>().ok()?; }
    Some(((days * 86400) as f64 * 1000.0 + seconds * 1000.0) as u64)
}

/// 📋 Every process of the machine as `(pid, parent, cpu_ms)`: `ps` on Unix, the process table of CIM on Windows.
fn process_table() -> Option<Vec<(u32, u32, u64)>> {
    #[cfg(unix)]
    {
        let output = Command::new("ps").args(["-A", "-o", "pid=,ppid=,time="]).output().ok()?;
        Some(String::from_utf8_lossy(&output.stdout).lines().filter_map(|line| {
            let mut words = line.split_whitespace();
            Some((words.next()?.parse().ok()?, words.next()?.parse().ok()?, parse_cpu_time(words.next()?)?))
        }).collect())
    }
    #[cfg(windows)]
    {
        let script = "Get-CimInstance Win32_Process | ForEach-Object { '{0} {1} {2}' -f $_.ProcessId,$_.ParentProcessId,[int64](($_.KernelModeTime+$_.UserModeTime)/10000) }";
        let output = Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", script]).output().ok()?;
        Some(String::from_utf8_lossy(&output.stdout).lines().filter_map(|line| {
            let mut words = line.split_whitespace();
            Some((words.next()?.parse().ok()?, words.next()?.parse().ok()?, words.next()?.parse().ok()?))
        }).collect())
    }
}

/// 📝 Publishes the progress record of the holder (atomic replace) for every waiter.
fn write_progress(directory: &Path, progress: Progress, now: u64, waiting: bool) {
    let (path, scratch) = (directory.join(text("progressFile")), directory.join(format!("{}.{}", text("progressFile"), std::process::id())));
    let row = json!({"pid": std::process::id(), "sinceMs": progress.since_ms, "cpuMs": progress.cpu_ms, "atMs": now, "waitingForCapacity": waiting});
    if std::fs::write(&scratch, row.to_string()).is_ok() && std::fs::rename(&scratch, &path).is_err() { let _ = std::fs::remove_file(&scratch); }
}

/// 📖 The progress record of the current holder with the time it was written, if one exists.
pub(super) fn read_progress(directory: &Path) -> Option<(Progress, u64, bool)> {
    let row: Value = serde_json::from_slice(&std::fs::read(directory.join(text("progressFile"))).ok()?).ok()?;
    Some((Progress { since_ms: row["sinceMs"].as_u64()?, cpu_ms: row["cpuMs"].as_u64()? }, row["atMs"].as_u64()?, row["waitingForCapacity"].as_bool()?))
}

/// 🔭 Samples the process tree of the install child `pid` every `progressSampleSeconds` until `done`, publishing the progress record; the record is removed at the end.
pub(super) fn watch_progress(directory: PathBuf, pid: u32, done: std::sync::Arc<std::sync::atomic::AtomicBool>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let step = number("progressCpuMilliseconds");
        let mut progress: Option<Progress> = None;
        while !done.load(std::sync::atomic::Ordering::Acquire) {
            if let Some(rows) = process_table() {
                let (now, cpu) = (now_ms(), subtree_cpu(&rows, pid));
                let waiting = tree_waits(&capacity_queue(), &subtree(&rows, pid));
                let next = progress.map_or_else(|| Progress::begin(now, cpu), |last| last.observe(now, cpu, step));
                progress = Some(next);
                write_progress(&directory, next, now, waiting);
            }
            let end = Instant::now() + Duration::from_secs(number("progressSampleSeconds"));
            while Instant::now() < end && !done.load(std::sync::atomic::Ordering::Acquire) { std::thread::sleep(Duration::from_millis(100)); }
        }
        let _ = std::fs::remove_file(directory.join(text("progressFile")));
    })
}

/// 🗣️ What a waiter says about the holder of the flight lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum HolderState { Quiet, Stalled, Queued }

/// 🐌 What a waiter says: its progress record is fresh (the holder still samples) and shows no progress for `stall` seconds; a holder whose install stands in the capacity queue is `Queued` (it waits for memory and uses no CPU), not `Stalled`.
pub(super) fn judge_holder(record: Option<(Progress, u64, bool)>, now: u64, stall: u64, sample: u64) -> HolderState {
    match record {
        Some((progress, at, waiting)) if now.saturating_sub(at) <= sample * 3000 && progress.stalled(now, stall) => if waiting { HolderState::Queued } else { HolderState::Stalled },
        _ => HolderState::Quiet,
    }
}

fn holder_pid(directory: &Path) -> String { read_progress_pid(directory).map_or_else(|| "?".to_owned(), |pid| pid.to_string()) }

fn read_progress_pid(directory: &Path) -> Option<u64> {
    serde_json::from_slice::<Value>(&std::fs::read(directory.join(text("progressFile"))).ok()?).ok()?["pid"].as_u64()
}

fn open(directory: &Path) -> std::io::Result<File> { OpenOptions::new().create(true).truncate(false).read(true).write(true).open(directory.join(text("lockFile"))) }

/// 🛫 Runs `install` at most once per machine and source snapshot: the caller that takes the lock installs and records, every other caller waits on the lock (watching generation, cancellation and the declared maximum through `watching`) and then observes the record.
pub(super) fn single_flight(directory: &Path, snapshot: &dyn Fn() -> Option<String>, baseline: &Option<String>, active: &dyn Fn() -> Option<String>, cancelled: &dyn Fn() -> bool,
    binary: &dyn Fn() -> PathBuf, timed_out: &dyn Fn(u64) -> String, say: &mut dyn FnMut(&str), install: &mut dyn FnMut(&str) -> Outcome) -> Outcome {
    let (began, clock) = (now_ms(), Instant::now());
    let file = match open(directory) { Ok(file) => file, Err(error) => return Outcome::Failed(error.to_string()) };
    let (mut announced, mut stalled_said) = (0, 0);
    loop {
        if cancelled() { return Outcome::Cancelled; }
        match file.try_lock() {
            Ok(()) => {
                if cancelled() { return Outcome::Cancelled; }
                let record = last(directory);
                if let Some(done) = observe(record.as_ref(), began, now_ms(), None, binary) { return done; }
                let nonce = nonce();
                record_holder(&file, &nonce);
                let outcome = match snapshot() {
                    Some(mine) if !cancelled() => {
                        observe(record.as_ref(), began, now_ms(), Some(&mine), binary).unwrap_or_else(|| {
                            let outcome = install(&nonce);
                            match &outcome {
                                Outcome::Installed(_) => write_record(directory, &Record { snapshot: mine, ok: true, at_ms: now_ms(), output: String::new() }),
                                Outcome::Failed(output) => write_record(directory, &Record { snapshot: mine, ok: false, at_ms: now_ms(), output: output.clone() }),
                                _ => {}
                            }
                            outcome
                        })
                    }
                    _ => Outcome::Cancelled,
                };
                let _ = file.set_len(0);
                let _ = file.unlock();
                return outcome;
            }
            Err(TryLockError::WouldBlock) => {
                let elapsed = clock.elapsed().as_secs();
                match step(baseline, number("maximumWaitSeconds"), &Observation { elapsed, active: active(), cancelled: cancelled() }) {
                    Step::Handoff => return Outcome::Installed(binary()),
                    Step::Cancelled => return Outcome::Cancelled,
                    Step::TimedOut => return Outcome::TimedOut(timed_out(elapsed)),
                    _ => {}
                }
                let seconds = elapsed / number("progressSeconds") * number("progressSeconds");
                if seconds > announced { announced = seconds; say(&super::WAITING.replace("{seconds}", &seconds.to_string())); }
                if seconds > stalled_said {
                    let verdict = judge_holder(read_progress(directory), now_ms(), number("stallSeconds"), number("progressSampleSeconds"));
                    if verdict != HolderState::Quiet {
                        stalled_said = seconds;
                        say(&(if verdict == HolderState::Queued { super::QUEUED } else { super::STALLED }).replace("{seconds}", &number("stallSeconds").to_string()).replace("{pid}", &holder_pid(directory)));
                    }
                }
                std::thread::sleep(Duration::from_millis(number("pollMilliseconds")));
            }
            Err(TryLockError::Error(error)) => return Outcome::Failed(error.to_string()),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
