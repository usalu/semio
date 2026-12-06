//! 📊️ Projects and compares performance reports under authored benchmark policies.

#[path = "../⏲️latency/🦀️.rs"]
pub mod latency;

use semio_framework_schema_validator::{OwnedJsonSchemaValidator, ValidationControl};
use serde::{de::IgnoredAny, ser::SerializeMap, Deserialize, Serialize, Serializer};
use serde_json::{Number, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;
use std::time::Duration;

const CONTRACT: &str = include_str!("../🧬️schema/🔣️.json");
static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(CONTRACT).expect("bench contract"));
static OBJECTIVES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🎯️slo/🔣️.json")).expect("bench objectives"));
static REPORT: LazyLock<Result<OwnedJsonSchemaValidator, String>> = LazyLock::new(|| {
    let mut schema = SCHEMA.clone();
    schema.as_object_mut().expect("bench contract object").remove("required");
    schema.as_object_mut().expect("bench contract object").remove("additionalProperties");
    schema["$ref"] = "#/definitions/Report".into();
    OwnedJsonSchemaValidator::compile(&schema.to_string()).map_err(|error| error.to_string())
});

fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }
fn rows(value: &Value) -> &[Value] { value.as_array().map(Vec::as_slice).unwrap_or_default() }
fn text(value: &Value) -> &str { value.as_str().unwrap_or_default() }

#[derive(Debug)]
pub enum ReportError {
    InvalidJson(String),
    InvalidShape,
    InvalidPolicy(String),
    Cancelled,
}

struct Row<'a> {
    slo: &'a str,
    tool: &'a str,
    metric: &'a str,
    statistic: &'a str,
    direction: &'a str,
    unit: &'a str,
    tolerance_relative: Number,
    tolerance_absolute: Number,
    enforcement: &'a str,
    base: Option<Number>,
    current: Option<Number>,
    delta: Option<Number>,
    relative: Option<Number>,
    status: &'static str,
    reason: Option<&'a str>,
}

impl Serialize for Row<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(15))?;
        map.serialize_entry("slo", self.slo)?;
        map.serialize_entry("tool", self.tool)?;
        map.serialize_entry("metric", self.metric)?;
        map.serialize_entry("statistic", self.statistic)?;
        map.serialize_entry("direction", self.direction)?;
        map.serialize_entry("unit", self.unit)?;
        let missing = self.status == "missing";
        if !missing {
            map.serialize_entry("toleranceRelative", &self.tolerance_relative)?;
            map.serialize_entry("toleranceAbsolute", &self.tolerance_absolute)?;
            map.serialize_entry("enforcement", self.enforcement)?;
        }
        map.serialize_entry("base", &self.base)?;
        map.serialize_entry("current", &self.current)?;
        map.serialize_entry("delta", &self.delta)?;
        map.serialize_entry("relative", &self.relative)?;
        if missing {
            map.serialize_entry("toleranceRelative", &self.tolerance_relative)?;
            map.serialize_entry("toleranceAbsolute", &self.tolerance_absolute)?;
        }
        map.serialize_entry("status", self.status)?;
        if missing { map.serialize_entry("enforcement", self.enforcement)?; }
        map.serialize_entry("reason", &self.reason)?;
        map.end()
    }
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Tally {
    improved: usize,
    same: usize,
    regressed: usize,
    inconclusive: usize,
    incomparable: usize,
    new: usize,
    missing: usize,
    blocking_regressed: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ResultRows<'a> {
    version: u8,
    current_host_class: &'a str,
    baseline_host_class: &'a str,
    rows: Vec<Row<'a>>,
    tally: Tally,
}

/// 📤️ The displayed comparison and exit counts derived from one verified pair.
pub struct Comparison {
    pub json: String,
    pub text: String,
    pub markdown: String,
    pub blocking_regressed: usize,
    pub blocking_over_budget: usize,
}

fn number(value: f64) -> Option<Number> {
    if value.fract() == 0.0 && (-1e18..1e18).contains(&value) { Some(Number::from(value as i64)) }
    else { Number::from_f64(value) }
}

fn row_key(row: &Value) -> (&str, &str) { (text(&row["slo"]), text(&row["tool"])) }
fn series_key(series: &Value) -> (&str, &str) { (text(&series["probe"]), text(&series["tool"])) }

