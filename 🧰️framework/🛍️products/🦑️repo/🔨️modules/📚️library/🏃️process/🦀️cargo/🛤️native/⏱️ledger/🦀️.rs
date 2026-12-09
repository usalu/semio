//! ⏱️ Records the phases of a Cargo launch in the shared timing ledger and keys its requests.
//! @see ../🧬️schema/🔣️.json
//! @see ../../⏱️timing/🟦️.ts

use serde::Serialize;
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

static TIMING: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../⏱️timing/🧬️schema/🔣️.json")).expect("timing schema"));
static IDENTITY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🪪️request/🧬️schema/🔣️.json")).expect("request identity schema"));

fn policy_number(name: &str) -> u64 {
    TIMING["definitions"]["Policy"]["const"][name].as_u64().expect("timing policy number")
}

fn names(definition: &str) -> Vec<&'static str> {
    IDENTITY["definitions"][definition]["enum"].as_array().expect("request identity set").iter().filter_map(Value::as_str).collect()
}

/// 📏️ Whether `phase` and `point` are members of the closed timing vocabulary.
pub fn admits(phase: &str, point: &str) -> bool {
    let contains = |definition: &str, word: &str| TIMING["definitions"][definition]["enum"].as_array().is_some_and(|list| list.iter().any(|item| item == word));
    contains("Phase", phase) && contains("Point", point)
}

/// 🔑️ The build and request keys of one Cargo launch: sha256 over canonical JSON of its selectors, sixteen hex digits each.
/// @see ../../🪪️request/🟦️.ts
pub fn request_identity(args: &[String]) -> (String, String) {
    let (valued, bare, build) = (names("Valued"), names("Bare"), names("Build"));
    let size = IDENTITY["definitions"]["Key"]["maxLength"].as_u64().expect("key length") as usize;
    let mut rows: Vec<(String, Option<String>)> = Vec::new();
    let mut index = 1;
    while index < args.len() && args[index] != "--" {
        let arg = &args[index];
        let flag = arg.split_once('=').filter(|(head, _)| !head.is_empty()).map_or(arg.as_str(), |(head, _)| head);
        if bare.contains(&arg.as_str()) {
            rows.push((arg.clone(), None));
        } else if valued.contains(&flag) {
            let value = match arg.split_once('=').filter(|(head, _)| !head.is_empty()) {
                Some((_, value)) => Some(value.to_owned()),
                None => { index += 1; args.get(index).cloned() }
            };
            if let Some(value) = value { rows.push((flag.to_owned(), Some(value))); }
        }
        index += 1;
    }
    let command = args.first().map_or("-", String::as_str);
    let key = |selected: Vec<&(String, Option<String>)>| {
        let pairs: Vec<Value> = selected.iter().map(|(flag, value)| json!([flag, value])).collect();
        let text = serde_json::to_string(&json!([command, pairs])).expect("canonical request");
        semio_framework_hash::sha256_hex(text.as_bytes())[..size].to_owned()
    };
    (key(rows.iter().filter(|(flag, _)| build.contains(&flag.as_str())).collect()), key(rows.iter().collect()))
}

#[derive(Serialize)]
struct Row<'a> {
    version: u8,
    #[serde(rename = "atMs")]
    at_ms: u64,
    pid: u32,
    command: &'a str,
    phase: &'a str,
    point: &'a str,
    #[serde(rename = "elapsedMs")]
    elapsed_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    build: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    request: Option<&'a str>,
}

/// 📒️ Formats one phase mark as a ledger line: a closed phase and point, a positive process id, the command cut to 64 characters.
pub fn ledger_row(pid: u32, command: &str, phase: &str, point: &str, at_ms: u64, elapsed_ms: u64, request: Option<(&str, &str)>) -> Result<String, &'static str> {
    if !admits(phase, point) { return Err("closed phase and point required"); }
    if pid == 0 { return Err("process id required"); }
    let command: String = command.chars().take(64).collect();
    let cut = |key: &str| key.chars().take(16).collect::<String>();
    let (build, request) = request.map_or((None, None), |(build, request)| (Some(cut(build)), Some(cut(request))));
    let row = Row { version: 1, at_ms, pid, command: &command, phase, point, elapsed_ms, build: build.as_deref(), request: request.as_deref() };
    Ok(serde_json::to_string(&row).map_err(|_| "row")? + "\n")
}

/// 📥️ Appends ledger lines; a ledger at or above `maximum_bytes` first moves to `<file>.1` (one generation), and a ledger that cannot be written costs nothing.
pub fn append(file: &Path, rows: &str, maximum_bytes: u64) {
    if rows.is_empty() { return; }
    let _ = (|| -> std::io::Result<()> {
        if let Some(parent) = file.parent() { std::fs::create_dir_all(parent)?; }
        if std::fs::metadata(file).is_ok_and(|meta| meta.len() >= maximum_bytes) {
            let mut previous = file.as_os_str().to_owned();
            previous.push(".1");
            let _ = std::fs::rename(file, previous);
        }
        std::fs::OpenOptions::new().create(true).append(true).open(file)?.write_all(rows.as_bytes())
    })();
}

/// 📏️ The size at which the ledger generation rolls over.
pub fn maximum_log_bytes() -> u64 { policy_number("maximumLogBytes") }

fn wall_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64)
}

/// 📒️ The phase ledger of one launch: marks made before the store is known wait in memory, then go to `<store>/timing/cargo-phases.jsonl`.
pub struct Ledger {
    command: String,
    identity: (String, String),
    began: Instant,
    pending: String,
    file: Option<PathBuf>,
}

impl Ledger {
    /// 🆕️ Starts a ledger for the Cargo launch `args` (its first word names the command).
    pub fn begin(args: &[String]) -> Self {
        Self { command: format!("cargo:{}", args.first().map_or("", String::as_str)), identity: request_identity(args), began: Instant::now(), pending: String::new(), file: None }
    }

    /// 🗂️ Names the compiler store whose ledger receives every mark, those held back included.
    pub fn open(&mut self, store: &Path) {
        let file = store.join("timing").join("cargo-phases.jsonl");
        append(&file, &std::mem::take(&mut self.pending), maximum_log_bytes());
        self.file = Some(file);
    }

    /// ✍️ Records one mark; an unknown phase or point is dropped like an unwritable ledger.
    pub fn mark(&mut self, phase: &str, point: &str) {
        let elapsed = self.began.elapsed().as_millis() as u64;
        let Ok(row) = ledger_row(std::process::id(), &self.command, phase, point, wall_ms(), elapsed, Some((&self.identity.0, &self.identity.1))) else { return };
        match &self.file {
            Some(file) => append(file, &row, maximum_log_bytes()),
            None => self.pending.push_str(&row),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
