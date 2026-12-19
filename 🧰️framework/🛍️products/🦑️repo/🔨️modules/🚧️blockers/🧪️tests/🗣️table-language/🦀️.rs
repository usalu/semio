//! 🦀️ Rust side of the table language case. Renders every query of the table script in its language.

use semio_framework_repo_blockers as blockers;
use blockers::serde_json::{json, Value};
use semio_repo_test_host::{Adapter, Context, Outcome};

#[path = "../🧰️support/🖥️host/🦀️.rs"]
mod host;
use host::steps::list_query;
use host::{fixture, project, run_scenario};

//#region 🔖️Scenarios
fn table_has_one_header_in_one_language(ctx: &Context) -> Result<Outcome, String> {
    let (_, _, reader, now) = run_scenario(ctx, "ranking")?;
    let tables = fixture(ctx, "shared://📥️scenarios.json")?["tables"].as_array().ok_or("no tables")?.iter().map(|item| {
        let rows = reader.list(&list_query(&item["query"]), now, &blockers::Uninterrupted).map_err(|error| error.to_string())?.blockers;
        Ok(blockers::table(&rows, item["language"].as_str().unwrap_or_default()).map_or_else(|| json!({"refused": true}), |lines| json!({"lines": lines})))
    }).collect::<Result<Vec<Value>, String>>()?;
    Ok(Outcome::projection(project(&json!({"tables": tables}))))
}
//#endregion 🔖️Scenarios

//#region 🔖️Registration
/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    Adapter::new("rust").subject("table-has-one-header-in-one-language", table_has_one_header_in_one_language)
}
//#endregion 🔖️Registration
