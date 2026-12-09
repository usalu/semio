//! 💿️ Is the macOS disk arbitration daemon wedged: a bounded `diskutil list` probe, the diskutil and hdiutil processes that hang and the image helpers that back no attached image, as doctor facts; it only reads and never tries the recovery, which needs root.
//! @see ../../🧬️schema/🔣️.json

use super::super::ports::{Ran, Runner};
use semio_framework_repo_doctor::{Json, Q, POLICY};
use std::time::Duration;

const DISKUTIL: &str = "/usr/sbin/diskutil";
const HDIUTIL: &str = "/usr/bin/hdiutil";

fn program(command: &str) -> &str { command.split_whitespace().next().unwrap_or("").rsplit('/').next().unwrap_or("") }

/// 🔬️ The state of the daemon as one fact row; `None` where the platform has no disk arbitration.
pub fn observe(platform: &str, runner: &dyn Runner, table: &[Json], cancelled: &(dyn Fn() -> bool + Sync)) -> Option<Json> {
    if platform != "darwin" { return None; }
    let policy = POLICY.g("diskArbitration");
    let seconds = |key: &str| policy.g(key).n() as u64;
    let probe = match runner.run(DISKUTIL, &["list"], Duration::from_secs(seconds("listProbeSeconds")), cancelled) {
        Ran::Done { exit: Some(0), .. } => "answered",
        Ran::TimedOut => "timedOut",
        _ => "failed",
    };
    let hung: Vec<&str> = policy.g("hungPrograms").as_array().iter().map(|row| row.s()).collect();
    let hung_processes = table.iter().filter(|row| row.g("ageSeconds").n() >= policy.g("hungAgeSeconds").n() && hung.contains(&program(row.g("command").s()))).count();
    let helpers = table.iter().filter(|row| program(row.g("command").s()) == policy.g("helperProgram").s()).count();
    let attached = match runner.run(HDIUTIL, &["info"], Duration::from_secs(seconds("inventorySeconds")), cancelled) {
        Ran::Done { exit: Some(0), stdout } => Some(stdout.lines().filter(|line| line.starts_with("image-path")).count()),
        _ => None,
    };
    Some(Json::obj().with("probe", Json::str(probe)).with("probeSeconds", Json::Int(seconds("listProbeSeconds") as i64)).with("hungProcesses", Json::Int(hung_processes as i64)).with("orphanImageHelpers", attached.map_or(Json::Null, |images| Json::Int(helpers.saturating_sub(images) as i64))))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
