//! ⏲️ Aggregates command phase profiles against the authored latency budget.
use serde_json::{json, Map};
pub use serde_json::Value;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("latency schema"));
pub static BUDGETS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🎯️budgets/🔣️.json")).expect("latency budgets"));

pub fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }
fn groups() -> &'static [Value] { array(&SCHEMA["definitions"]["Groups"]["const"]) }
fn trips() -> &'static Value { &SCHEMA["definitions"]["Trips"]["const"] }
pub fn array(value: &Value) -> &[Value] { value.as_array().map(Vec::as_slice).expect("latency array") }
pub fn text(value: &Value) -> &str { value.as_str().expect("latency text") }
pub fn number(value: &Value) -> f64 { value.as_f64().expect("latency number") }
pub fn integer(value: &Value) -> u64 { value.as_u64().expect("latency integer") }

fn trip_ids() -> impl Iterator<Item = &'static str> { array(&SCHEMA["definitions"]["Trip"]["enum"]).iter().map(text) }

pub fn round(value: f64, scale: f64) -> f64 { (value * scale + 0.5).floor() / scale }

pub fn numeric(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < i64::MAX as f64 { json!(value as i64) } else { json!(value) }
}

pub fn observe(stderr: &[u8], wall: f64, required: Option<&str>) -> Value {
    let mut phases: Vec<f64> = vec![0.0; groups().len()];
    let mut counts = vec![0; trip_ids().count()];
    let fallback = groups().iter().position(|group| group["id"] == "other").expect("other group");
    let timeline = semio_framework_repo_profile::timeline::observe(
        semio_framework_repo_profile::timeline::read(stderr), wall,
        |phase| phase.starts_with(text(&policy()["tripPrefix"])),
    );
    let required = required.map(|phase| json!({"name":phase,"durationMs":timeline.phases.get(phase).filter(|duration| **duration > 0.0).map(|duration| numeric(round(*duration, 10.0)))}));
    for (phase, duration) in timeline.phases {
        let index = groups().iter().position(|group| array(&group["prefixes"]).iter().any(|prefix| phase.starts_with(text(prefix)))).unwrap_or(fallback);
        phases[index] += duration;
    }
    for phase in timeline.events {
        for (index, id) in trip_ids().enumerate() {
            let marker = text(&trips()[id]["marker"]);
            if if marker.ends_with('.') { phase.starts_with(marker) } else { phase == marker } { counts[index] += 1; }
        }
    }
    let uncovered = timeline.uncovered;
    let phases: Map<_, _> = groups().iter().zip(phases).map(|(group, value)| {
        let id = text(&group["id"]);
        (id.to_owned(), numeric(round(if id == "uncovered" { uncovered } else { value }, 10.0)))
    }).collect();
    let trips: Map<_, _> = trip_ids().zip(counts).map(|(id, count)| {
        (id.to_owned(), if trips()[id]["measured"] == true { json!(count) } else { Value::Null })
    }).collect();
    let mut observation = json!({"wallMs":numeric(round(wall, 10.0)), "processes":timeline.processes, "phases":phases, "trips":trips});
    if let Some(profile) = required { observation["profilePhase"] = profile; }
    observation
}

fn median(values: impl Iterator<Item = f64>) -> Option<f64> {
    let mut sorted: Vec<_> = values.collect();
    sorted.sort_by(f64::total_cmp);
    let mid = sorted.len() / 2;
    let center = *sorted.get(mid)?;
    Some(if sorted.len() % 2 == 0 { (sorted[mid - 1] + center) / 2.0 } else { center })
}

fn path<'a>(value: &'a Value, segments: &[&str]) -> &'a Value {
    segments.iter().fold(value, |value, segment| &value[segment])
}

fn verdict(samples: &[&Value], command: &Value, factor: f64) -> Value {
    let measure = |segments: &[&str]| median(samples.iter().filter_map(|row| path(row, segments).as_f64()));
    let tolerance = command["toleranceMs"].as_f64().unwrap_or_else(|| number(&policy()["toleranceMilliseconds"]));
    let breach = number(&policy()["breachRatio"]);
    let row = |metric: String, value: Option<f64>, budget: f64, ok: f64, warn: f64| {
        let status = match value {
            None => "unmeasured",
            Some(value) if value <= ok => "ok",
            Some(value) if value <= warn => "warn",
            Some(_) => "breach",
        };
        let ratio = value.filter(|_| budget != 0.0).map(|value| numeric(round(value / budget, 100.0)));
        json!({"metric":metric,"value":value.map(numeric),"budget":numeric(budget),"ratio":ratio,"status":status})
    };
    let time = |metric, value, budget: &Value| {
        let limit = (number(budget) * factor.max(1.0)).ceil();
        row(metric, value, limit, limit + tolerance, limit * breach + tolerance)
    };
    let mut metrics = vec![time("wall".into(), measure(&["wallMs"]), &command["wallMs"])];
    for group in groups() {
        let id = text(&group["id"]);
        if let Some(budget) = command["phases"].get(id) { metrics.push(time(format!("phase:{id}"), measure(&["phases", id]), budget)); }
    }
    for id in trip_ids() {
        if let Some(budget) = command["trips"].get(id).map(number) {
            metrics.push(row(format!("trips:{id}"), measure(&["trips", id]), budget, budget, (budget + 1.0).max((budget * breach).ceil())));
        }
    }
    let overall = ["breach", "warn", "ok"].into_iter().find(|status| metrics.iter().any(|row| row["status"] == *status)).unwrap_or("unmeasured");
    json!({"status":overall,"rows":metrics})
}

