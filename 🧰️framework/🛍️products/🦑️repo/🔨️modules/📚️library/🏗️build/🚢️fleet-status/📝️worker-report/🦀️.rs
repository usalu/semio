//! 📝️ Native aggregation and rendering for authenticated fleet worker observations.

use semio_framework_pack_json::{to_string, to_string_pretty, Object, Value};
use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds, OwnedJsonSchemaValidator};
use std::io::{self, Read, Write};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

#[path = "🖨️text/🦀️.rs"]
mod text;

#[path = "🔑️keys/🦀️.rs"]
mod keys;
pub use keys::run as run_key_samples;

static CONTRACT: LazyLock<Value> = LazyLock::new(|| {
    let bounds = JsonBufferBounds { maximum_bytes: 262_144, maximum_depth: 32, maximum_entries: 1024 };
    parse_bounded_buffer(include_str!(concat!(env!("OUT_DIR"),"/worker-report.json")),bounds,&|| false).expect("fleet report schema")
});
static REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    OwnedJsonSchemaValidator::compile_value(&CONTRACT["request"]).expect("fleet worker report request schema")
});

fn object<const N: usize>(members: [(&str, Value); N]) -> Value {
    Value::Object(members.into_iter().map(|(key,value)| (key.to_owned(),value)).collect())
}

fn row_text<'a>(row: &'a Value, key: &str) -> &'a str {row[key].as_str().unwrap_or_default()}
fn number(row: &Value, key: &str) -> u64 {row[key].as_u64().unwrap_or_default()}
fn bounds(key: &str) -> u64 { number(&CONTRACT["limits"],key) }

fn section(mut workers: Value, memory: &Value, origin: Option<&str>, cancelled: &dyn Fn()->bool) -> Option<Value> {
    let offline_seconds = workers["offlineSeconds"].clone();
    let mut facts = workers.as_object_mut()?.remove("rows")?;
    let rows = facts.as_array_mut()?;
    if rows.len() as u64 > bounds("maximumRows") { return None; }
    rows.sort_by(|left,right|row_text(left,"origin").cmp(row_text(right,"origin")));
    let mut counters = Object::new();
    for state in ["ready","working","idle","silent","offline","absent"] { counters.insert(state,0u64.into()); }
    let mut displayed = Vec::new();
    for mut row in std::mem::take(rows) {
        if cancelled() { return None; }
        let name = row_text(&row,"origin");
        let state = row_text(&row,"liveness");
        let current = counters.get_mut(state)?;
        *current = (current.as_u64()?+1).into();
        if origin.is_some_and(|origin| origin!=name) { continue; }
        let details = memory.get(name).unwrap_or(&Value::Null);
        if !details.is_null() && details["origin"] != name { return None; }
        row.as_object_mut()?.insert("memory",details.clone());
        displayed.push(row);
    }
    Some(object([("offlineSeconds",offline_seconds),("counts",Value::Object(counters)),("rows",Value::Array(displayed))]))
}

fn project(input: &str, workspace: &str, now: u64, cancelled: &dyn Fn()->bool) -> Option<String> {
    let (mut value, _) = REQUEST.validate_document_observing(input,&Default::default(),cancelled).ok()?;
    let workers = value.as_object_mut()?.remove("workers")?;
    let origin = value["origin"].as_str();
    let report = if workers.is_null() { None } else { Some(section(workers,&value["memory"],origin,cancelled)?) };
    if cancelled() { return None; }
    let output = if value["format"]=="json" {
        let sections = report.map_or_else(||Value::Object(Object::new()),|report|object([("workers",report)]));
        let mut selection = object([("version",1u64.into()),("view","detail".into()),("atMs",now.into()),("workspace",workspace.into())]);
        let members = selection.as_object_mut()?;
        if let Some(origin) = origin { members.insert("origin",origin.into()); }
        members.insert("sections", sections);
        to_string_pretty(&selection)
    } else {
        report.map_or_else(String::new,|report|text::render(row_text(&value,"language"),&report))
    };
    (output.len() as u64 <= bounds("maximumOutputBytes") && !cancelled()).then_some(output)
}

fn watchdog() -> Instant {
    let timeout = Duration::from_millis(number(&CONTRACT,"readTimeoutMilliseconds"));
    let deadline = Instant::now()+timeout;
    std::thread::spawn(move || {
        std::thread::sleep(timeout);
        std::process::exit(124);
    });
    deadline
}

/// 📤️ Reads one bounded private request and publishes only fully rendered output.
pub fn run(workspace: &str, now: u64) -> i32 {
    let deadline = watchdog();
    let maximum = bounds("maximumInputBytes");
    let mut input = String::new();
    if io::stdin().lock().take(maximum+1).read_to_string(&mut input).is_err() || input.len() as u64 > maximum {return 2;}
    let Some(output) = project(&input,workspace,now,&|| Instant::now()>=deadline) else {return 2;};
    let mut stdout = io::stdout().lock();
    for line in output.split_terminator('\n') {
        let frame = object([("type","line".into()),("line",line.into())]);
        if writeln!(stdout,"{}",to_string(&frame)).is_err() {return 1;}
    }
    if writeln!(stdout,r#"{{"type":"complete","complete":true}}"#).and_then(|_| stdout.flush()).is_err() {return 1;}
    0
}
