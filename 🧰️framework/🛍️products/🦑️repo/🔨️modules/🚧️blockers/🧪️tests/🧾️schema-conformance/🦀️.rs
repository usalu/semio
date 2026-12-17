//! 🦀️ Rust side of the schema conformance case. Replays the events every scenario wrote and projects them with the rows and the payload acceptance of the schema cases.

use semio_framework_repo_blockers as blockers;
use blockers::serde_json::{json, Map};
use semio_repo_test_host::{Adapter, Context, Outcome};

#[path = "../🧰️support/🖥️host/🦀️.rs"]
mod host;
use host::{all_rows, fixture, project, run_scenario};

//#region 🔖️Scenarios
fn events_and_rows_conform(ctx: &Context) -> Result<Outcome, String> {
    let mut scenarios = Vec::new();
    for id in ["dedupe", "ranking", "lifecycle", "replay"] {
        let (_, _, reader, now) = run_scenario(ctx, id)?;
        let mut events = Map::new();
        for record in reader.events(&blockers::Uninterrupted).map_err(|error| error.to_string())? {
            events.entry(record.origin.clone()).or_insert_with(|| json!([])).as_array_mut().ok_or("events")?.push(json!({"sequence": record.sequence, "kind": record.kind, "data": record.data}));
        }
        scenarios.push(json!({"id": id, "events": events, "rows": all_rows(&reader, now)?}));
    }
    Ok(Outcome::projection(project(&json!({"scenarios": scenarios}))))
}

fn payload_cases_are_judged_alike(ctx: &Context) -> Result<Outcome, String> {
    let cases = fixture(ctx, "shared://📥️scenarios.json")?["schemaCases"].as_array().cloned().ok_or("no cases")?;
    let judged: Vec<_> = cases.iter().map(|case| {
        let kind = match case["def"].as_str().unwrap_or_default() {
            "ReportPayload" => "blocker.report",
            "ConfirmPayload" => "blocker.confirm",
            "TriagePayload" => "blocker.triage",
            _ => "blocker.resolve",
        };
        json!({"def": case["def"], "accepted": blockers::decode(kind, &case["value"]).is_ok()})
    }).collect();
    Ok(Outcome::projection(project(&json!({"cases": judged}))))
}
//#endregion 🔖️Scenarios

//#region 🔖️Registration
/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    Adapter::new("rust")
        .subject("events-and-rows-conform", events_and_rows_conform)
        .subject("payload-cases-are-judged-alike", payload_cases_are_judged_alike)
}
//#endregion 🔖️Registration
