use semio_s_artifact_bim_model_bim::editor::bim::fixture::room;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_commands::editor::bim::commands::wall_joins::{DetachWalls, JoinWalls, UnjoinWalls, WallAction};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation;

const CASES: &str = include_str!("../../🧫️fixtures/🔣️.json");

#[semio_framework_async_macros::async_test]
async fn the_wall_join_commands_write_only_what_changes() {
    let fixture: serde_json::Value = serde_json::from_str(CASES).expect("the fixture is JSON");
    let ids = vec!["w-south".to_string()];
    let ctx = BimDispatchCtx::default();
    let mut model = room();
    for step in fixture["steps"].as_array().expect("steps") {
        let found = match step["command"].as_str().expect("command") {
            "join" => JoinWalls { ids: ids.clone() }.run(&model, &ctx),
            "unjoin" => UnjoinWalls { ids: ids.clone() }.run(&model, &ctx),
            _ => DetachWalls { ids: ids.clone() }.run(&model, &ctx),
        };
        assert_eq!(found.as_ref().ok().map(|rows| rows.len() as u64), step["writes"].as_u64(), "{step}");
        for mutation in found.unwrap_or_default() {
            model = apply_model_mutation(&model, &mutation).expect("a join applies");
        }
    }
}
