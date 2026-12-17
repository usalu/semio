//! 🧪️ The registered projection route agrees with the portable exact-contract corpus.
use semio_plugin_decl_app::tool_contract::{admits_projection_capture_route, ArtifactToolPublicationLane};

#[test]
fn projection_route_requires_the_exact_schema_limits_and_lane() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../📜️declaration/👷️job/projection-route.json")).unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let route = &row["route"];
        let lane = match route["lane"].as_str().unwrap() { "HostOnly" => ArtifactToolPublicationLane::HostOnly, _ => ArtifactToolPublicationLane::Artifact };
        let contract = semio_framework::ToolExecutionContract::resumable(route["rawBytes"].as_u64().unwrap() as usize, route["decodedItems"].as_u64().unwrap() as usize, route["workPerStep"].as_u64().unwrap(), route["outputBytes"].as_u64().unwrap() as usize, 7_500, 1, 1);
        let accepted = admits_projection_capture_route(route["toolId"].as_str().unwrap(), route["schemaId"].as_str().unwrap(), contract, &[lane]);
        assert_eq!(accepted, row["accepted"].as_bool().unwrap(), "{}", row["name"]);
    }
}
