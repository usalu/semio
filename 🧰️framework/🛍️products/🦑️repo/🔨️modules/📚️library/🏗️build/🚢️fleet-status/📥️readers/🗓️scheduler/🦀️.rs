//! 🗓️ Scheduler: the host-wide queue, read without taking its lock.
//!
//! @see ../🟦️.ts `readFleetSchedulerV1`, `fleetFactOfSnapshotV1` of the scheduler

use super::Context;
use semio_framework_io_ordered_json::Json;
use serde_json::Value;

fn index(name: &str) -> Option<u32> { name.parse::<u32>().ok().filter(|number| *number < u32::MAX && number.to_string() == name) }

fn job(row: &Value) -> Json {
    let mut fields: Vec<(String, Json)> = ["key", "class", "priority", "depth", "agents", "tickets", "reserveMegabytes"].iter().map(|key| ((*key).to_owned(), Json::from_value(&row[*key]))).collect();
    fields.push(("waitedSeconds".into(), Json::from(row["waitedMs"].as_u64().unwrap_or_default() / 1000)));
    if let Some(position) = row.get("position").filter(|value| !value.is_null()) { fields.push(("position".into(), Json::from_value(position))); }
    if let Some(run) = row["runMs"].as_u64() { fields.push(("runSeconds".into(), Json::from(run / 1000))); }
    if row["progress"].is_object() {
        let progress = &row["progress"];
        fields.push(("progress".into(), Json::Obj(["phase", "done", "total"].iter().filter(|key| !progress[**key].is_null()).map(|key| ((*key).to_owned(), Json::from_value(&progress[*key]))).collect())));
    }
    if row["stopping"] == true { fields.push(("stopping".into(), Json::Bool(true))); }
    Json::Obj(fields)
}

fn fact(snapshot: &Value) -> Json {
    let rows = |key: &str| snapshot[key].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut owners: Vec<(&String, &Value)> = snapshot["perAgentShare"].as_object().map(|map| map.iter().collect()).unwrap_or_default();
    owners.sort_by(|(left, _), (right, _)| match (index(left), index(right)) {
        (Some(left), Some(right)) => left.cmp(&right),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        _ => left.encode_utf16().cmp(right.encode_utf16()),
    });
    let agents = owners.into_iter().map(|(name, row)| Json::obj().with("agent", Json::from(name.as_str())).with("running", Json::from_value(&row["running"])).with("queued", Json::from_value(&row["queued"]))
        .with("served", Json::from_value(&row["served"])).with("percent", Json::from((row["share"].as_f64().unwrap_or_default() * 100.0 + 0.5).floor() as i64))).collect();
    Json::obj().with("budgetMegabytes", Json::from_value(&snapshot["hostBudgetMegabytes"])).with("reservedMegabytes", Json::from_value(&snapshot["reservedMegabytes"]))
        .with("running", Json::Arr(rows("running").iter().map(job).collect())).with("queued", Json::Arr(rows("queued").iter().map(job).collect())).with("agents", Json::Arr(agents))
}

/// 🗓️ The shared scheduler queue as the facts of the scheduler section.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let env = |name: &str| ctx.env(name);
    let snapshot = crate::native::ports().and_then(|ports| (ports.scheduler)(&env)).ok_or_else(|| if ctx.cancelled() || ctx.remaining().is_zero() { ctx.timeout() } else { "scheduler snapshot unavailable".to_owned() })?;
    Ok(Json::obj().with("scheduler", fact(&snapshot)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_facts_of_a_snapshot_equal_the_typescript_twin() {
        let corpus = Json::parse(include_str!("🧪️tests/🔣️.json")).expect("fixtures");
        assert_eq!(corpus.get("cases").map(Json::as_array).map(<[Json]>::len), Some(2));
        for case in corpus.get("cases").map(Json::as_array).unwrap_or_default() {
            let snapshot: Value = serde_json::from_str(&case.get("snapshot").expect("snapshot").compact()).expect("snapshot");
            assert_eq!(fact(&snapshot).compact(), case.get("expected").expect("expected").compact());
        }
    }
}
