//! 🏥️ Compile health board for the native fleet status command.

use super::{readiness::limit, store::{format_template, origin_names, read_parallel, read_record}};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{mpsc, LazyLock};
use std::time::{Duration, Instant};

static RULES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🔣️.json")).unwrap());
static MESSAGES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../📖️texts/🔣️.json")).unwrap());
static RECORD: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let mut schema: Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).unwrap();
    schema["$ref"] = json!("#/definitions/Record");
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("compile health record schema")
});

fn rows(value: &Value) -> &[Value] { value.as_array().map(Vec::as_slice).unwrap_or_default() }
fn string<'a>(value: &'a Value, key: &str) -> &'a str { value[key].as_str().unwrap_or_default() }
fn number(value: &Value, key: &str) -> u64 { value[key].as_u64().unwrap_or_else(|| value[key].as_f64().unwrap_or_default() as u64) }
fn seconds(now: u64, past: u64) -> u64 { now.saturating_sub(past).saturating_add(500) / 1000 }

fn section(mut records: Vec<(usize, Value)>, now: u64) -> Option<Value> {
    records.sort_by_key(|(index, _)| *index);
    let revision = records.iter().max_by(|(left, a), (right, b)| {
        number(&a["revision"], "atMs").cmp(&number(&b["revision"], "atMs"))
            .then_with(|| string(&a["revision"], "id").encode_utf16().cmp(string(&b["revision"], "id").encode_utf16()))
            .then_with(|| right.cmp(left))
    })?.1["revision"].clone();
    let mut current: Vec<_> = records.iter().filter(|(_, row)| row["revision"]["id"] == revision["id"]).collect();
    current.sort_by_key(|(_, row)| std::cmp::Reverse(number(row, "atMs")));
    let mut latest_rows = BTreeMap::new();
    let [mut done, mut yielded, mut failed] = [BTreeSet::new(), BTreeSet::new(), BTreeSet::new()];
    let (mut planned, mut ok, mut broken, mut blocked) = (0, 0u64, 0u64, 0u64);
    for (_, record) in current {
        planned = planned.max(number(record, "planned"));
        ok = ok.saturating_add(number(&record["counts"], "ok"));
        broken = broken.saturating_add(number(&record["counts"], "broken"));
        blocked = blocked.saturating_add(number(&record["counts"], "blocked"));
        for row in rows(&record["rows"]) {
            latest_rows.entry((string(row, "family"), string(row, "crate"))).or_insert(row);
        }
        for job in rows(&record["jobs"]) {
            let group = match string(job, "state") { "done" => &mut done, "yielded" => &mut yielded, _ => &mut failed };
            group.insert(string(job, "id"));
        }
    }
    let mut visible: Vec<_> = latest_rows.into_values().collect();
    visible.sort_by(|a, b| {
        (a["status"] != "broken").cmp(&(b["status"] != "broken"))
            .then_with(|| string(a, "crate").encode_utf16().cmp(string(b, "crate").encode_utf16()))
            .then_with(|| string(a, "family").encode_utf16().cmp(string(b, "family").encode_utf16()))
    });
    let count = |state: &str, record: &Value| rows(&record["jobs"]).iter().filter(|row| row["state"] == state).count();
    let mut origins: Vec<_> = records.iter().map(|(_, record)| json!({
        "origin":record["origin"],"ageSeconds":seconds(now,number(record,"atMs")),
        "revision":record["revision"]["id"],"jobs":count("done",record)
    })).collect();
    origins.sort_by(|a, b| string(a, "origin").encode_utf16().cmp(string(b, "origin").encode_utf16()));
    Some(json!({
        "atMs":now,"revision":revision,"origins":origins,
        "jobs":{"planned":planned,"done":done.len(),"yielded":yielded.difference(&done).count(),"failed":failed.difference(&done).count()},
        "counts":{"ok":ok,"broken":broken,"blocked":blocked},"complete":done.len() as u64 >= planned,"rows":visible
    }))
}

