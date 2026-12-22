//! 🧪️ The picked capability is judged against the stock of the document.

use super::process3d_preview;
use semio_s_artifact_process_process3d_model::snapshot::{WorkingSolid, WorkshopMachine};
use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;

const CASES: &str = include_str!("../../🧫️fixtures/🔣️.json");

#[test]
fn the_verdict_follows_the_stock() {
    let fixture: serde_json::Value = serde_json::from_str(CASES).expect("json");
    let machine = semio_framework_pack_json::from_json_str::<WorkshopMachine>(&fixture["machine"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("machine");
    for case in fixture["cases"].as_array().expect("cases") {
        let size = |key: &str| case["stock"][key].as_f64().expect("size");
        let mut snapshot = Process3dSnapshot::default();
        snapshot.workshop.machines = vec![machine.clone()];
        snapshot.stock_payload.solid = WorkingSolid::Box { width: size("width"), depth: size("depth"), height: size("height") };
        let preview = process3d_preview(&snapshot, "m", "cap", None).expect("capability");
        assert_eq!(preview.state, case["state"].as_str().expect("state"), "{case}");
        assert_eq!(preview.outcomes[0].passed, case["passed"].as_bool().expect("passed"), "{case}");
    }
    assert!(process3d_preview(&Process3dSnapshot::default(), "m", "cap", None).is_none());
}
