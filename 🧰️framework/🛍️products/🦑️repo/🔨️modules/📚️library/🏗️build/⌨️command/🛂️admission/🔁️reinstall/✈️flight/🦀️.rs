//! ✈️ One install per machine: every stale caller takes the same advisory lock in the installation root; the holder installs and records the result with the source snapshot it ran on, every other caller waits and then observes that record instead of installing again, and a failed install is not run again while the snapshot is unchanged.
//! @see ../../🧬️schema/🔁️reinstall.json

use super::{number, step, text, Observation, Outcome, Step, POLICY};
use serde_json::{json, Value};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// 🕰 Milliseconds since the epoch.
pub(super) fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

fn strings(key: &str) -> Vec<&'static str> { POLICY[key].as_array().expect("snapshot list").iter().filter_map(Value::as_str).collect() }

/// 📸 The source snapshot of a checkout: SHA-256 over the sorted path, size and modification time of every file below `root` except build output (the lists of the scheduler policy), `unbounded` plus the time when the walk exceeds its bound, so such a snapshot never repeats.
pub(super) fn snapshot(root: &Path, now: u64) -> String {
    let (skips, prefixes, maximum) = (strings("snapshotSkips"), strings("snapshotSkipPrefixes"), number("snapshotMaximumEntries") as usize);
    let (mut rows, mut pending) = (Vec::<String>::new(), vec![root.to_path_buf()]);
    while let Some(directory) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else { return format!("unreadable:{now}") };
        for entry in entries.map_while(Result::ok) {
            let name = entry.file_name().to_string_lossy().into_owned();
            if skips.contains(&name.as_str()) || prefixes.iter().any(|prefix| name.starts_with(prefix)) { continue; }
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() { pending.push(entry.path()); continue; }
            let Ok(meta) = entry.metadata() else { continue };
            let at = meta.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |elapsed| elapsed.as_millis());
            rows.push(format!("{}\0{}\0{at}", entry.path().strip_prefix(root).unwrap_or(&entry.path()).display(), meta.len()));
            if rows.len() > maximum { return format!("unbounded:{now}"); }
        }
    }
    rows.sort();
    semio_framework_hash::sha256_hex(format!("{}\n{}", root.display(), rows.join("\n")).as_bytes())
}

/// 🧩 The directories whose edits can change what the install builds: the module directory (the parent of its `📦️packages` directory) of the repo-cli manifest and of every path dependency below it, plus the declared extra directories of the TypeScript loader closure; an edit anywhere else of the shared tree does not matter to the install.
pub(super) fn closure(root: &Path) -> Vec<PathBuf> {
    let mut scopes = closure_of(&root.join(text("closureManifest")));
    scopes.extend(strings("closureExtra").into_iter().map(|extra| root.join(extra)));
    scopes.sort();
    scopes.dedup();
    scopes
}

/// 🧩 The module directories of one manifest and of every path dependency below it.
pub(super) fn closure_of(manifest: &Path) -> Vec<PathBuf> {
    let (mut seen, mut pending, mut scopes) = (std::collections::HashSet::<PathBuf>::new(), vec![manifest.to_path_buf()], Vec::<PathBuf>::new());
    while let Some(manifest) = pending.pop() {
        let Some(directory) = manifest.parent().and_then(|path| path.canonicalize().ok()) else { continue };
        if !seen.insert(directory.clone()) { continue; }
        let Ok(body) = std::fs::read_to_string(directory.join("Cargo.toml")) else { continue };
        let scope: PathBuf = directory.components().take_while(|part| part.as_os_str() != "📦️packages").collect();
        scopes.push(scope);
        for line in body.lines() {
            let Some(at) = line.find("path = \"") else { continue };
            let Some(relative) = line[at + 8..].split('"').next() else { continue };
            let target = directory.join(relative);
            if target.join("Cargo.toml").is_file() { pending.push(target.join("Cargo.toml")); }
        }
    }
    scopes
}

/// 🤫 The first source file below one of `scopes` (build output skipped like the snapshot does) that was modified within the last `window_ms` milliseconds, `None` when the closure has been quiet that long: a peer's half-done edit is still in flight there.
pub(super) fn recent_edit(scopes: &[PathBuf], now_ms: u64, window_ms: u64) -> Option<PathBuf> {
    let (skips, prefixes) = (strings("snapshotSkips"), strings("snapshotSkipPrefixes"));
    let mut pending: Vec<PathBuf> = scopes.to_vec();
    while let Some(directory) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else { continue };
        for entry in entries.map_while(Result::ok) {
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

/// 🔁 What a caller that arrived after this record may do: observe a record written since it began, refuse a failure of the same snapshot that is still inside the backoff, or run the install.
pub(super) fn observe(record: Option<&Record>, began: u64, now: u64, snapshot: &str, binary: &dyn Fn() -> PathBuf) -> Option<Outcome> {
    let record = record?;
    let since = record.at_ms >= began;
    let held = !record.ok && record.snapshot == snapshot && now.saturating_sub(record.at_ms) < number("failureBackoffSeconds") * 1000;
    match (record.ok, since, held) {
        (true, true, _) => Some(Outcome::Installed(binary())),
        (false, true, _) | (false, _, true) => Some(Outcome::Failed(record.output.clone())),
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

/// 🔒 Whether another process holds the flight right now: the lock is tried without waiting and released again at once.
pub(super) fn held(directory: &Path) -> bool {
    let Ok(file) = open(directory) else { return false };
    match file.try_lock() { Ok(()) => { let _ = file.unlock(); false } Err(TryLockError::WouldBlock) => true, Err(TryLockError::Error(_)) => false }
}

fn open(directory: &Path) -> std::io::Result<File> { OpenOptions::new().create(true).truncate(false).read(true).write(true).open(directory.join(text("lockFile"))) }

/// 🛫 Runs `install` at most once per machine and source snapshot: the caller that takes the lock installs and records, every other caller waits on the lock (watching generation, cancellation and the declared maximum through `watching`) and then observes the record.
pub(super) fn single_flight(directory: &Path, snapshot: &dyn Fn() -> String, baseline: &Option<String>, active: &dyn Fn() -> Option<String>, cancelled: &dyn Fn() -> bool,
    binary: &dyn Fn() -> PathBuf, timed_out: &dyn Fn(u64) -> String, say: &mut dyn FnMut(&str), install: &mut dyn FnMut(&str) -> Outcome) -> Outcome {
    let (began, clock) = (now_ms(), Instant::now());
    let file = match open(directory) { Ok(file) => file, Err(error) => return Outcome::Failed(error.to_string()) };
    let mut announced = 0;
    loop {
        match file.try_lock() {
            Ok(()) => {
                let mine = snapshot();
                if let Some(done) = observe(last(directory).as_ref(), began, now_ms(), &mine, binary) { let _ = file.unlock(); return done; }
                let nonce = nonce();
                record_holder(&file, &nonce);
                let outcome = install(&nonce);
                let _ = file.set_len(0);
                match &outcome {
                    Outcome::Installed(_) => write_record(directory, &Record { snapshot: mine, ok: true, at_ms: now_ms(), output: String::new() }),
                    Outcome::Failed(output) => write_record(directory, &Record { snapshot: mine, ok: false, at_ms: now_ms(), output: output.clone() }),
                    _ => {}
                }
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
                std::thread::sleep(Duration::from_millis(number("pollMilliseconds")));
            }
            Err(TryLockError::Error(error)) => return Outcome::Failed(error.to_string()),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
