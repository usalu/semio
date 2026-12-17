//! 🧭️ Chooses one declared native storage backend: an explicit id first, otherwise the candidate that meets every required capability and the most preferred ones, ties by declaration order. Pure and platform-independent; the host platform is just `selection.platform`. The backends, capabilities and refusals are the schema `🔌️backends/🧬️schema/🔣️.json`.
//! @see ../🧬️schema/🔣️.json
//! @see ../🧪️tests/🧭️selection/🧫️fixtures/🔣️.json

use serde_json::Value;
use std::ffi::OsString;
use std::sync::LazyLock;

/// 🗂️ The storage declaration a physical caller checks against its checkout.
pub const SCHEMA_SOURCE: &str = include_str!("../🧬️schema/🔣️.json");
static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA_SOURCE).expect("backend schema"));

/// 🧩️ One schema-declared storage backend: pure data, no behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backend { pub id: String, pub platforms: Vec<String>, pub capabilities: Vec<String>, pub backing_filename: String }

/// 🎚️ Facts and policy that choose a backend; every field is optional.
#[derive(Debug, Clone, Default)]
pub struct Selection { pub platform: Option<String>, pub backend: Option<String>, pub require: Vec<String>, pub prefer: Option<Vec<String>> }

/// 🚫️ A refusal: the schema key and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal { pub key: &'static str, pub message: String }

fn protocol() -> &'static Value { &SCHEMA["definitions"]["Protocol"]["const"] }

fn words(value: &Value) -> Vec<String> { value.as_array().map_or_else(Vec::new, |rows| rows.iter().filter_map(|word| word.as_str().map(str::to_owned)).collect()) }

static BACKENDS: LazyLock<Vec<Backend>> = LazyLock::new(|| {
    protocol()["backends"].as_array().map_or_else(Vec::new, |rows| rows.iter().map(|row| Backend { id: row["id"].as_str().unwrap_or_default().to_owned(), platforms: words(&row["platforms"]), capabilities: words(&row["capabilities"]), backing_filename: row["backingFilename"].as_str().unwrap_or_default().to_owned() }).collect())
});

/// 📜️ The closed list of declared backends in preference order.
pub fn backends() -> Vec<Backend> { BACKENDS.clone() }

fn environment_names() -> [&'static str; 3] {
    ["backend", "require", "prefer"].map(|name| protocol()["environment"][name].as_str().expect("authored selection environment"))
}

/// 🔣️ The environment variable names that carry a selection: backend, require, prefer.
pub fn environment() -> [String; 3] { environment_names().map(str::to_owned) }

/// 🖥️ Maps a Rust target OS name to the authored storage platform.
pub fn platform_for_target(os: &str) -> Option<&'static str> {
    match os { "macos" => Some("darwin"), "linux" => Some("linux"), "windows" => Some("win32"), _ => None }
}

/// 🌐️ Selects the declared native backend from the host platform and original environment.
pub fn select_environment(platform: &str, environment: &dyn Fn(&str) -> Option<OsString>) -> Option<Backend> {
    let [backend, require, prefer] = environment_names();
    let setting = |name| Some(environment(name).map(OsString::into_string).transpose().ok()?.filter(|text| !text.is_empty()));
    let list = |value: String| value.split(',').map(str::trim).filter(|word| !word.is_empty()).map(str::to_owned).collect();
    select(&Selection {
        platform: Some(platform.to_owned()),
        backend: setting(backend)?,
        require: setting(require)?.map(list).unwrap_or_default(),
        prefer: setting(prefer)?.map(list),
    }, &BACKENDS).ok()
}

fn refuse(key: &'static str, detail: Option<&str>) -> Refusal {
    let text = if key == "capability" { SCHEMA["definitions"]["Capability"]["description"].as_str().unwrap_or("Declared native storage capability required") } else { protocol()["refusals"][key].as_str().unwrap_or(key) };
    Refusal { key, message: detail.map_or_else(|| text.to_owned(), |detail| format!("{text}: {detail}")) }
}

fn declared(values: &[String]) -> Result<(), Refusal> {
    let known = words(&SCHEMA["definitions"]["Capability"]["enum"]);
    match values.iter().find(|value| !known.contains(value)) { Some(value) => Err(refuse("capability", Some(value))), None => Ok(()) }
}

/// 🧭️ Chooses one declared backend of `candidates` (the declared list by default).
pub fn select(selection: &Selection, candidates: &[Backend]) -> Result<Backend, Refusal> {
    let platform = selection.platform.as_deref().filter(|platform| words(&SCHEMA["definitions"]["Platform"]["enum"]).iter().any(|known| known == platform)).ok_or_else(|| refuse("platform", None))?;
    let prefer = selection.prefer.clone().unwrap_or_else(|| words(&protocol()["preferred"]));
    declared(&selection.require)?;
    declared(&prefer)?;
    let hosted: Vec<&Backend> = candidates.iter().filter(|row| row.platforms.iter().any(|name| name == platform)).collect();
    let meets = |row: &Backend| selection.require.iter().all(|name| row.capabilities.contains(name));
    if let Some(id) = &selection.backend {
        let row = candidates.iter().find(|row| &row.id == id).filter(|row| hosted.iter().any(|hosted| hosted.id == row.id)).ok_or_else(|| refuse("unavailable", Some(id)))?;
        return if meets(row) { Ok(row.clone()) } else { Err(refuse("unsatisfied", Some(id))) };
    }
    let pool: Vec<&Backend> = hosted.into_iter().filter(|row| meets(row)).collect();
    let score = |row: &Backend| prefer.iter().filter(|name| row.capabilities.contains(name)).count();
    pool.iter().fold(None::<&&Backend>, |best, row| match best { Some(best) if score(row) <= score(best) => Some(best), _ => Some(row) }).map(|row| (*row).clone()).ok_or_else(|| refuse("unsatisfied", None))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
