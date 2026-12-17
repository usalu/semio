//! 🈵️ The recovery of a Cargo launch from a full disk: whether a text or an I/O error says that the disk is full, the retries of a command that found its disk full and the critical free bytes of the host volume below which no new lane starts.
//! Pure decisions are schema-first from `🧬️schema/🔣️.json`; every effect (collection, measuring) sits behind a port the Cargo session supplies.
//! @see ../🧬️schema/🔣️.json
//! @see https://man7.org/linux/man-pages/man3/errno.3.html

use semio_framework_repo_cargo_lanes::{bilingual, joined};
use serde_json::Value;
use std::fmt;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("out of space schema"));

/// 🪫️ The authored relief policy of the host volume.
pub fn relief() -> &'static Value { &SCHEMA["definitions"]["Relief"]["const"] }

/// 🔁️ The authored recovery policy of the launcher.
pub fn recovery() -> &'static Value { &SCHEMA["definitions"]["Recovery"]["const"] }

fn number(source: &Value, name: &str) -> i64 { source[name].as_i64().unwrap_or_else(|| panic!("schema number {name}")) }

fn gib(bytes: i64) -> String {
    let tenths = (bytes * 10 + (1 << 29)).div_euclid(1 << 30);
    format!("{}.{} GiB", tenths / 10, tenths % 10)
}

/// 🚧️ The host free bytes below which no lane birth starts.
pub fn critical_host_free_bytes() -> u64 { number(relief(), "criticalHostFreeBytes").max(0) as u64 }

/// 🛑️ The host volume is below its critical watermark and stays there after one collection.
#[derive(Clone, Debug, PartialEq)]
pub struct HostCritical { pub partition: String, pub free_bytes: i64 }

impl HostCritical {
    /// 💬️ The refusal in both languages.
    pub fn text(&self) -> (String, String) {
        bilingual(&relief()["messages"], "critical", &[("partition", self.partition.clone()), ("free", gib(self.free_bytes)), ("critical", gib(number(relief(), "criticalHostFreeBytes"))), ("command", relief()["command"].as_str().unwrap_or("").to_owned())])
    }
}

impl fmt::Display for HostCritical { fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { formatter.write_str(&joined(&self.text())) } }

/// 🔌️ What the critical-watermark guard touches.
pub trait CriticalPorts {
    /// 💽️ The free bytes of the host volume now.
    fn host_free(&mut self) -> i64;
    /// ♻️ One bounded, cancellable collection.
    fn collect(&mut self) -> Result<(), String>;
}

/// 🚧️ Lets a lane birth start only while the host volume has its critical free bytes: below them it collects once and measures again, then refuses. Answers the free bytes it saw.
pub fn require_host_above_critical<P: CriticalPorts>(partition: &str, ports: &mut P) -> Result<i64, HostCritical> {
    let critical = number(relief(), "criticalHostFreeBytes");
    let free = ports.host_free();
    if free >= critical { return Ok(free); }
    let _ = ports.collect();
    let free = ports.host_free();
    if free < critical { Err(HostCritical { partition: partition.to_owned(), free_bytes: free }) } else { Ok(free) }
}

/// 🔄️ What a command that may run out of space answers.
pub trait Execution {
    /// 🈵️ Whether the command found its disk full.
    fn full(&self) -> bool;
}

/// 🔄️ Runs a command; while it reports a full disk and retries remain, hands the failed run to `collect` and runs again. A `collect` that answers `Err` ends the retries and that run is the answer (the volumes are still short); otherwise the command returned is the last one run; `still_full` is called when a retry failed too.
pub fn retry_when_full<E: Execution>(mut run: impl FnMut() -> E, mut collect: impl FnMut(E) -> Result<(), E>, mut still_full: impl FnMut(), retries: Option<i64>) -> E {
    let retries = retries.unwrap_or_else(|| number(recovery(), "outOfSpaceRetries"));
    let mut execution = run();
    let mut attempt = 0;
    while execution.full() && attempt < retries {
        if let Err(held) = collect(execution) { return held; }
        execution = run();
        if execution.full() { still_full(); }
        attempt += 1;
    }
    execution
}

/// 💽️ Whether a text says that the disk is full: POSIX and Windows error names or native runtime and database diagnostic text.
pub fn disk_full_text(text: &str) -> bool {
    let lower = text.to_lowercase();
    ["enospc", "edquot", "no space left on device", "database or disk is full", "sqlite_full", "disk quota exceeded", "not enough space on the disk", "nicht genügend speicherplatz auf dem datenträger"].iter().any(|needle| lower.contains(needle))
        || lower.match_indices("the disk is full").any(|(at, found)| !lower[..at].chars().next_back().is_some_and(word) && !lower[at + found.len()..].chars().next().is_some_and(word))
}

fn word(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

/// 💽️ Whether an I/O error says that the disk is full: the error code of the host or its text.
pub fn io_disk_full(error: &std::io::Error) -> bool {
    error.raw_os_error().is_some_and(|code| if cfg!(windows) { matches!(code, 112 | 39) } else if cfg!(target_os = "macos") { matches!(code, 28) } else { matches!(code, 28 | 122) }) || disk_full_text(&error.to_string())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
