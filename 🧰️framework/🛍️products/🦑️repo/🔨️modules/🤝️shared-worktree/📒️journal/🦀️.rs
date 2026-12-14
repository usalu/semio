//! 📒️ The store client of the shared worktree journal in Rust, byte-compatible with `./🟦️.ts`: the hybrid clock, the closed events, heads and cursors, the append of segments with torn-tail repair, the head and flat-head publication, the cursor reads and the fold, the immutable blobs, the snapshots and the reclaim of staging files. Every constant comes from `./🧬️schema/🔣️.json`.
//! @see ./🧬️schema/🔣️.json

#[path = "✍️append/🦀️.rs"]
pub mod append;
#[path = "🛢️blob/🦀️.rs"]
pub mod blob;
#[path = "🐘️clone/🦀️.rs"]
mod clone;
#[path = "🧾️event/🦀️.rs"]
pub mod event;
#[path = "🧮️fold/🦀️.rs"]
pub mod fold;
#[path = "🕰️hlc/🦀️.rs"]
pub mod hlc;
#[path = "🚧️faults/🦀️.rs"]
pub mod faults;
#[path = "🧬️lineage/🦀️.rs"]
pub mod lineage;
#[path = "📖️read/🦀️.rs"]
pub mod read;
#[path = "🧹️reclaim/🦀️.rs"]
pub mod reclaim;
#[path = "🔭️rounds/🦀️.rs"]
pub mod rounds;
#[path = "📸️snapshot/🦀️.rs"]
pub mod snapshot;
#[path = "🗂️store/🦀️.rs"]
pub mod store;

use serde_json::Value;
use std::{fmt, io, sync::LazyLock};

pub(crate) const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

static DEFINITIONS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("journal schema")["definitions"].clone());

/// 📐️ One constant of `StorePolicy` of the schema.
pub(crate) fn policy(key: &str) -> u64 { DEFINITIONS["StorePolicy"]["const"][key].as_u64().unwrap_or_else(|| panic!("store policy {key}")) }

/// 📐️ The maximum number of events in one segment (`SegmentPolicy`).
pub(crate) fn segment_events() -> u64 { DEFINITIONS["SegmentPolicy"]["const"]["maximumEvents"].as_u64().expect("segment policy") }

/// 🧮️ The number of events a full journal segment holds, as the store policy declares it.
pub fn segment_capacity() -> u64 { segment_events() }

/// 🌐️ The language of a message; there is no default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language { En, De }

/// 🚫️ Why a journal operation did not complete.
#[derive(Debug)]
pub enum Error {
    /// 🛡️ A value that is not of the closed shape: what was required and the offending text.
    Refused(&'static str, String),
    /// 🕰️ The clock cannot issue or accept a value.
    Clock(String),
    /// 💥️ A segment line that cannot be read: origin, segment name, byte, reason; `newer` when it is of a later event version.
    Corrupt { origin: String, segment: String, byte: u64, reason: String, newer: bool },
    /// 🛑️ The caller cancelled between steps.
    Cancelled,
    Io(io::Error),
}

impl From<io::Error> for Error { fn from(error: io::Error) -> Self { Error::Io(error) } }

impl Error {
    /// 🗣️ The message in the requested language.
    pub fn message(&self, language: Language) -> String {
        let pick = |en: String, de: String| if language == Language::En { en } else { de };
        match self {
            Error::Refused(what, text) => pick(format!("Closed fleet {what} required: {text}"), format!("Geschlossene Flottenform {what} erforderlich: {text}")),
            Error::Clock(text) => pick(format!("Fleet clock: {text}"), format!("Flottenuhr: {text}")),
            Error::Corrupt { origin, segment, byte, reason, newer: true } => pick(format!("Fleet segment {segment} of {origin} holds an unsupported event version at byte {byte}: this daemon cannot read it and waits for newer code ({reason})"), format!("Flottensegment {segment} von {origin} enthaelt bei Byte {byte} eine nicht unterstuetzte Ereignisversion: dieser Daemon kann sie nicht lesen und wartet auf neueren Code ({reason})")),
            Error::Corrupt { origin, segment, byte, reason, .. } => pick(format!("Fleet segment {segment} of {origin} is corrupt at byte {byte}: {reason}"), format!("Flottensegment {segment} von {origin} ist bei Byte {byte} beschaedigt: {reason}")),
            Error::Cancelled => pick("cancelled".into(), "abgebrochen".into()),
            Error::Io(error) => error.to_string(),
        }
    }
}

impl fmt::Display for Error { fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result { out.write_str(&self.message(Language::En)) } }

/// 🛑️ The cooperative cancellation of a long operation: polled between steps.
pub type Cancelled<'a> = &'a dyn Fn() -> bool;

pub(crate) fn check(cancelled: Cancelled<'_>) -> Result<(), Error> { if cancelled() { Err(Error::Cancelled) } else { Ok(()) } }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/🛢️blobs.rs"]
mod blob_tests;
