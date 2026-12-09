//! 🏺 The declared policy and messages of the area `cargo-unit-hashes`: the schema embedded once, the policy words and numbers, the message texts and the byte formatting every stage of the area shares.
//! @see ./🔣️.json

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("unit hash schema"));

pub fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }
pub fn word(name: &str) -> &'static str { policy()[name].as_str().expect("policy word") }
pub fn number(name: &str) -> u64 { policy()[name].as_u64().expect("policy number") }
pub fn words(name: &str) -> Vec<&'static str> { policy()[name].as_array().expect("policy words").iter().filter_map(Value::as_str).collect() }

/// 🏷️ The declared id of the area.
pub fn area() -> &'static str { word("area") }

/// 📍️ The unit store of a checkout whose lanes and build directories the area collects.
pub fn store(root: &Path) -> PathBuf { root.join(word("store")) }

/// 🚏️ The host free bytes below which admission starts reclaiming stale unit hashes before the gate could refuse.
pub fn approach_bytes() -> u64 { number("approachHostFreeBytes") }

/// 🖼️ The free bytes of the image itself below which the image counts as short whatever its host volume has: the image is a fixed file, so a full image fails builds while the host still has room. Below every host gate, so a short image always trips them.
pub fn image_gate_bytes() -> u64 { number("approachImageFreeBytes") }

/// 🗣️ One schema message in `en`, `de` or both (`English / Deutsch`), placeholders filled.
pub fn say(name: &str, language: &str, values: &[(&str, String)]) -> String {
    let one = |code: &str| values.iter().fold(SCHEMA["definitions"]["Messages"]["const"][name][code].as_str().unwrap_or(name).to_owned(), |text, (key, value)| text.replace(&format!("{{{key}}}"), value));
    if language == "both" { format!("{} / {}", one("en"), one("de")) } else { one(language) }
}

/// 🪜️ The name of a reclaim stage in `en`, `de` or both.
pub fn stage_name(stage: &str, language: &str) -> String {
    let one = |code: &str| SCHEMA["definitions"]["Messages"]["const"]["stages"][code][stage].as_str().unwrap_or(stage).to_owned();
    if language == "both" { format!("{} / {}", one("en"), one("de")) } else { one(language) }
}

/// 📏️ Bytes as MiB or GiB for a message.
pub fn size(bytes: u64) -> String {
    if bytes >= 1 << 30 { format!("{:.1} GiB", bytes as f64 / (1u64 << 30) as f64) } else { format!("{:.1} MiB", bytes as f64 / (1u64 << 20) as f64) }
}