fn result_row<'a>(row: &'a Value, tolerance: &Value, base: Option<f64>, current: Option<f64>, status: &'static str, reason: Option<&'a str>) -> Row<'a> {
    let delta = base.zip(current).map(|(before, after)| after - before);
    Row {
        slo: text(&row["slo"]), tool: text(&row["tool"]), metric: text(&row["metric"]),
        statistic: text(&row["statistic"]), direction: text(&row["direction"]), unit: text(&row["unit"]),
        tolerance_relative: number(tolerance["relative"].as_f64().unwrap()).unwrap(),
        tolerance_absolute: number(tolerance["absolute"].as_f64().unwrap()).unwrap(),
        enforcement: text(&row["enforcement"]), base: base.and_then(number), current: current.and_then(number),
        delta: delta.and_then(number), relative: base.filter(|base| *base != 0.0).zip(delta).and_then(|(base, delta)| number(delta / base)),
        status, reason,
    }
}

fn classify(direction: &str, base: f64, current: f64, tolerance: &Value) -> &'static str {
    let relative = tolerance["relative"].as_f64().unwrap();
    let absolute = tolerance["absolute"].as_f64().unwrap();
    let upper = base * (1.0 + relative) + absolute;
    let lower = base * (1.0 - relative) - absolute;
    match (direction, current > upper, current < lower) {
        ("lower", true, _) | ("higher", _, true) => "regressed",
        ("lower", _, true) | ("higher", true, _) => "improved",
        _ => "same",
    }
}

fn series(report: &Value) -> BTreeMap<(&str, &str), bool> {
    let mut series = BTreeMap::new();
    for row in rows(&report["series"]) { series.entry(series_key(row)).or_insert(row["loadClass"] == "saturated"); }
    series
}

fn compare<'a>(slos: &Value, current: &'a Value, baseline: &'a Value) -> ResultRows<'a> {
    let known: BTreeMap<_, _> = rows(slos).iter().map(|row| (text(&row["id"]), &row["tolerance"])).collect();
    let tolerance = |row: &Value| known.get(text(&row["slo"])).copied().unwrap_or(&policy()["defaultTolerance"]);
    let before: BTreeMap<_, _> = rows(&baseline["rows"]).iter().map(|row| (row_key(row), row)).collect();
    let current_host_class = text(&current["host"]["hostClass"]);
    let baseline_host_class = text(&baseline["host"]["hostClass"]);
    let measured = series(current);
    let previous = series(baseline);
    let mut present = BTreeSet::new();
    let mut list = Vec::new();
    for row in rows(&current["rows"]) {
        let key = row_key(row);
        present.insert(key);
        let value = row["value"].as_f64();
        let tolerance = tolerance(row);
        let Some(old) = before.get(&key) else {
            list.push(result_row(row, tolerance, None, value, "new", None));
            continue;
        };
        let base = old["value"].as_f64();
        let (status, reason) = if current_host_class != baseline_host_class {
            ("incomparable", Some("host-class"))
        } else if let Some((base, value)) = base.zip(value).filter(|_| old["status"] != "unproven" && row["status"] != "unproven") {
            let status = classify(text(&row["direction"]), base, value, tolerance);
            if status == "regressed" && row["unit"] == "ms" && (measured.get(&series_key(row)) == Some(&true) || previous.get(&series_key(old)) == Some(&true)) {
                ("inconclusive", Some("host-saturated"))
            } else { (status, None) }
        } else {
            ("incomparable", Some(row["reason"].as_str().or_else(|| old["reason"].as_str()).unwrap_or("unavailable")))
        };
        list.push(result_row(row, tolerance, base, value, status, reason));
    }
    let probes: BTreeSet<_> = measured.keys().map(|key| key.0).collect();
    for row in rows(&baseline["rows"]) {
        if !present.contains(&row_key(row)) && probes.contains(text(&row["probe"])) {
            list.push(result_row(row, tolerance(row), row["value"].as_f64(), None, "missing", None));
        }
    }
    let mut tally = Tally::default();
    for row in &list {
        match row.status {
            "improved" => tally.improved += 1,
            "same" => tally.same += 1,
            "regressed" => { tally.regressed += 1; tally.blocking_regressed += usize::from(row.enforcement == "blocking"); }
            "inconclusive" => tally.inconclusive += 1,
            "incomparable" => tally.incomparable += 1,
            "new" => tally.new += 1,
            "missing" => tally.missing += 1,
            _ => unreachable!("comparison verdict"),
        }
    }
    ResultRows { version: 1, current_host_class, baseline_host_class, rows: list, tally }
}