enum Reading { Record(usize, Value), Failed(&'static str), Complete }

/// 📑️ A merged compile health board.
pub struct Board(Value);

impl Board {
    /// 📑️ A board of an already merged health section.
    pub fn of(section: Value) -> Self { Self(section) }
}

impl From<Board> for Value {
    fn from(board: Board) -> Self { board.0 }
}

/// 🚧️ An unavailable or incomplete health observation.
pub enum ReadFailure {
    Store(&'static str),
    Incomplete,
}

/// 📥️ Reads the admitted fleet store under one deadline and retains completed records.
pub fn read(
    admitted_store: impl FnOnce() -> Result<Option<PathBuf>, &'static str> + Send + 'static,
    duration: Duration,
    now: impl FnOnce() -> u64,
) -> (Option<Board>, Option<ReadFailure>) {
    let deadline = Instant::now() + duration;
    let (send, receive) = mpsc::sync_channel(limit("parallelism"));
    let _ = std::thread::Builder::new().name("fleet-health".into()).spawn(move || {
        let store = match admitted_store() {
            Ok(Some(store)) => store,
            Ok(None) => { let _ = send.send(Reading::Complete); return; },
            Err(reason) => { let _ = send.send(Reading::Failed(reason)); return; },
        };
        let directory = rows(&RULES["store"]["directory"]).iter().filter_map(Value::as_str).fold(store, |path, word| path.join(word));
        let (mut names, listed) = origin_names(&directory, limit("maximumEntries"), |_| true).unwrap_or((Vec::new(), true));
        let complete = names.len() <= limit("maximumOrigins") && listed;
        names.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        names.truncate(limit("maximumOrigins"));
        let tasks = names.into_iter().enumerate().collect();
        let maximum = RULES["limits"]["maximumRecordBytes"].as_u64().unwrap();
        let file = string(&RULES["store"], "recordFile");
        for (index, record) in read_parallel(tasks, limit("parallelism"), move |(index, name): &(usize, String)| {
            let record = if Instant::now() < deadline {
                read_record(&directory.join(name).join(file), maximum).and_then(|bytes| {
                    let raw = std::str::from_utf8(&bytes).ok()?;
                    RECORD.validate_json(raw).ok()?;
                    serde_json::from_str(raw).ok()
                })
            } else { None };
            (*index, record)
        }) {
            if let Some(record) = record {
                if send.send(Reading::Record(index, record)).is_err() { return; }
            }
        }
        if complete && Instant::now() < deadline { let _ = send.send(Reading::Complete); }
    });
    let mut records = Vec::new();
    let failure = loop {
        match receive.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(Reading::Record(index, value)) => records.push((index, value)),
            Ok(Reading::Complete) => break None,
            Ok(Reading::Failed(access)) => break Some(ReadFailure::Store(access)),
            Err(_) => break Some(ReadFailure::Incomplete),
        }
        if Instant::now() >= deadline {
            break Some(ReadFailure::Incomplete);
        }
    };
    (section(records, now()).map(Board), failure)
}

fn age(seconds: u64) -> String {
    if seconds < 90 { format!("{seconds} s") }
    else if seconds < 5400 { format!("{} min", seconds.saturating_add(30) / 60) }
    else { format!("{} h", seconds.saturating_add(1800) / 3600) }
}

impl Board {
/// 🖨️ Formats the compile health board with the selected language and detail limit.
pub fn render(&self, language: &str, limit: usize) -> String {
    let value = &self.0;
    let say = |key: &str, fields: &[(&str, &str)]| format_template(MESSAGES["messages"][key][language].as_str().unwrap(), fields);
    let counts = &value["counts"];
    let revision = string(&value["revision"], "id");
    let now = number(value, "atMs");
    let origins = rows(&value["origins"]);
    let mut lines = vec![say("section.head", &[
        ("revision", revision), ("age", &age(seconds(now, number(&value["revision"], "atMs")))),
        ("broken", &counts["broken"].to_string()), ("blocked", &counts["blocked"].to_string()), ("ok", &counts["ok"].to_string()),
        ("crates", &["broken", "blocked", "ok"].into_iter().map(|name| number(counts, name)).fold(0u64, u64::saturating_add).to_string()),
        ("done", &value["jobs"]["done"].to_string()), ("planned", &value["jobs"]["planned"].to_string()),
        ("origins", &origins.len().to_string()), ("partial", &if value["complete"] == true {String::new()} else {say("section.partial", &[])}),
    ])];
    for origin in origins.iter().filter(|origin| origin["revision"] != revision) {
        lines.push(say("section.behind", &[("origin", string(origin, "origin")), ("revision", string(origin, "revision")), ("age", &age(number(origin, "ageSeconds")))]));
    }
    for row in rows(&value["rows"]).iter().take(limit) {
        let error = &row["firstError"];
        let location = error["file"].as_str().map_or_else(|| "-".into(), |str| match error.get("line") {
            Some(line) => format!("{str}:{line}"), None => str.into(),
        });
        let diagnostic = format!("{}{}", error["code"].as_str().map_or_else(String::new, |code| format!("{code} ")),
            error["message"].as_str().unwrap_or("?").split('\n').next().unwrap_or_default());
        let key = if row["status"] == "blocked" {"row.blocked"} else {"row.broken"};
        lines.push(say(key, &[
            ("crate", string(row, "crate")), ("family", string(row, "family")), ("since", string(row, "sinceRevision")),
            ("where", &location), ("error", &diagnostic),
        ]));
        if let Some(blame) = row.get("blame") {
            let candidates = rows(&blame["candidates"]);
            let labels: Vec<_> = candidates.iter().map(|candidate| say("row.candidate", &[
                ("lane", string(candidate, "lane")), ("title", string(candidate, "title")), ("id", string(candidate, "id")),
                ("age", &age(seconds(now, number(candidate, "atMs")))), ("guess", &if candidate["exact"] == true {String::new()} else {say("row.guess", &[])}),
            ])).collect();
            lines.push(if labels.is_empty() {say("row.blame.none", &[])} else {say("row.blame", &[("candidates", &labels.join("; "))])});
        }
    }
    lines.join("\n") + "\n"
}

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_the_newest_board_without_merging_older_revisions() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let clock = number(&fixture, "clock");
        let records = rows(&fixture["records"]).iter().cloned().enumerate().rev().collect::<Vec<_>>();
        for (_, record) in &records { RECORD.validate_json(&record.to_string()).unwrap(); }
        let board = section(records, clock).unwrap();
        assert_eq!(board["atMs"], clock);
        for key in ["revision", "jobs", "counts", "rows", "complete"] {
            assert_eq!(board[key], fixture["expected"][key], "{key}");
        }
        let names = rows(&board["origins"]).iter().map(|origin| &origin["origin"]).collect::<Vec<_>>();
        assert_eq!(names, rows(&fixture["expected"]["origins"]).iter().collect::<Vec<_>>());
        assert_eq!(board["origins"][0]["ageSeconds"], 610);
        for language in ["en", "de"] {
            let display = Board(board.clone()).render(language, 1);
            assert!(display.contains("E1 fresh diagnostic (src/lib.rs:4)"));
            assert!(display.contains("Updated Library"));
            assert!(!display.contains("secondary"));
            assert!(!display.contains("lib-b"));
            assert!(display.ends_with('\n'));
        }
    }
}
