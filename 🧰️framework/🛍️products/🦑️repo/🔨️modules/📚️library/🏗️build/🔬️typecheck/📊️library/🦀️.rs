//! 📊️ The whole-library type check: the library project checked once with its own configuration, every error counted per area and stored as the machine report that `repo doctor` reads.
//! @see ../🟦️.ts `runTypecheckLibraryV1`, `summarizeTypecheckLibraryV1`, `typecheckAreaOfV1`

use super::{compiler, configuration as layout, local, planner::{self, Refusal}, policy, text};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::{collections::{BTreeMap, HashSet}, fs, io::Write, path::{Path, PathBuf}, sync::LazyLock, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

static REPORT_VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("typecheck schema");
    OwnedJsonSchemaValidator::compile(&json!({"$ref":"#/definitions/LibraryReport","definitions":schema["definitions"]}).to_string()).expect("library report schema")
});

fn round2(value: f64) -> Value {
    let value = (value * 100.0).round() / 100.0;
    if value.fract() == 0.0 { json!(value as u64) } else { json!(value) }
}

/// 🗂️ The machine cache directory of one checkout: the variable of the policy, else the user cache of the platform, one folder per checkout.
pub fn cache_directory(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> { planner::cache(root, root, policy(), env) }

/// 🧭️ The area an error belongs to: the label of the longest declared root that holds the file and the first folder below it.
pub fn area_of(file: &str) -> String {
    let mut roots: Vec<&Value> = policy()["report"]["areaRoots"].as_array().into_iter().flatten().collect();
    roots.sort_by_key(|row| std::cmp::Reverse(row["prefix"].as_str().unwrap_or("").encode_utf16().count()));
    let Some(root) = roots.into_iter().find(|row| file.strip_prefix(row["prefix"].as_str().unwrap_or("")).is_some_and(|tail| tail.starts_with('/'))) else { return "other".to_owned() };
    let (prefix, label) = (root["prefix"].as_str().unwrap_or(""), root["label"].as_str().unwrap_or(""));
    let first = file[prefix.len() + 1..].split('/').next().unwrap_or("");
    if first.contains('.') { label.to_owned() } else { format!("{label}/{first}") }
}

/// 🧮️ Counts diagnostics per area; the areas with most errors come first, the list is cut at the declared maximum.
pub fn summarize(diagnostics: &[Value], at_ms: u64, seconds: f64) -> Value {
    let rules = &policy()["report"];
    let segments: Vec<&str> = rules["testSegments"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let (mut areas, mut product): (BTreeMap<String, (u64, u64)>, u64) = (BTreeMap::new(), 0);
    for row in diagnostics {
        let file = row["file"].as_str().unwrap_or("");
        let test = segments.iter().any(|segment| format!("/{file}").contains(segment));
        let entry = areas.entry(area_of(file)).or_default();
        entry.0 += 1;
        if !test { entry.1 += 1; product += 1; }
    }
    let mut rows: Vec<(String, u64, u64)> = areas.into_iter().map(|(area, (errors, product))| (area, errors, product)).collect();
    rows.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.encode_utf16().cmp(right.0.encode_utf16())));
    rows.truncate(rules["maximumAreas"].as_u64().unwrap_or(0) as usize);
    json!({"version":1,"atMs":at_ms,"seconds":round2(seconds),"project":rules["project"],"errors":diagnostics.len(),"product":product,"tests":diagnostics.len() as u64 - product,
        "areas":rows.into_iter().map(|(area, errors, product)| json!({"area":area,"errors":errors,"product":product})).collect::<Vec<_>>()})
}

/// 📖️ Reads the stored whole-library report of a cache directory; a missing or malformed report reads as `None`.
pub fn read_report(cache: &Path) -> Option<Value> {
    let bytes = fs::read(cache.join(policy()["report"]["file"].as_str()?)).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    REPORT_VALIDATOR.validate_json(&text).ok()?;
    serde_json::from_str(&text).ok()
}

