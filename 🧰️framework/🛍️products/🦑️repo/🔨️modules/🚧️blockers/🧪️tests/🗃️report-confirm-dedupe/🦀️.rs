//! 🦀️ Rust side of the report dedupe case. Applies the dedupe script through the blockers API and projects the fingerprints, the similarities and every step outcome.

use semio_framework_repo_blockers as blockers;
use blockers::serde_json::{json, Value};
use semio_repo_test_host::{Adapter, Context, Outcome};

#[path = "../🧰️support/🖥️host/🦀️.rs"]
mod host;
use host::{fixture, project, queried, run_scenario};

//#region 🔖️Scenarios
fn fingerprints_are_normalized_sha256(ctx: &Context) -> Result<Outcome, String> {
    let vectors = fixture(ctx, "shared://📥️scenarios.json")?;
    let prints: Vec<Value> = vectors["fingerprints"].as_array().ok_or("no fingerprints")?.iter().map(|item| {
        let (area, summary) = (item["area"].as_str().unwrap_or_default(), item["summary"].as_str().unwrap_or_default());
        json!({"normalizedArea": blockers::normalize(area), "normalizedSummary": blockers::normalize(summary), "tokens": blockers::tokens(summary), "fingerprint": blockers::fingerprint(item["category"].as_str().unwrap_or_default(), area.trim(), summary)})
    }).collect();
    let similarity: Vec<Value> = vectors["similarity"].as_array().ok_or("no pairs")?.iter().map(|pair| json!({"jaccard": blockers::jaccard(&blockers::tokens(pair[0].as_str().unwrap_or_default()), &blockers::tokens(pair[1].as_str().unwrap_or_default()))})).collect();
    Ok(Outcome::projection(project(&json!({"fingerprints": prints, "similarity": similarity}))))
}

fn report_confirms_or_creates(ctx: &Context) -> Result<Outcome, String> {
    let (found, results, reader, now) = run_scenario(ctx, "dedupe")?;
    Ok(Outcome::projection(project(&json!({"steps": results, "queries": queried(&found, &reader, now)?}))))
}
//#endregion 🔖️Scenarios

//#region 🔖️Registration
/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    Adapter::new("rust")
        .subject("fingerprints-are-normalized-sha256", fingerprints_are_normalized_sha256)
        .subject("report-confirms-or-creates", report_confirms_or_creates)
}
//#endregion 🔖️Registration
