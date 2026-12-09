//! 🌡️ Capacity: the host sample, the live grants (reserved against really used), the queue in decision order and what earlier runs of each operation took.
//!
//! @see ../🟦️.ts `readFleetCapacityV1`

use super::Context;
use semio_framework_io_ordered_json::Json;
use serde_json::Value;
use std::collections::HashMap;

const REASONS_KEPT: [&str; 5] = ["fits", "reduced", "override", "shrunk", "lent"];

fn number(value: &Value) -> u64 { value.as_u64().unwrap_or_default() }

fn seconds_since(now: u64, at: &Value) -> u64 { (now as i64 - at.as_u64().unwrap_or_default() as i64).max(0) as u64 / 1000 }

fn with(mut fields: Vec<(String, Json)>, key: &str, value: Option<Json>) -> Vec<(String, Json)> {
    if let Some(value) = value { fields.push((key.to_owned(), value)); }
    fields
}

fn agent_of(ctx: &Context, cache: &mut HashMap<String, Option<String>>, session: Option<&str>) -> Option<Json> {
    let address = session?;
    let found = cache.entry(address.to_owned()).or_insert_with(|| {
        let env = |name: &str| ctx.env(name);
        let registry = crate::session_store::registry(&env);
        crate::session_store::address_parts(address).and_then(|(tree, id)| crate::session_store::read(&registry, tree, id)).and_then(|found| found["agent"]["id"].as_str().map(str::to_owned))
    });
    found.clone().map(Json::from)
}

fn session_fields(ctx: &Context, cache: &mut HashMap<String, Option<String>>, fields: Vec<(String, Json)>, session: Option<&str>) -> Vec<(String, Json)> {
    let fields = with(fields, "session", session.map(Json::from));
    let agent = agent_of(ctx, cache, session);
    with(fields, "agent", agent)
}

fn samples(directory: &std::path::Path) -> Option<Value> {
    let protocol = &crate::host_capacity::SCHEMA["definitions"]["Protocol"]["const"];
    let path = directory.join(protocol["estimatesFile"].as_str()?);
    if std::fs::metadata(&path).ok()?.len() > protocol["maximumEstimateBytes"].as_u64()? { return None; }
    let store: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    (store["measure"] == crate::host_capacity::SCHEMA["definitions"]["Observers"]["const"]["measure"]).then_some(store)
}

/// 🌡️ The admission observation of the machine gate as the facts of the capacity section.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let env = |name: &str| ctx.env(name);
    let cancelled = || ctx.cancelled() || ctx.remaining().is_zero();
    let observation = match crate::native::ports().map_or(Ok(None), |ports| (ports.capacity)(&ctx.root, &env, &cancelled)) {
        Ok(Some(observation)) => observation,
        Ok(None) => return Ok(Json::obj()),
        Err(_) => return Err(if cancelled() { ctx.timeout() } else { "host capacity unreadable".to_owned() }),
    };
    let snapshot = &observation.snapshot;
    let (now, rows) = (ctx.now, |key: &str| snapshot[key].as_array().map(Vec::as_slice).unwrap_or_default());
    let mut agents = HashMap::new();
    let grants: Vec<Json> = rows("grants").iter().map(|row| {
        let mut fields: Vec<(String, Json)> = ["id", "operation", "pid", "jobs", "reservedMegabytes", "observedMegabytes"].iter().map(|key| ((*key).to_owned(), Json::from_value(&row[*key]))).collect();
        fields.push(("heldSeconds".to_owned(), Json::from(seconds_since(now, &row["admittedAtMs"]))));
        fields = with(fields, "phase", row.get("phase").filter(|value| !value.is_null()).map(Json::from_value));
        fields = with(fields, "lent", row.get("lentSinceMs").filter(|value| !value.is_null()).map(|_| Json::Bool(true)));
        Json::Obj(session_fields(ctx, &mut agents, fields, row["session"].as_str()))
    }).collect();
    let evaluation = &snapshot["evaluation"];
    let decisions: Vec<&Value> = evaluation["decisions"].as_array().map(|rows| rows.iter().collect()).unwrap_or_default();
    let order = |id: &Value| decisions.iter().position(|row| row["id"] == *id).unwrap_or(usize::MAX);
    let mut queued: Vec<&Value> = rows("waiters").iter().collect();
    queued.sort_by(|left, right| order(&left["request"]["id"]).cmp(&order(&right["request"]["id"])).then(number(&left["arrivedAtMs"]).cmp(&number(&right["arrivedAtMs"]))));
    let messages = &crate::host_capacity::SCHEMA["definitions"]["Messages"]["const"][ctx.language.as_str()]["reasons"];
    let waiters: Vec<Json> = queued.iter().enumerate().map(|(index, row)| {
        let request = &row["request"];
        let reason = decisions.iter().find(|decision| decision["id"] == request["id"]).and_then(|decision| decision["reason"].as_str()).unwrap_or("queue-order");
        let text = if REASONS_KEPT.contains(&reason) { Some(Json::from(reason)) } else { messages[reason].as_str().map(Json::from) };
        let mut fields: Vec<(String, Json)> = vec![("id".into(), Json::from_value(&request["id"])), ("operation".into(), Json::from_value(&request["operation"])), ("pid".into(), Json::from_value(&row["pid"])),
            ("needMegabytes".into(), Json::from(number(&request["fixedMegabytes"]) + number(&request["minimumJobs"]) * number(&request["perJobMegabytes"]))),
            ("waitedSeconds".into(), Json::from(seconds_since(now, &row["arrivedAtMs"]))), ("reason".into(), Json::from(reason))];
        fields = with(fields, "reasonText", text);
        fields.push(("position".into(), Json::from(index + 1)));
        Json::Obj(session_fields(ctx, &mut agents, fields, row["session"].as_str()))
    }).collect();
    let mut active = Json::obj();
    if let Some(store) = samples(&crate::host_capacity::directory(&env).unwrap_or_default()) {
        let mut wanted: Vec<&str> = Vec::new();
        for row in rows("grants").iter().chain(queued.iter().copied().map(|row| &row["request"])) {
            if let Some(operation) = row["operation"].as_str() { if !wanted.contains(&operation) { wanted.push(operation); } }
        }
        for operation in wanted {
            if let Some(list) = store["classes"][operation]["samples"].as_array() {
                active.set(operation, Json::Arr(list.iter().rev().map(|sample| Json::from_value(&sample["activeMilliseconds"])).collect()));
            }
        }
    }
    let host = &snapshot["host"];
    let total = number(&host["totalMegabytes"]);
    let floor = number(&evaluation["floorMegabytes"]);
    let host_fact = Json::obj().with("ageSeconds", Json::from(seconds_since(now, &host["atMs"]))).with("platform", Json::from_value(&host["platform"])).with("cores", Json::from_value(&host["cores"]))
        .with("totalMegabytes", Json::from_value(&host["totalMegabytes"])).with("availableMegabytes", Json::from_value(&host["availableMegabytes"])).with("pressure", Json::from_value(&host["pressure"]))
        .with("swapUsedMegabytes", Json::from_value(&host["swapUsedMegabytes"])).with("load", Json::from_value(&host["load"]));
    let capacity = Json::obj().with("floorMegabytes", Json::from_value(&evaluation["floorMegabytes"])).with("headroomMegabytes", Json::from_value(&evaluation["headroomMegabytes"]))
        .with("capacityMegabytes", Json::from(total.saturating_sub(floor))).with("grants", Json::Arr(grants)).with("waiters", Json::Arr(waiters));
    Ok(Json::obj().with("host", host_fact).with("capacity", capacity).with("activeMilliseconds", active))
}
