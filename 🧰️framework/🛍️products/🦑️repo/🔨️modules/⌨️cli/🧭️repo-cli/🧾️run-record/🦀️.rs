//! 🧾️ `run-record show`: reads one local run receipt by its exact id.
//!
//! @see 🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🦀️.rs

use crate::repo_cli::{run_record, version};
use serde_json::{json, Map, Value};
use std::io::Write;

struct Request<'a> { id: &'a str, json: bool }

fn request(args: &[String]) -> Option<Result<Request<'_>, ()>> {
    let mut words = version::command_words(args).iter().map(String::as_str);
    if words.next() != Some("run-record") { return None; }
    let (mut operands, mut json) = (Vec::new(), false);
    while let Some(word) = words.next() {
        match word {
            "--json" => json = true,
            "--language" => { words.next(); }
            word if word.starts_with("--language=") => {}
            word => operands.push(word),
        }
    }
    Some(match operands[..] { ["show", id] if !id.starts_with('-') => Ok(Request { id, json }), _ => Err(()) })
}

fn receipt(record: &Value, verdict: &str) -> Value {
    let mut receipt: Map<String, Value> = ["id", "command", "state", "exitCode", "durationMs", "attemptOf", "firstFailure"].into_iter()
        .filter_map(|key| record.get(key).map(|value| (key.to_owned(), value.clone()))).collect();
    receipt.insert("verdict".into(), json!(verdict));
    Value::Object(receipt)
}

fn line(key: &str, language: &str, fields: &[(&str, &Value)]) -> String {
    fields.iter().fold(run_record::message(key, language).to_owned(), |text, (name, value)|
        text.replace(&format!("{{{name}}}"), &value.as_str().map_or_else(|| value.to_string(), str::to_owned)))
}

fn lines(receipt: &Value, language: &str) -> Vec<String> {
    let mut lines = vec![line("run.show", language, &[("id", &receipt["id"]), ("state", &receipt["state"]), ("verdict", &receipt["verdict"]), ("command", &receipt["command"])])];
    if receipt.get("exitCode").is_some() { lines.push(line("run.show.exit", language, &[("code", &receipt["exitCode"]), ("milliseconds", &receipt["durationMs"])])); }
    if let Some(attempt) = receipt.get("attemptOf") { lines.push(line("run.show.attempt", language, &[("ordinal", &attempt["ordinal"]), ("runId", &attempt["runId"])])); }
    if let Some(failure) = receipt.get("firstFailure") { lines.push(line("run.show.failure", language, &[("kind", &failure["kind"]), ("line", &failure["line"])])); }
    lines
}

fn language(args: &[String], env: version::Environment<'_>) -> Option<(std::path::PathBuf, &'static str)> {
    let root = version::paired_root(&version::start_directory(&env).ok()?).ok()??.to_path_buf();
    let registry = version::registry(&root).ok()?;
    let protocol = version::language_protocol(&root, &registry).ok()?;
    let chosen = version::language(&protocol, registry["languages"].as_array()?, args, env, version::system_languages).ok()?;
    Some((root, if chosen == "de" { "de" } else { "en" }))
}

/// 🚪️ Serves `run-record show`: exit 0 with the receipt, 1 without one, 2 for another command line.
pub fn try_run(args: &[String]) -> Option<i32> {
    let parsed = request(args)?;
    let env = |name: &str| std::env::var(name).ok();
    let (root, language) = language(args, &env)?;
    let say = |text: String, code: i32| { let _ = writeln!(std::io::stderr(), "{text}"); Some(code) };
    let Ok(request) = parsed else { return say(line("run.show.usage", language, &[]), 2); };
    let Some(record) = run_record::read(&root, request.id, &env) else { return say(line("run.show.missing", language, &[("id", &json!(request.id))]), 1); };
    let receipt = receipt(&record, run_record::outcome(&record, &run_record::seen, run_record::boot_at_ms()));
    let text = if request.json { receipt.to_string() } else { lines(&receipt, language).join("\n") };
    Some(writeln!(std::io::stdout(), "{text}").map_or(1, |()| 0))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
