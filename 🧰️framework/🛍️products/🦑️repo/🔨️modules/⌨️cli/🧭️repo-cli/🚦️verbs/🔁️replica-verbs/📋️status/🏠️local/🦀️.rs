//! 🏠️ A local replica observation from small operational receipts and the kernel's process identity.
//! @see ../../🧬️schema/🔣️.json `LocalStatus`

use super::super::{declared, Context, Voice};
use semio_framework_process_identity::{observe_process_link, Birth};
use semio_framework_replica_lock::{paths, policy, wall_ms};
use serde_json::{json, Value};
use std::{fs, io::Read, path::{Path, PathBuf}, time::UNIX_EPOCH};

fn open(path: &Path) -> Option<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)] {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    options.open(path).ok()
}

fn receipt(path: &Path) -> Option<(Value, u64)> {
    let maximum = declared("LocalStatusPolicy")["maximumReceiptBytes"].as_u64().expect("local status receipt limit");
    if !fs::symlink_metadata(path).ok()?.is_file() { return None; }
    let file = open(path)?;
    let held = file.metadata().ok()?;
    if !held.is_file() || held.len() > maximum { return None; }
    let mut bytes = Vec::new();
    file.take(maximum + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > maximum { return None; }
    let modified = held.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis().try_into().ok()?;
    Some((serde_json::from_slice(&bytes).ok()?, modified))
}

fn record(path: &Path) -> Value { receipt(path).map_or(Value::Null, |(value, _)| value) }

fn entry(environment: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let home = environment("HOME").or_else(|| environment("USERPROFILE")).unwrap_or_default();
    if home.is_empty() && environment("SEMIO_FLEET_ENTRY_DIR").is_none() { return None; }
    let platform = if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" };
    let entry = PathBuf::from(semio_framework_replica_entry::directory(environment, platform, &home));
    entry.is_absolute().then_some(entry)
}

fn positive(value: &Value) -> Option<u64> { value.as_u64().filter(|value| *value > 0) }

fn age(now: u64, wall_ms: &Value) -> Option<u64> {
    now.checked_sub(positive(wall_ms)?).filter(|age| *age <= policy("beatStaleMilliseconds"))
}

fn birth_matches(observed: u64, reported: u64) -> bool { observed.abs_diff(reported) <= 3_000 }

fn daemon(lock: &Value, beat: &Value, now: u64, observe: &dyn Fn(u64) -> Option<Birth>) -> Option<(Value, Birth)> {
    let pid = positive(&beat["pid"])?;
    let start = positive(&beat["startMs"])?;
    let phase = beat["phase"].as_str().filter(|phase| matches!(*phase, "boot" | "open" | "run"))?;
    let beat_age = age(now, &beat["wallMs"])?;
    if lock["version"] != 1 || beat["version"] != 1 || lock["pid"] != pid || lock["startMs"] != start { return None; }
    if start > now || start > positive(&beat["wallMs"])? { return None; }
    let birth = observe(pid).filter(|birth| birth_matches(birth.start_ms, start))?;
    Some((json!({"pid": pid, "startMs": start, "phase": phase, "beatAgeMs": beat_age}), birth))
}

fn supervisor(boot: &Value, beat: &Value, birth: Birth, now: u64) -> Option<Value> {
    let pid = positive(&boot["pid"])?;
    let started = positive(&boot["child"]["startedMs"])?;
    if boot["version"] != 1 || birth.parent != pid || beat["parent"] != pid || boot["child"]["pid"] != beat["pid"] || !birth_matches(birth.start_ms, started) || started > now { return None; }
    age(now, &boot["wallMs"])?;
    Some(json!({"pid": pid, "childStartedMs": started, "native": boot["child"]["native"].as_bool()?}))
}

fn readiness(marker: Option<&(Value, u64)>, daemon: &Value, now: u64) -> Option<&'static str> {
    let (marker, modified) = marker?;
    let pid = positive(&daemon["pid"])?;
    if marker["pid"] != pid || *modified < positive(&daemon["startMs"])? || *modified > now { return None; }
    Some(if marker["waiting"].as_bool()? { "waiting" } else { "ready" })
}

fn staged(gate: &Value, now: u64) -> Option<Value> {
    let at = positive(&gate["atMs"]).filter(|at| *at <= now)?;
    let sha = gate["sha256"].as_str().filter(|sha| sha.len() == 64 && sha.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')))?;
    (gate["version"] == 1 && gate["ok"] == true).then(|| json!({"sha256": sha, "atMs": at}))
}

fn report(worktree: &Path, environment: &dyn Fn(&str) -> Option<String>) -> Value {
    let local = paths(worktree);
    let lock = record(&local.lock);
    let beat = record(&local.beat);
    let ready = receipt(&local.directory.join("boot").join("ready.json"));
    let entry = entry(environment).filter(|entry| {
        let manifest = record(&entry.join("entry.json"));
        manifest["version"] == 1 && manifest["worktree"].as_str().is_some_and(|root| Path::new(root) == worktree)
    });
    let boot = entry.as_ref().map_or(Value::Null, |entry| record(&entry.join("state.json")));
    let gate = entry.as_ref().map_or(Value::Null, |entry| record(&entry.join("native").join("gate.json")));
    let now = wall_ms();
    let (daemon, supervisor) = daemon(&lock, &beat, now, &observe_process_link).map_or((Value::Null, None), |(daemon, birth)| (daemon, supervisor(&boot, &beat, birth, now)));
    json!({"version": 1, "source": "native", "scope": "local", "observedAtMs": now,
        "ready": readiness(ready.as_ref(), &daemon, now).unwrap_or("unavailable"),
        "daemon": daemon, "supervisor": supervisor, "stagedNative": staged(&gate, now)})
}

pub(super) fn run(context: &mut Context<'_>, voice: &Voice, worktree: &Path, json: bool) -> Result<i32, String> {
    if (context.cancelled)() { return Ok(130); }
    let report = report(worktree, context.environment);
    if (context.cancelled)() { return Ok(130); }
    if json {
        (context.write)(&report.to_string());
    } else {
        if let Some(pid) = report["daemon"]["pid"].as_u64() {
            voice.say(context, "status.local.daemon", &[("pid", pid.to_string()), ("age", report["daemon"]["beatAgeMs"].to_string())])?;
        } else {
            voice.say(context, "status.local.daemon.unavailable", &[])?;
        }
        let ready = report["ready"].as_str().expect("local status readiness");
        voice.say(context, &format!("status.local.{ready}"), &[])?;
        if let Some(sha) = report["stagedNative"]["sha256"].as_str() {
            voice.say(context, "status.local.staged", &[("sha", sha.to_owned())])?;
        }
    }
    Ok(0)
}

#[cfg(test)]
#[path = "../../🧪️tests/🏠️local/🦀️.rs"]
mod tests;