fn publish(path: &Path, body: &[u8]) -> std::io::Result<()> {
    let suffix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let temporary = path.with_extension(format!("{}.{suffix}.tmp", std::process::id()));
    fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
    let result = fs::File::create(&temporary).and_then(|mut file| file.write_all(body)).and_then(|_| fs::rename(&temporary, path));
    if result.is_err() { let _ = fs::remove_file(&temporary); }
    result
}

fn failure(key: &'static str, error: impl std::fmt::Display) -> Refusal {
    let text: String = error.to_string().chars().take(policy()["limits"]["errorCharacters"].as_u64().unwrap_or(400) as usize).collect();
    Refusal::new(key, json!({"reason":text}))
}

fn measure(root: &Path, timeout: Duration, cancelled: &(dyn Fn() -> bool + Sync), notice: &dyn Fn(&str)) -> Result<Value, Refusal> {
    let rules = policy();
    let begin = Instant::now();
    let project = rules["projects"].as_array().into_iter().flatten().find(|row| row["id"] == rules["report"]["project"]);
    let script = rules["compiler"]["script"].as_str().unwrap_or("");
    let missing = || Refusal::new("compiler.missing", json!({"script":script}));
    let project = project.ok_or_else(missing)?;
    if !root.join(script).is_file() { return Err(missing()); }
    if cancelled() { return Err(Refusal::new("cancelled", Value::Null)); }
    let id = project["id"].as_str().unwrap_or("");
    notice(&both("progress.library", &json!({"project":id})));
    let env = |name: &str| std::env::var(name).ok();
    let cache = cache_directory(root, &env).ok_or_else(|| failure("compiler.failed", "no typecheck cache"))?;
    let type_roots = rules["compiler"]["typeRoots"].as_str().unwrap_or("");
    let selection = layout::variant(project, &[], type_roots, &Value::Null);
    let (configuration, incremental) = (layout::config(&cache, id, &selection), layout::incremental(&cache, id, &selection));
    let document = json!({"extends":root.join(project["tsconfig"].as_str().unwrap_or("")),"compilerOptions":{"noEmit":true,"incremental":true,"tsBuildInfoFile":incremental,"typeRoots":[root.join(type_roots)],"pretty":false}});
    publish(&configuration, &serde_json::to_vec_pretty(&document).unwrap_or_default()).map_err(|error| failure("compiler.failed", error))?;
    let heap = compiler::heap_megabytes();
    let outcome = compiler::library(root, &configuration, timeout, heap, cancelled).map_err(|error| failure("compiler.failed", error))?;
    if outcome.timed_out { return Err(Refusal::new("compiler.timeout", json!({"seconds":timeout.as_secs()}))); }
    if cancelled() && outcome.exit.is_none() { return Err(Refusal::new("cancelled", Value::Null)); }
    let output = String::from_utf8_lossy(&outcome.output).into_owned();
    let rows = local::diagnostics(&output, root, &HashSet::new(), rules["limits"]["errorCharacters"].as_u64().unwrap_or(400) as usize);
    if outcome.exit != Some(0) && rows.is_empty() {
        let reason = output.trim();
        return Err(failure("compiler.failed", if reason.is_empty() { format!("exit {}", outcome.exit.map_or_else(|| "signal".to_owned(), |code| code.to_string())) } else { reason.to_owned() }));
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |span| span.as_millis() as u64);
    let report = summarize(&rows, now, begin.elapsed().as_secs_f64());
    publish(&cache.join(rules["report"]["file"].as_str().unwrap_or("")), report.to_string().as_bytes()).map_err(|error| failure("compiler.failed", error))?;
    Ok(report)
}

fn both(key: &str, fields: &Value) -> String { format!("{} / {}", text("en", key, fields), text("de", key, fields)) }

/// 🏛️ Checks the whole library project once (incremental in the machine cache), stores the report and answers it; type errors are counted, never raised. A refusal is answered in English and German.
pub fn run(root: &Path, timeout: Duration, cancelled: &(dyn Fn() -> bool + Sync), notice: &dyn Fn(&str)) -> Result<Value, String> {
    measure(root, timeout, cancelled, notice).map_err(|error| both(error.key, &error.fields))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
