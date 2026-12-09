//! 🗣️ The policy and the EN+DE texts of the closed schema, and the number formats the report shows.
//!
//! @see ../🧬️schema/🔣️.json `Policy` and `Messages`, embedded as the compact subset ../🧬️schema/🗜️runtime/🔣️.json

use semio_framework_io_ordered_json::Json;
use serde_json::Value;
use std::sync::LazyLock;

static RUNTIME: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🗜️runtime/🔣️.json")).expect("fleet status runtime subset"));
pub static SCHEMA: LazyLock<Value> = LazyLock::new(|| RUNTIME["schema"].clone());
pub static STANDING: LazyLock<Value> = LazyLock::new(|| RUNTIME["standing"].clone());
pub static METRICS: LazyLock<Value> = LazyLock::new(|| RUNTIME["metrics"].clone());
pub static CAS: LazyLock<Value> = LazyLock::new(|| RUNTIME["cas"].clone());

/// 📐️ The declared policy.
pub fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }

/// 📐️ A policy number.
pub fn limit(path: &[&str]) -> f64 {
    let mut at = policy();
    for step in path { at = &at[*step]; }
    at.as_f64().unwrap_or(0.0)
}

/// 🔤️ What a placeholder shows: strings as they are, numbers the way `String(number)` writes them.
pub trait Text { fn word(&self) -> String; }
impl Text for &str { fn word(&self) -> String { (*self).to_owned() } }
impl Text for String { fn word(&self) -> String { self.clone() } }
impl Text for &String { fn word(&self) -> String { (*self).clone() } }
impl Text for i64 { fn word(&self) -> String { self.to_string() } }
impl Text for u64 { fn word(&self) -> String { self.to_string() } }
impl Text for i32 { fn word(&self) -> String { self.to_string() } }
impl Text for u32 { fn word(&self) -> String { self.to_string() } }
impl Text for usize { fn word(&self) -> String { self.to_string() } }
impl Text for bool { fn word(&self) -> String { self.to_string() } }
impl Text for f64 { fn word(&self) -> String { Json::Float(*self).display().unwrap_or_default() } }
impl Text for &Json { fn word(&self) -> String { self.display().unwrap_or_default() } }
impl Text for Json { fn word(&self) -> String { self.display().unwrap_or_default() } }

/// 🗣️ One text of the schema in the chosen language with its placeholders filled; an unknown placeholder stays as written.
pub fn fill(language: &str, key: &str, values: &[(&str, String)]) -> String {
    let template = SCHEMA["definitions"]["Messages"]["const"][key][language].as_str().unwrap_or(key);
    template_fill(template, values)
}

/// 🗣️ Fills `{name}` placeholders (letters only, as the TypeScript twin does).
pub fn template_fill(template: &str, values: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let tail = &rest[start + 1..];
        match tail.find('}') {
            Some(end) if end > 0 && tail[..end].bytes().all(|byte| byte.is_ascii_alphabetic()) => {
                match values.iter().find(|(name, _)| *name == &tail[..end]) {
                    Some((_, value)) => out.push_str(value),
                    None => { out.push('{'); out.push_str(&tail[..end]); out.push('}'); }
                }
                rest = &tail[end + 1..];
            }
            _ => { out.push('{'); rest = tail; }
        }
    }
    out.push_str(rest);
    out
}

/// 🗣️ The text of a key filled from the scalar entries of an object.
pub fn fill_object(language: &str, key: &str, values: &Json) -> String {
    let rows: Vec<(&str, String)> = values.entries().iter().filter_map(|(name, value)| value.display().map(|text| (name.as_str(), text))).collect();
    fill(language, key, &rows)
}

/// 🗣️ `say!(language, "key", name = value, …)`.
#[macro_export]
macro_rules! say {
    ($language:expr, $key:expr $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::text::fill($language, $key, &[$((stringify!($name), $crate::text::Text::word(&$value))),*])
    };
}

/// ⏱️ A duration in the units of the schema: seconds below two minutes, minutes below two hours, hours with one decimal.
pub fn duration(language: &str, seconds: f64) -> String {
    if seconds < 120.0 { return crate::say!(language, "unit.s", n = seconds); }
    if seconds < 7200.0 { return crate::say!(language, "unit.min", n = (seconds / 60.0 + 0.5).floor()); }
    let tenths = (seconds / 360.0 + 0.5).floor() as i64;
    crate::say!(language, "unit.h", n = format!("{}.{}", tenths / 10, tenths % 10))
}

/// 💾️ Gibibytes with one decimal.
pub fn gib(bytes: f64) -> String {
    let tenths = ((bytes * 10.0 + 2f64.powi(29)) / 2f64.powi(30)).floor() as i64;
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// 💾️ `formatDiskBytesV1`.
pub fn disk_bytes(bytes: f64) -> String {
    let (mut value, mut unit) = (bytes.max(0.0), 0);
    while value >= 1024.0 && unit < 4 { value /= 1024.0; unit += 1; }
    let shown = if unit == 0 { (value + 0.5).floor() } else { ((value * 100.0 + 0.5).floor()) / 100.0 };
    format!("{} {}", Json::Float(shown).display().unwrap_or_default(), ["B", "KiB", "MiB", "GiB", "TiB"][unit])
}

/// 💽️ How a worker disk reading is judged.
pub fn disk_level(disk: &Json) -> &'static str {
    use crate::access::Q;
    if disk.is_null() { return "unknown"; }
    if disk.at("ageSeconds").num() > limit(&["findings", "workerDiskStaleSeconds"]) { return "stale"; }
    let free = disk.at("freeBytes").num();
    if free < limit(&["findings", "workerDiskCriticalBytes"]) { "critical" } else if free < limit(&["findings", "workerDiskLowBytes"]) { "low" } else { "ok" }
}

/// 📈️ The label of a metric.
pub fn metric_label(id: &str, language: &str) -> String {
    METRICS["metrics"].as_array().and_then(|rows| rows.iter().find(|row| row["id"] == id)).and_then(|row| row["label"][language].as_str()).unwrap_or(id).to_owned()
}
