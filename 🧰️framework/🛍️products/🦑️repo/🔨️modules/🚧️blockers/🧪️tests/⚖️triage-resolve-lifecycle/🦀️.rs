//! 🦀️ Rust side of the lifecycle case. Applies the lifecycle script and projects every outcome and refusal.

use semio_framework_repo_blockers as blockers;
use blockers::serde_json::json;
use semio_repo_test_host::{Adapter, Context, Outcome};

#[path = "../🧰️support/🖥️host/🦀️.rs"]
mod host;
use host::{project, queried, run_scenario};

//#region 🔖️Scenarios
fn lifecycle_outcomes(ctx: &Context) -> Result<Outcome, String> {
    let (found, results, reader, now) = run_scenario(ctx, "lifecycle")?;
    Ok(Outcome::projection(project(&json!({"steps": results, "queries": queried(&found, &reader, now)?}))))
}
//#endregion 🔖️Scenarios

//#region 🔖️Registration
/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    Adapter::new("rust").subject("lifecycle-outcomes", lifecycle_outcomes)
}
//#endregion 🔖️Registration
