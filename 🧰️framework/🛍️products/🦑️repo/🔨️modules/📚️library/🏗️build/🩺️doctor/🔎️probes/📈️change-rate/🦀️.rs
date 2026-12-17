//! 📈️ How many files of the worktree changed within the last minute: the load the machine's file-event service (`fseventsd` on macOS) has to log for this tree, counted by one bounded walk over the modification times and scaled to one minute; it only reads.
//! @see ../../🧬️schema/🔣️.json

use semio_framework_repo_doctor::{Json, Q, POLICY};
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

/// 📡️ The change rate the replica daemon states in its status record (`changes`, counted from every applied and every local event, exact and free): `None` when no daemon runs (the record is missing, older than the policy's fresh seconds or carries no `changes`), then the caller walks.
pub fn from_replica(status: &Json, now_ms: u64) -> Option<Json> {
    let policy = POLICY.g("changeRate");
    let changes = status.g("changes");
    let rate = changes.g("eventsPerMinute").on()?;
    let age = (now_ms as f64 - status.g("wallMs").on()?) / 1000.0;
    if !(age <= policy.g("replicaFreshSeconds").n()) { return None; }
    Some(Json::obj().with("changesPerMinute", Json::Float(rate)).with("source", Json::str("replica")).with("windowSeconds", Json::Int((changes.g("windowMilliseconds").n() / 1000.0).round().max(1.0) as i64)).with("scanned", Json::Int(0)).with("truncated", Json::Bool(false)))
}

/// 🔬️ The change rate of the tree below `root` at `now`: files whose modification time lies within the policy window, entries seen and whether the walk hit its entry, time or cancellation bound (a lower bound then).
pub fn observe(root: &Path, now: SystemTime, cancelled: &(dyn Fn() -> bool + Sync)) -> Json {
    let policy = POLICY.g("changeRate");
    let (window, limit) = (policy.g("windowSeconds").n() as u64, policy.g("walkEntries").n() as usize);
    let deadline = Instant::now() + Duration::from_millis(policy.g("walkMilliseconds").n() as u64);
    let skip: Vec<&str> = policy.g("skipDirectories").as_array().iter().map(|row| row.s()).collect();
    let since = now.checked_sub(Duration::from_secs(window)).unwrap_or(SystemTime::UNIX_EPOCH);
    let (mut stack, mut seen, mut changed, mut truncated) = (vec![root.to_path_buf()], 0usize, 0u64, false);
    'walk: while let Some(directory) = stack.pop() {
        let Ok(names) = std::fs::read_dir(&directory) else { continue };
        for item in names.flatten() {
            if seen >= limit || Instant::now() >= deadline || cancelled() { truncated = true; break 'walk; }
            seen += 1;
            let Ok(kind) = item.file_type() else { continue };
            if kind.is_dir() { if !skip.contains(&item.file_name().to_string_lossy().as_ref()) { stack.push(item.path()); } continue; }
            if !kind.is_file() { continue; }
            if item.metadata().ok().and_then(|facts| facts.modified().ok()).is_some_and(|time| time >= since && time <= now) { changed += 1; }
        }
    }
    Json::obj().with("changesPerMinute", Json::Float(changed as f64 * 60.0 / window as f64)).with("source", Json::str("walk")).with("windowSeconds", Json::Int(window as i64)).with("scanned", Json::Int(seen as i64)).with("truncated", Json::Bool(truncated))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
