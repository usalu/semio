//! 🦀️ Rust side of the replay validation case. Applies the replay script, whose hand-appended lines are partly invalid, and projects every step answer, the rows and the warnings the replay raised.

use semio_framework_repo_blockers as blockers;
use blockers::serde_json::json;
use semio_repo_test_host::{Adapter, Context, Outcome};

#[path = "../🧰️support/🖥️host/🦀️.rs"]
mod host;
use host::steps::located;
use host::{all_rows, project, run_scenario};

//#region 🔖️Scenarios
fn invalid_lines_become_warnings(ctx: &Context) -> Result<Outcome, String> {
    let (_, results, reader, now) = run_scenario(ctx, "replay")?;
    let warnings = reader.warnings(&blockers::Uninterrupted).map_err(|error| error.to_string())?;
    Ok(Outcome::projection(project(&json!({"steps": results, "rows": all_rows(&reader, now)?, "warnings": located(&warnings)}))))
}
//#endregion 🔖️Scenarios

//#region 🔖️Registration
/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    Adapter::new("rust").subject("invalid-lines-become-warnings", invalid_lines_become_warnings)
}
//#endregion 🔖️Registration