pub fn expected_exit(command: &Value) -> i64 {
    command["expectedExit"].as_i64().unwrap_or(0)
}

pub fn profile_failure(command: &Value, observation: &Value) -> Option<String> {
    let phase = command["requiredProfile"]["phase"].as_str()?;
    if observation["profilePhase"]["name"] == phase && observation["profilePhase"]["durationMs"].is_number() { return None; }
    let message = |language| text(&SCHEMA["definitions"]["Labels"]["const"]["missingProfile"][language]).replace("{phase}", phase);
    Some(format!("{}\n{}", message("en"), message("de")))
}

pub fn result(command: &Value, samples: Vec<Value>, reason: Option<String>, factor: f64) -> Value {
    let reason = reason.or_else(|| samples.iter().find_map(|sample| profile_failure(command, &sample["observation"])));
    let complete = reason.is_none() && !samples.is_empty()
        && samples.iter().all(|sample| sample["exit"].as_i64() == Some(expected_exit(command)));
    let verdict = complete.then(|| {
        let observations = samples.iter().map(|sample| &sample["observation"]).collect::<Vec<_>>();
        verdict(&observations, command, factor)
    });
    let status = if verdict.is_some() { "ran" } else { "failed" };
    let mut result = json!({"command":command["id"],"status":status,"samples":samples,"verdict":verdict});
    if let Some(reason) = reason { result["reason"] = json!(reason); }
    if let Some(mode) = command["requiredProfile"]["mode"].as_str() { result["mode"] = json!(mode); }
    result
}

pub fn failed_required(report: &Value) -> String {
    array(&report["results"]).iter().filter(|row| row["mode"].is_string() && row["status"] == "failed")
        .map(|row| text(&row["command"])).collect::<Vec<_>>().join(", ")
}

pub fn failed_required_text(commands: &str) -> String {
    let labels = &SCHEMA["definitions"]["Labels"]["const"]["failedRequired"];
    format!("{}: {commands}\n{}: {commands}", text(&labels["en"]), text(&labels["de"]))
}

pub fn exceeded(report: &Value) -> Vec<String> {
    array(&report["results"]).iter().flat_map(|run| {
        run["verdict"]["rows"].as_array().into_iter().flatten()
            .filter(|row| matches!(text(&row["status"]), "warn" | "breach"))
            .map(|row| format!("{} {}", text(&run["command"]), text(&row["metric"])))
    }).collect()
}

pub fn render(report: &Value, deutsch: bool) -> String {
    let lang = if deutsch { "de" } else { "en" };
    let t = |label: &str| text(&SCHEMA["definitions"]["Labels"]["const"][label][lang]);
    let cell = |value: &Value| value.as_f64().map(|value| round(value, 10.0).to_string()).unwrap_or_else(|| "-".into());
    let host = &report["host"];
    let mut out = vec![format!("{}: {} ({} CPU, {} MB)", t("speed"), host["speedFactor"], host["cpus"], host["memoryMb"]), String::new()];
    for result in array(&report["results"]) {
        let command = array(&BUDGETS["commands"]).iter().find(|command| command["id"] == result["command"]).expect("budgeted command");
        out.push(format!("### {}", text(&command["title"][lang])));
        if result["verdict"].is_null() {
            let label = if result["status"] == "skipped" { t("skipped") } else { t("failed") };
            out.push(result["reason"].as_str().map(|reason| format!("{label}: {reason}")).unwrap_or_else(|| label.into()));
            out.push(String::new());
            continue;
        }
        out.push(format!("| {} | {} | {} | {} | {} |", t("metric"), t("value"), t("budget"), t("ratio"), t("status")));
        out.push("| --- | --- | --- | --- | --- |".into());
        for row in array(&result["verdict"]["rows"]) {
            let metric = text(&row["metric"]);
            let label = match metric.split_once(':') {
                Some(("phase", id)) => {
                    let group = groups().iter().find(|group| group["id"] == id).expect("known group");
                    format!("{} {}", t("phase"), text(&group["title"][lang]))
                }
                Some((_, id)) => format!("{} {}", t("trips"), text(&trips()[id]["title"][lang])),
                None => t("wall").into(),
            };
            let status = match text(&row["status"]) {
                "warn" => t("warn"),
                "breach" => t("breach"),
                "unmeasured" => t("unmeasured"),
                _ => t("ok"),
            };
            let ratio = if row["ratio"].is_null() { "-".into() } else { row["ratio"].to_string() };
            out.push(format!("| {label} | {} | {} | {ratio} | {status} |", cell(&row["value"]), row["budget"]));
        }
        out.push(String::new());
    }
    out.join("\n")
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
