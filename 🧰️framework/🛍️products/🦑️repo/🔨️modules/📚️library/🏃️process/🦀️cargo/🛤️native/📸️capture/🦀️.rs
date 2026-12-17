//! 📸 Captures one Cargo invocation as the shared JSON contract of `🧬️schema/capture.json`: the exit, the units and build scripts its JSON stream announced, its diagnostics and its compilation graph.
//! @see ../🧬️schema/capture.json
//! @see ../../🔬️attestation/🧾️observation/🟦️.ts

#[path = "🕸️graph/🦀️.rs"]
pub mod graph;
#[path = "🧠️memo/🦀️.rs"]
pub mod memo;

use semio_framework_io_ordered_json::Json;
use serde_json::{json, Value};
use std::sync::LazyLock;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/capture-policy.json")).expect("capture policy"));

pub(crate) fn definition(name: &str) -> &'static Value { &POLICY["definitions"][name] }

pub(crate) fn constant(name: &str) -> &'static Value { &definition(name)["const"] }

fn limit(name: &str) -> u64 { constant("ObservationLimits")[name].as_u64().expect("observation limit") }

/// 🗣️ A capture message in English and German joined as every repository diagnostic is: `English / Deutsch`.
pub fn message(name: &str, values: &[(&str, String)]) -> String {
    let say = |language: &str| values.iter().fold(constant("Messages")[language][name].as_str().unwrap_or(name).to_owned(), |text, (key, value)| text.replace(&format!("{{{key}}}"), value));
    format!("{} / {}", say("en"), say("de"))
}

/// 🧾 One compiler-artifact message with the discovery evidence the TypeScript observer attaches to it.
pub struct Unit { pub message: Json }

/// 🧾 The units and build scripts of one complete successful invocation.
pub struct Observed { pub units: Vec<Unit>, pub build_scripts: Vec<Json> }

/// 📣 One compiler diagnostic of the JSON stream.
#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic { pub level: String, pub code: Option<String>, pub message: String }

/// 🧾 Collects one Cargo invocation JSON stream without mixing diagnostics or attempts.
#[derive(Default)]
pub struct Observer { units: Vec<Unit>, scripts: Vec<Json>, bytes: u64, finished: u64, success: bool, invalid: bool, closed: bool, errors: u64, warnings: u64, rows: Vec<Diagnostic>, truncated: bool }

impl Observer {
    pub fn new() -> Self { Self::default() }

    /// 📥 Reads one output line; only stdout lines count, and the rendered text of a compiler message comes back for the terminal.
    pub fn line(&mut self, line: &str, stdout: bool) -> Option<String> {
        if self.closed || !stdout { return None; }
        let size = line.len() as u64;
        if size > limit("maximumLineBytes") { self.invalid = true; return None; }
        if !line.starts_with('{') { return None; }
        let Some(value) = Json::parse(line) else { self.invalid = true; return None; };
        let reason = value.get("reason").and_then(Json::as_str).map(str::to_owned)?;
        match reason.as_str() {
            "compiler-message" => return self.diagnose(&value),
            "compiler-artifact" | "build-script-executed" | "build-finished" => {}
            _ => return None,
        }
        self.bytes += size;
        if self.bytes > limit("maximumMessageBytes") || self.units.len() as u64 + self.scripts.len() as u64 + self.finished >= limit("maximumMessages") { self.invalid = true; return None; }
        if self.finished > 0 && reason != "build-finished" { self.invalid = true; }
        match reason.as_str() {
            "compiler-artifact" => self.units.push(Unit { message: value }),
            "build-script-executed" => self.scripts.push(value),
            _ => {
                self.finished += 1;
                let flag = value.get("success").and_then(Json::as_bool);
                if flag.is_none() { self.invalid = true; }
                self.success = flag == Some(true);
            }
        }
        None
    }

    fn diagnose(&mut self, value: &Json) -> Option<String> {
        let message = value.get("message")?;
        let level = message.get("level").and_then(Json::as_str).unwrap_or("").to_owned();
        match level.as_str() { "error" | "error: internal compiler error" => self.errors += 1, "warning" => self.warnings += 1, _ => {} }
        if self.rows.len() < 64 {
            let code = message.get("code").and_then(|code| code.get("code")).and_then(Json::as_str).map(str::to_owned);
            self.rows.push(Diagnostic { level: if level.is_empty() { "unknown".into() } else { level }, code, message: message.get("message").and_then(Json::as_str).unwrap_or("").to_owned() });
        } else { self.truncated = true; }
        message.get("rendered").and_then(Json::as_str).map(str::to_owned)
    }

    /// 🏁 Closes the observation: complete and successful, or refused.
    pub fn finish(&mut self, status: i32) -> Result<Observed, String> {
        if self.closed { return Err("Cargo invocation observation closed".into()); }
        self.closed = true;
        if self.invalid || status != 0 || self.units.is_empty() || self.finished != 1 || !self.success { return Err("Complete successful Cargo invocation observation required".into()); }
        Ok(Observed { units: std::mem::take(&mut self.units), build_scripts: std::mem::take(&mut self.scripts) })
    }

