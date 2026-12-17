//! 🔭️ Reads the fleet's held Rust changes through the shared store gate.

use semio_framework_agent_sessions as session_store;
use semio_framework_repo_cli_launcher_context::{self as version, store_gate};
use semio_framework_repo_run_record::Run;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::json;
use serde_json::Value;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🔣️.json")).expect("Rust change policy"));
static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("Rust change schema"));
static JOURNAL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../📜️change-journal/🔣️.json")).expect("change journal policy"));
static TEXT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../📖️texts/🔣️.json")).expect("Rust change texts"));

fn arguments(args: &[String]) -> Option<bool> {
    let mut args = args.iter().map(String::as_str);
    let mut position = 0;
    let mut json = false;
    while let Some(word) = args.next() {
        if word == "--language" { if !matches!(args.next(), Some("en" | "de")) { return None; } }
        else if matches!(word, "--language=en" | "--language=de") {}
        else if position == 3 && word == "--json" { json = true; }
        else if ["fleet", "broken", "held"].get(position) == Some(&word) { position += 1; }
        else { return None; }
    }
    (position == 3).then_some(json)
}

fn read_json(path: &Path) -> Option<Value> {
    const LIMIT: u64 = 1 << 20;
    if !path.metadata().is_ok_and(|facts| facts.is_file() && facts.len() <= LIMIT) { return None; }
    let mut bytes = Vec::new();
    File::open(path).ok()?.take(LIMIT + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > LIMIT { return None; }
    serde_json::from_slice(&bytes).ok()
}

fn machine(root: &Path, env: version::Environment<'_>) -> Option<PathBuf> {
    let protocol = &JOURNAL["store"];
    let row = read_json(&root.join(protocol["machineFile"].as_str()?))?;
    row["originId"].as_str().filter(|value| !value.is_empty())?;
    let store = env(protocol["environment"].as_str()?).or_else(|| row["storeRoot"].as_str().map(str::to_owned))?;
    (!store.is_empty()).then(|| PathBuf::from(store))
}

fn validator() -> OwnedJsonSchemaValidator {
    let mut schema = SCHEMA.clone();
    schema["$ref"] = json!("#/definitions/Held");
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("held board schema")
}

fn retained(mut value: Value, now: u64, validator: &OwnedJsonSchemaValidator) -> Option<Value> {
    if !validator.is_valid_json(&value.to_string()) { return None; }
    let period = POLICY["held"]["timeToLiveMinutes"].as_f64()? * 60_000.0;
    let rows = value["rows"].as_array_mut()?;
    rows.retain(|row| row["atMs"].as_f64().is_some_and(|at| now as f64 - at <= period));
    (!rows.is_empty()).then_some(value)
}

fn records(store: &Path, now: u64) -> Vec<Value> {
    let policy = &POLICY["held"];
    let (Some(parts), Some(name)) = (policy["directory"].as_array(), policy["file"].as_str()) else { return Vec::new(); };
    let relative: PathBuf = parts.iter().filter_map(Value::as_str).collect();
    let Ok(origins) = fs::read_dir(store.join(relative)) else { return Vec::new(); };
    let mut origins: Vec<_> = origins.filter_map(Result::ok).collect();
    origins.sort_by_cached_key(|row| row.file_name().to_string_lossy().encode_utf16().collect::<Vec<_>>());
    let validator = validator();
    origins.iter().filter_map(|origin| retained(read_json(&origin.path().join(name))?, now, &validator)).collect()
}

fn phrase(language: &str, key: &str, values: &[(&str, &str)]) -> String {
    let mut result = String::new();
    let Some(mut template) = TEXT["messages"][key][language].as_str() else {
        semio_framework_runtime_language::report("unknown-key", key);
        return semio_framework_runtime_language::fallback(key, values);
    };
    while let Some((before, after)) = template.split_once('{') {
        let Some((field, next)) = after.split_once('}') else { break; };
        result.push_str(before);
        result.push_str(values.iter().find(|(key, _)| *key == field).map_or("?", |(_, value)| *value));
        template = next;
    }
    result.push_str(template);
    result
}

fn first_error(row: &Value) -> String {
    let failures = session_store::rows(&row["failures"]);
    let Some(failure) = failures.iter().find(|item| item["preexisting"] != true).or_else(|| failures.first()) else { return "-".into(); };
    let error = &failure["error"];
    let message = session_store::text(&error["message"]).split('\n').next().unwrap_or_default();
    let message = String::from_utf16_lossy(&message.encode_utf16().take(200).collect::<Vec<_>>());
    let code = error["code"].as_str().map_or_else(String::new, |code| format!("{code} "));
    let place = error["file"].as_str().map_or_else(String::new, |file| match error["line"].as_u64() {
        Some(line) => format!(" ({file}:{line})"),
        None => format!(" ({file})"),
    });
    format!("{}: {code}{message}{place}", session_store::text(&failure["crate"]))
}

fn render(records: &[Value], now: u64, language: &str) -> Vec<String> {
    let mut rows: Vec<_> = records.iter().flat_map(|record| session_store::rows(&record["rows"])).collect();
    let at = |row: &Value| row["atMs"].as_f64().unwrap_or_default();
    rows.sort_by(|left, right| at(right).total_cmp(&at(left)));
    if rows.is_empty() { return vec![phrase(language, "held.none", &[])]; }
    let mut lines = vec![phrase(language, "held.head", &[("count", &rows.len().to_string())])];
    for row in rows.into_iter().take(20) {
        let seconds = ((now as f64 - at(row)) / 1000.0).round().max(0.0);
        let age = if seconds < 90.0 { format!("{seconds} s") }
            else if seconds < 5400.0 { format!("{} min", (seconds / 60.0).round()) }
            else { format!("{} h", (seconds / 3600.0).round()) };
        lines.push(phrase(language, "held.row", &[("kind", session_store::text(&row["kind"])), ("crate", session_store::text(&row["crate"])),
            ("author", session_store::text(&row["author"])), ("lane", session_store::text(&row["lane"])), ("age", &age), ("first", &first_error(row))]));
    }
    lines
}

/// 📋️ Answers the read-only held board after the canonical fleet store is admitted.
pub fn try_run(args: &[String]) -> Option<i32> {
    let json = arguments(args)?;
    let env = |name: &str| std::env::var(name).ok();
    if env("SEMIO_REPO_SEAL").is_some_and(|value| !value.is_empty() && !value.eq_ignore_ascii_case("live")) { return None; }
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    let registry = version::registry(root).ok()?;
    let protocol = version::language_protocol(root, &registry).ok()?;
    let language = version::language(&protocol, registry["languages"].as_array()?, args, &env, version::system_languages).ok()?;
    let mut record = Run::start(root, args, &env);
    let store = machine(root, &env);
    let mut access = store.as_deref().map(store_gate::probe);
    let mut lines = Vec::new();
    let mut code = 1;
    if let Some(store) = store.filter(|_| access == Some("ok")) {
        let now = session_store::now();
        if let Some(records) = store_gate::read_bounded(move || records(&store, now)) {
            lines = if json { vec![serde_json::to_string(&records).expect("held records serialize")] } else { render(&records, now, language) };
            code = 0;
        } else {
            access = Some("stalled");
        }
    }
    if code == 1 {
        if let Some(access) = access {
            lines.push(session_store::text(&store_gate::skip(access)[language]).to_owned());
        }
        lines.push(phrase(language, "held.none", &[]));
    }
    let mut stdout = io::stdout().lock();
    for line in lines {
        let line = format!("{line}\n");
        if let Some(record) = &mut record { record.copy(line.as_bytes()); }
        if stdout.write_all(line.as_bytes()).is_err() { code = 1; break; }
    }
    if let Some(record) = record { record.finish(code); }
    Some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_board_matches_neutral_retention_and_diagnostic_order() {
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🔭️held-native/🔣️.json")).unwrap();
        let now = fixture["now"].as_u64().unwrap();
        let validator = validator();
        let records: Vec<_> = session_store::rows(&fixture["records"]).iter().cloned().filter_map(|row| retained(row, now, &validator)).collect();
        assert_eq!(records.len(), 1);
        let rows = session_store::rows(&records[0]["rows"]);
        let ids: Vec<_> = rows.iter().map(|row| row["id"].clone()).collect();
        assert_eq!(Value::Array(ids), fixture["expected"]["kept"]);
        assert_eq!(first_error(&rows[1]), fixture["expected"]["firstError"]);
        for language in ["en", "de"] {
            assert!(render(&records, now, language)[1].contains(fixture["expected"]["latest"].as_str().unwrap()));
        }
    }
}
