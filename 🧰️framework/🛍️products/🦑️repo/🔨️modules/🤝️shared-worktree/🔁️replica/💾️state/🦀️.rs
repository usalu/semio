//! 💾️ The binary container of the local replica state in Rust, byte-compatible with `./🟦️.ts` and the Python oracle `./🧪️tests/🐍️.py`: a `state.ckp` checkpoint and the `state.wal` delta log, every integer little-endian. All numbers come from `Layout` of `./🧬️schema/🔣️.json`.
//! @see ./🧬️schema/🔣️.json

#[path = "📸️checkpoint/🦀️.rs"]
pub mod checkpoint;
#[path = "🪵️wal/🦀️.rs"]
pub mod wal;

use serde_json::Value;
use std::{fmt, io, sync::LazyLock};

static LAYOUT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).expect("state schema")["definitions"]["Layout"]["const"].clone());

/// 📐️ One number of `Layout`.
pub(crate) fn layout(key: &str) -> u64 { LAYOUT[key].as_u64().unwrap_or_else(|| panic!("layout {key}")) }

/// 📐️ One text of `Layout`.
pub(crate) fn magic(key: &str) -> &'static [u8] { LAYOUT[key].as_str().expect("layout magic").as_bytes() }

/// 🧩️ The element type of a checkpoint part (`memo:<name>` parts are opaque bytes).
pub fn part_type(name: &str) -> Option<&'static str> { if name.starts_with("memo:") { Some("u8") } else { LAYOUT["parts"][name].as_str() } }

/// 📐️ The byte width of one element of a part type.
pub fn part_width(kind: &str) -> usize { match kind { "u16" => 2, "u32" | "i32" => 4, "f64" => 8, _ => 1 } }

/// ☠️ Why a checkpoint or a log failed its closed shape, its length or its checksum.
#[derive(Debug)]
pub enum Error { Corrupt(&'static str), Killed, Cancelled, Io(io::Error) }

impl From<io::Error> for Error { fn from(error: io::Error) -> Self { Error::Io(error) } }

impl Error {
    /// 🗣️ The message in `en` or `de`; no language is assumed.
    pub fn message(&self, german: bool) -> String {
        match (self, german) {
            (Error::Corrupt(what), false) => format!("Closed replica state required: {what}"),
            (Error::Corrupt(what), true) => format!("Geschlossener Replica-Zustand erforderlich: {what}"),
            (Error::Killed, false) => "Killed by injection".into(),
            (Error::Killed, true) => "Durch Injektion abgebrochen".into(),
            (Error::Cancelled, false) => "cancelled".into(),
            (Error::Cancelled, true) => "abgebrochen".into(),
            (Error::Io(error), _) => error.to_string(),
        }
    }
}

impl fmt::Display for Error { fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result { out.write_str(&self.message(false)) } }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