/// 🗂️ The mounted cache partition and subfolder named by the bench policy for default history.
pub fn history_location() -> (&'static str, &'static str) {
    let history = &policy()["history"];
    (text(&history["partition"]), text(&history["directory"]))
}

/// 📏️ Path length limit declared by the benchmark before durable output.
pub fn maximum_output_path() -> usize { policy()["maximumPathLength"].as_u64().unwrap() as usize }

/// 📈️ The largest supported repeat count used when reporting invalid options.
pub fn maximum_runs() -> usize { policy()["maximumRuns"].as_u64().unwrap() as usize }

/// 🗓️ Selects the two newest distinct timestamps of this host class in one pass.
pub fn history_pair<S: AsRef<str>, E>(names: impl IntoIterator<Item = Result<S, E>>, host_class: &str) -> Result<Option<(String, String)>, E> {
    let mut newest = String::new();
    let mut older = String::new();
    for name in names {
        let name = name?;
        let name = name.as_ref();
        let Some((stamp, class)) = name.strip_suffix(".json").and_then(|name| name.split_once('-')) else { continue; };
        if class != host_class || stamp.len() != 16 || stamp.as_bytes()[8] != b'T' || stamp.as_bytes()[15] != b'Z'
            || !stamp.as_bytes()[..8].iter().chain(&stamp.as_bytes()[9..15]).all(u8::is_ascii_digit) { continue; }
        if name > newest.as_str() { older = newest; newest = name.into(); }
        else if name < newest.as_str() && name > older.as_str() { older = name.into(); }
    }
    Ok((!older.is_empty()).then_some((newest, older)))
}

#[path = "🎨️presentation/🦀️.rs"]
mod presentation;
pub use presentation::format_metric;

/// 📃️ One report accepted by the authored closed benchmark schema.
pub struct StoredReport(Value);

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct HostIdentity { host_class: String }

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct SeriesIdentity { probe: String, tool: String, load_class: String }

#[derive(Deserialize, Serialize)]
struct ReportProjection { host: HostIdentity, series: Vec<SeriesIdentity>, rows: Vec<Value> }

impl StoredReport {
    /// 🔍️ Reads a JSON report after validating it with the first-party schema validator.
    pub fn parse(json: &str) -> Result<Self, ReportError> {
        Self::parse_cancellable(json, &|| false)
    }

    /// ⏱️ Stops validation when the caller's original cancellation or deadline is observed.
    pub fn parse_cancellable(json: &str, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Self, ReportError> {
        if cancelled() { return Err(ReportError::Cancelled); }
        let validator = REPORT.as_ref().map_err(|error| ReportError::InvalidPolicy(error.clone()))?;
        let control = ValidationControl::new(8_388_608);
        let validate = || validator.validate_json_with_control(json, &control).is_ok();
        let valid = if json.len() <= 1_048_576 { validate() } else {
            std::thread::scope(|scope| {
                let (done, wait) = std::sync::mpsc::channel::<()>();
                let control = &control;
                scope.spawn(move || {
                    while wait.recv_timeout(Duration::from_millis(10)) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
                        if cancelled() { control.cancel(); break; }
                    }
                });
                let result = validate();
                let _ = done.send(());
                result
            })
        };
        if cancelled() { return Err(ReportError::Cancelled); }
        if !valid {
            return Err(serde_json::from_str::<IgnoredAny>(json).err().map_or(ReportError::InvalidShape, |error| ReportError::InvalidJson(error.to_string())));
        }
        let report = serde_json::from_str::<ReportProjection>(json).map_err(|_| ReportError::InvalidShape)?;
        Ok(Self(serde_json::to_value(report).expect("closed benchmark report projection")))
    }
}

/// 📊️ Compares two verified reports using the current authored objectives.
pub fn stored(current: &StoredReport, baseline: &StoredReport, language: &str) -> Comparison {
    let (current_report, baseline_report) = (&current.0, &baseline.0);
    let comparison = compare(&OBJECTIVES["slos"], current_report, baseline_report);
    let over: Vec<_> = rows(&current_report["rows"]).iter().filter(|row| row["status"] == "fail").collect();
    Comparison {
        json: serde_json::to_string_pretty(&comparison).expect("finite closed comparison"),
        text: presentation::render(&comparison, &over, language, false),
        markdown: presentation::render(&comparison, &over, language, true),
        blocking_regressed: comparison.tally.blocking_regressed,
        blocking_over_budget: over.iter().filter(|row| row["enforcement"] == "blocking").count(),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
