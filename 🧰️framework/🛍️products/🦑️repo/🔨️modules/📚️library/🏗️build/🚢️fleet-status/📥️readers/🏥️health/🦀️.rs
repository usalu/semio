//! 🏥️ The compile health of the fleet: the records every scheduled machine publishes in the fleet store, merged to the newest revision any machine checked, as ordered facts.
//!
//! @see ../../../🏥️compile-health/🟦️.ts `healthSectionV1`

use super::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_dashboard_fleet::compile_health::Board;
use semio_framework_repo_dashboard_fleet::readiness::limit;
use semio_framework_repo_dashboard_fleet::store::{origin_names, read_parallel, read_record};
use semio_framework_repo_fleet_status::access::Q;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use std::collections::BTreeSet;
use std::sync::LazyLock;

static RULES: LazyLock<serde_json::Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🏥️compile-health/🔣️.json")).expect("compile health rules"));
static RECORD: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let mut schema: serde_json::Value = serde_json::from_str(include_str!("../../../🏥️compile-health/🧬️schema/🔣️.json")).expect("compile health schema");
    schema["$ref"] = serde_json::json!("#/definitions/Record");
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("compile health record schema")
});

static TARGETS: LazyLock<serde_json::Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🚧️limits/🕳️missing-targets/🔣️.json")).expect("missing targets policy"));
static REPORT: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let mut schema: serde_json::Value = serde_json::from_str(include_str!("../../../🚧️limits/🕳️missing-targets/🧬️schema/🔣️.json")).expect("missing targets schema");
    schema["$ref"] = serde_json::json!("#/definitions/Report");
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("missing targets report schema")
});

fn utf16(left: &str, right: &str) -> std::cmp::Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

fn seconds(now: u64, past: f64) -> u64 { (now as f64 - past + 500.0).floor().max(0.0) as u64 / 1000 }

/// 🔀️ Merges the records of all machines: the newest revision decides, the freshest record wins a crate, a job is done when any record finished it.
pub fn section(records: &[Json], now: u64) -> Option<Json> {
    let newest = records.iter().reduce(|best, next| {
        let (a, b) = (best.at("revision"), next.at("revision"));
        if b.at("atMs").num().total_cmp(&a.at("atMs").num()).then_with(|| utf16(b.at("id").text(), a.at("id").text())).is_gt() { next } else { best }
    })?.at("revision").clone();
    let mut current: Vec<&Json> = records.iter().filter(|record| record.at("revision").at("id").text() == newest.at("id").text()).collect();
    current.sort_by(|left, right| right.at("atMs").num().total_cmp(&left.at("atMs").num()));
    let mut rows: Vec<(String, &Json)> = Vec::new();
    for record in &current {
        for row in record.at("rows").list() {
            let key = format!("{}\0{}", row.at("family").text(), row.at("crate").text());
            if !rows.iter().any(|(known, _)| *known == key) { rows.push((key, row)); }
        }
    }
    let [mut done, mut yielded, mut failed] = [BTreeSet::new(), BTreeSet::new(), BTreeSet::new()];
    for record in current.iter().rev() {
        for job in record.at("jobs").list() {
            match job.at("state").text() { "done" => done.insert(job.at("id").text()), "yielded" => yielded.insert(job.at("id").text()), _ => failed.insert(job.at("id").text()) };
        }
    }
    let count = |name: &str| current.iter().map(|record| record.at("counts").at(name).num()).sum::<f64>() as u64;
    let planned = current.iter().map(|record| record.at("planned").num()).fold(f64::MIN, f64::max).max(0.0) as u64;
    let mut visible: Vec<&Json> = rows.into_iter().map(|(_, row)| row).collect();
    visible.sort_by(|left, right| ((left.at("status").text() != "broken") as u8).cmp(&((right.at("status").text() != "broken") as u8))
        .then_with(|| utf16(left.at("crate").text(), right.at("crate").text())).then_with(|| utf16(left.at("family").text(), right.at("family").text())));
    let mut origins: Vec<Json> = records.iter().map(|record| Json::obj().with("origin", record.at("origin").clone()).with("ageSeconds", Json::from(seconds(now, record.at("atMs").num())))
        .with("revision", record.at("revision").at("id").clone()).with("jobs", Json::from(record.at("jobs").list().iter().filter(|job| job.at("state").text() == "done").count()))).collect();
    origins.sort_by(|left, right| utf16(left.at("origin").text(), right.at("origin").text()));
    let outstanding = |set: &BTreeSet<&str>| set.difference(&done).count();
    Some(Json::obj().with("atMs", Json::from(now)).with("revision", newest).with("origins", Json::Arr(origins))
        .with("jobs", Json::obj().with("planned", Json::from(planned)).with("done", Json::from(done.len())).with("yielded", Json::from(outstanding(&yielded))).with("failed", Json::from(outstanding(&failed))))
        .with("counts", Json::obj().with("ok", Json::from(count("ok"))).with("broken", Json::from(count("broken"))).with("blocked", Json::from(count("blocked"))))
        .with("complete", Json::Bool(done.len() as u64 >= planned))
        .with("rows", Json::Arr(visible.into_iter().cloned().collect())))
}