    /// 📣 The diagnostics seen so far, with the capacity refusals counted separately.
    pub fn diagnostics(&self, refused_units: u64) -> Value {
        let rows: Vec<Value> = self.rows.iter().map(|row| json!({"level":row.level,"code":row.code,"message":row.message})).collect();
        json!({"errors":self.errors,"warnings":self.warnings,"refusedUnits":refused_units,"rows":rows,"truncated":self.truncated})
    }
}

/// 🔬 Selects the command whose JSON compiler messages attest generated sources: they are appended once before any `--`, and a human-readable format is refused.
/// @see https://doc.rust-lang.org/cargo/reference/external-tools.html#json-messages
pub fn attesting_command(command: &[String], default_format: &str) -> Result<Vec<String>, String> {
    let end = command.iter().position(|word| word == "--").unwrap_or(command.len());
    let head = &command[..end];
    let formats: Vec<&str> = head.iter().enumerate().filter_map(|(index, word)| if word == "--message-format" { Some(head.get(index + 1).map_or("", String::as_str)) } else { word.strip_prefix("--message-format=") }).collect();
    if formats.is_empty() {
        let mut out = head.to_vec();
        out.push(format!("--message-format={default_format}"));
        out.extend_from_slice(&command[end..]);
        return Ok(out);
    }
    match formats.iter().find(|format| !format.split(',').any(|part| part == "json" || part == "json-render-diagnostics")) {
        Some(bad) => Err(message("needsJson", &[("format", (*bad).to_owned())])),
        None => Ok(command.to_vec()),
    }
}

/// 🔭 Counts what the output of one Cargo run says about its failures: units the compiler broker refused for lack of memory, units that failed to compile, and every other error line.
#[derive(Default)]
pub struct CapacityObserver { units: u64, failed: u64, others: u64 }

fn refusal_exit() -> i64 { constant("CapacityRefusal")["refusedExit"].as_i64().expect("refused exit") }

fn refused(text: &str) -> bool {
    let text = text.trim_end();
    let Some(rest) = text.trim_start().strip_prefix("process didn't exit successfully: ") else { return false };
    rest.ends_with(&format!("(exit status: {})", refusal_exit()))
}

fn compile_failure(text: &str) -> bool { text.starts_with("error: could not compile ") }

fn other_failure(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("error") else { return false };
    let rest = match rest.strip_prefix('[') {
        Some(code) => match code.split_once(']') { Some((name, tail)) if !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit()) => tail, _ => return false },
        None => rest,
    };
    rest.strip_prefix(": ").is_some_and(|tail| !tail.starts_with("could not compile "))
}

impl CapacityObserver {
    pub fn line(&mut self, text: &str) {
        if refused(text) { self.units += 1 } else if compile_failure(text) { self.failed += 1 } else if other_failure(text) { self.others += 1 }
    }

    pub fn refused(&self) -> u64 { self.units }

    pub fn only_capacity(&self) -> bool { self.units > 0 && self.failed <= self.units && self.others == 0 }

    /// 🚦 The exit status and the notice of a finished run: a run whose failures were all capacity refusals ends NOT RUN with a notice; every other run keeps its status.
    pub fn settle(&self, status: i32, command: &str) -> (i32, Option<String>) {
        if status == 0 || !self.only_capacity() { return (status, None); }
        let say = |language: &str| constant("Messages")[language]["notRun"].as_str().unwrap_or("").replace("{command}", command).replace("{units}", &self.units.to_string());
        (constant("CapacityRefusal")["notRunExit"].as_i64().expect("not-run exit") as i32, Some(format!("{} / {}", say("en"), say("de"))))
    }
}

/// 💾 Publishes bytes under a path by writing a sibling and renaming it, so readers never see a torn file.
pub fn publish(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) { std::fs::create_dir_all(parent).map_err(|error| error.to_string())?; }
    let mut name = path.file_name().ok_or("File name required")?.to_os_string();
    name.push(format!(".{}.tmp", std::process::id()));
    let temporary = path.with_file_name(name);
    std::fs::write(&temporary, bytes).map_err(|error| error.to_string())?;
    std::fs::rename(&temporary, path).map_err(|error| { let _ = std::fs::remove_file(&temporary); error.to_string() })
}

/// 💾 Writes the shared capture result as JSON.
pub fn write(path: &std::path::Path, value: &Value) -> Result<(), String> {
    let mut text = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    text.push('\n');
    publish(path, text.as_bytes())
}

/// 📦 The shared capture result of one invocation.
pub fn result(command: &[String], status: i32, signal: Option<i32>, capacity: &str, observation: Option<(usize, usize)>, graph: Option<Value>, diagnostics: Value, receipt: Option<(&str, &str)>, source_root: Option<&str>) -> Value {
    json!({
        "schema": "semio.cargo.capture/v1", "version": 1, "command": command, "sourceRoot": source_root,
        "exit": {"status": status, "signal": signal, "capacity": capacity},
        "observation": observation.map(|(units, scripts)| json!({"version":1,"units":units,"buildScripts":scripts})),
        "graph": graph, "diagnostics": diagnostics,
        "receipt": receipt.map(|(path, sha256)| json!({"path":path,"sha256":sha256})),
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
