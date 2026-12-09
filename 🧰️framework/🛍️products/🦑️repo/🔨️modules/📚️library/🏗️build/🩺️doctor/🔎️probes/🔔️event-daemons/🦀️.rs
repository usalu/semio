//! 🔔️ Do the macOS event and metadata daemons (`fseventsd`, `mds`, `mds_stores`) hold more memory or CPU than the declared bounds: the rows of the process table that belong to them, as doctor facts; it only reads and never restarts a daemon, which needs root.
//! @see ../../🧬️schema/🔣️.json

use semio_framework_repo_doctor::{Json, Q, POLICY};

fn program(command: &str) -> &str { command.split_whitespace().next().unwrap_or("").rsplit('/').next().unwrap_or("") }

/// 🔬️ One fact row per running daemon of the policy, in process-table order; `None` where the platform has none of them.
pub fn observe(platform: &str, table: &[Json]) -> Option<Json> {
    if platform != "darwin" { return None; }
    let named: Vec<&str> = POLICY.g("eventDaemons").g("programs").as_array().iter().map(|row| row.s()).collect();
    Some(Json::arr(table.iter().filter(|row| named.contains(&program(row.g("command").s()))).map(|row| Json::obj().with("program", Json::str(program(row.g("command").s()))).with("pid", Json::Int(row.g("pid").n() as i64)).with("rssMegabytes", Json::Float(row.g("rssMegabytes").n())).with("cpuPercent", Json::Float(row.g("cpuPercent").n())))))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