/// 📥️ The newest valid report of missing targets as the `missingTargets` fact, the targets a journal names first.
///
/// @see ../../../🚧️limits/🕳️missing-targets/🟦️.ts `readMissingTargetsFactV1`
fn missing_targets(directory: &std::path::Path, names: &[String], now: u64) -> Option<Json> {
    let limit = |key: &str| TARGETS["limits"][key].as_u64().unwrap_or(0);
    let file = TARGETS["store"]["recordFile"].as_str()?;
    let mut newest: Option<Json> = None;
    for name in names.iter().take(limit("maximumOrigins") as usize) {
        let Some(report) = read_record(&directory.join(name).join(file), limit("maximumRecordBytes")).and_then(|bytes| {
            let raw = std::str::from_utf8(&bytes).ok()?;
            REPORT.validate_json(raw).ok()?;
            Json::parse(raw)
        }) else { continue };
        if newest.as_ref().is_none_or(|known| report.at("atMs").num() > known.at("atMs").num()) { newest = Some(report); }
    }
    let report = newest?;
    let (held, free): (Vec<&Json>, Vec<&Json>) = report.at("findings").list().iter().partition(|row| row.has("holder"));
    let rows: Vec<Json> = held.into_iter().chain(free).take(limit("maximumReported") as usize).map(|row| {
        let entry = Json::obj().with("kind", row.at("kind").clone()).with("target", row.at("target").clone())
            .with("importer", row.at("importers").list().first().cloned().unwrap_or_else(|| Json::from("")))
            .with("others", Json::from((row.at("importerCount").num() as u64).saturating_sub(1)));
        if row.has("holder") { entry.with("holder", row.at("holder").at("origin").clone()).with("operation", row.at("holder").at("operation").clone()) } else { entry }
    }).collect();
    Some(Json::obj().with("origin", report.at("origin").clone()).with("ageSeconds", Json::from(seconds(now, report.at("atMs").num())))
        .with("total", report.at("total").clone()).with("rows", Json::Arr(rows)))
}

/// 📥️ The `health` fact of the fleet store, nothing when no machine publishes a record; beside it the `missingTargets` fact.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let Some(store) = ctx.store()? else { return Ok(Json::obj()) };
    let directory = RULES["store"]["directory"].as_array().into_iter().flatten().filter_map(|word| word.as_str()).fold(store, |path, word| path.join(word));
    let (mut names, listed) = origin_names(&directory, limit("maximumEntries"), |_| true).unwrap_or((Vec::new(), true));
    let complete = names.len() <= limit("maximumOrigins") && listed;
    names.sort_by(|left, right| utf16(left, right));
    names.truncate(limit("maximumOrigins"));
    let mut facts = Json::obj();
    if let Some(missing) = missing_targets(&directory, &names, ctx.now) {
        facts.set("missingTargets", missing);
        ctx.publish(facts.clone());
    }
    let maximum = RULES["limits"]["maximumRecordBytes"].as_u64().unwrap_or(0);
    let file = RULES["store"]["recordFile"].as_str().unwrap_or("compile-health.json").to_owned();
    let (cancelled, deadline) = (ctx.clone(), ctx.deadline);
    let found = read_parallel(names.into_iter().enumerate().collect(), limit("parallelism"), move |(index, name): &(usize, String)| {
        let record = if !cancelled.cancelled() && std::time::Instant::now() < deadline {
            read_record(&directory.join(name).join(&file), maximum).and_then(|bytes| {
                let raw = std::str::from_utf8(&bytes).ok()?;
                RECORD.validate_json(raw).ok()?;
                Json::parse(raw)
            })
        } else { None };
        (*index, record)
    });
    let mut records: Vec<(usize, Json)> = Vec::new();
    for (index, record) in found {
        if let Some(record) = record {
            records.push((index, record));
            records.sort_by_key(|(index, _)| *index);
            let ordered: Vec<Json> = records.iter().map(|(_, record)| record.clone()).collect();
            if let Some(partial) = section(&ordered, ctx.now) { ctx.publish(facts.clone().with("health", partial)); }
        }
        if ctx.cancelled() { return Err(ctx.timeout()); }
    }
    if !complete || ctx.cancelled() { return Err(ctx.timeout()); }
    let ordered: Vec<Json> = records.into_iter().map(|(_, record)| record).collect();
    if let Some(found) = section(&ordered, ctx.now) { facts.set("health", found); }
    Ok(facts)
}

/// 🧾️ The text lines of the section as `repo fleet status --detail` shows them.
pub fn lines(section: &Json, language: &str, rows: usize) -> Vec<String> {
    let value: serde_json::Value = serde_json::from_str(&section.compact()).unwrap_or(serde_json::Value::Null);
    Board::of(value).render(language, rows).lines().map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_section_equals_the_typescript_twin() {
        let fixture = Json::parse(include_str!("../🧪️tests/🧫️fixtures/group-d.json")).expect("fixture");
        let health = fixture.at("health");
        let section = section(health.at("records").list(), health.at("now").num() as u64).expect("section");
        assert_eq!(section.pretty(), health.at("section").pretty());
    }
}
