//! 📖️ Reading the lock and the beat: who holds the lock and whether that holder is dead.
//! @see ../🧬️schema/🔣️.json `Held`

use super::{policy, resilience, Paths};
use semio_framework_process_identity::{boot_epoch, process_is_absent, process_start};
use serde_json::Value;
use std::{fs, io, path::Path};

/// 👤️ The holder named by a lock file and the verdict whether it is dead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held { pub pid: u64, pub stale: bool }

/// 🥾️ The boot time of this machine in epoch milliseconds, 0 when unreadable.
pub fn boot_ms() -> u64 { boot_epoch().unwrap_or(0) }

/// 🫀️ Whether the process `{pid, start_ms}` lives: a record without creation time is taken as alive, a pid that exists with another creation time is another process.
pub fn holder_alive(pid: u64, start_ms: u64) -> bool {
    if start_ms == 0 { return true; }
    if process_is_absent(pid) { return false; }
    process_start(pid).is_none_or(|seen| seen.abs_diff(start_ms) <= 3000)
}

/// 🫀️ The pid of the daemon whose beat file is valid, whose process exists and whose last write is at most `beatStaleMilliseconds` old.
pub fn beat_pid(paths: &Paths, now: u64) -> Option<u64> {
    let text = fs::read_to_string(&paths.beat).ok()?;
    if resilience("Beat").validate_json(&text).is_err() { return None; }
    let value: Value = serde_json::from_str(&text).ok()?;
    let (pid, start, wall) = (value["pid"].as_u64()?, value["startMs"].as_u64()?, value["wallMs"].as_u64()?);
    (holder_alive(pid, start) && now.saturating_sub(wall) <= policy("beatStaleMilliseconds")).then_some(pid)
}

/// 🔍️ Reads the lock: `None` when absent. A holder record is judged by the liveness of its process (a heartbeat holder with an old file only while its beat names it, a holder of another boot once the file is old); an unreadable file is stale after `unreadableStaleMilliseconds`. `beat` returns the pid of the live beat.
pub fn read_lock(file: &Path, now: u64, beat: &dyn Fn() -> Option<u64>) -> io::Result<Option<Held>> {
    let text = match fs::read_to_string(file) { Ok(text) => text, Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None), Err(error) => return Err(error) };
    let age = fs::metadata(file).and_then(|meta| meta.modified()).ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map(|time| now.saturating_sub(time.as_millis() as u64));
    if let Ok(value) = serde_json::from_str::<Value>(&text) {
        if let Some(pid) = value["pid"].as_u64().filter(|pid| *pid >= 1) {
            let start = value["startMs"].as_u64().unwrap_or(0);
            let own = pid == u64::from(std::process::id());
            let mut stale = !holder_alive(pid, start);
            if !stale && !own {
                let age = age.unwrap_or(0);
                if value["hb"] == true && age > policy("staleHeartbeatMilliseconds") { stale = beat() != Some(pid); }
                else if value["bootMs"].as_u64().is_some_and(|boot| boot.abs_diff(boot_ms()) > policy("bootToleranceMilliseconds")) && age > policy("bootAgeMilliseconds") { stale = true; }
            }
            return Ok(Some(Held { pid, stale }));
        }
    }
    Ok(Some(Held { pid: 0, stale: age.is_none_or(|age| age > policy("unreadableStaleMilliseconds")) }))
}
