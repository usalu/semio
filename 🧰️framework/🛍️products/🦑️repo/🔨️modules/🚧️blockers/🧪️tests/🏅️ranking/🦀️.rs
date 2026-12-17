//! 🦀️ Rust side of the ranking case. Applies the ranking script and projects every list query.

use semio_framework_repo_blockers as blockers;
use blockers::serde_json::json;
use semio_repo_test_host::{Adapter, Context, Outcome};

#[path = "../🧰️support/🖥️host/🦀️.rs"]
mod host;
use host::{all_rows, project, queried, run_scenario};

//#region 🔖️Scenarios
fn list_is_ranked(ctx: &Context) -> Result<Outcome, String> {
    let (found, results, reader, now) = run_scenario(ctx, "ranking")?;
    Ok(Outcome::projection(project(&json!({"steps": results, "rows": all_rows(&reader, now)?, "queries": queried(&found, &reader, now)?}))))
}
//#endregion 🔖️Scenarios

//#region 🔖️Registration
/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    Adapter::new("rust").subject("list-is-ranked", list_is_ranked)
}
//#endregion 🔖️Registration
