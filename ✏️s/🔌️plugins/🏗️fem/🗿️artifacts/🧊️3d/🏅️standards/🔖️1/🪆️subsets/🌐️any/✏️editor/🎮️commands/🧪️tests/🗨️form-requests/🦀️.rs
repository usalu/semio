//! 🧪️ Every form request of the fem 3d editor opens its dialog with the fixture's prefill over the bundled demo, or refuses with its coded notice, and never edits.

use semio_plugin::kernel::Effect;
use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, NoConfig};
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dPlayApp;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::default_fem3d_snapshot;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotRetiring;

#[test]
fn form_requests_match_the_shared_fixture_3d() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🗨️form-requests/🔣️.json")).expect("form request fixture");
    let snapshot = Fem3dSnapshotRetiring::new(default_fem3d_snapshot().expect("the bundled demo fixture parses"));
    let history = semio_plugin::HistoryView::empty();
    let config = NoConfig::default();
    for case in fixture["cases"].as_array().expect("cases") {
        let action = case["action"].as_str().expect("action");
        let mut args = Some(semio_framework_pack_json::from_json_str(&case["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("args"));
        let command = <Fem3dPlayApp as ArtifactEditor>::command_from_action(action, &mut args, &mut None).unwrap_or_else(|fault| panic!("{action} resolves: {fault:?}"));
        let result = command.dispatch(&ArtifactView::new(&snapshot, &history), &ConfigView { snapshot: &config, window: None });
        if let Some(code) = case["refusal"].as_str() {
            assert_eq!(result.err().expect("refuses").code.as_str(), code, "{action}");
            continue;
        }
        let emit = result.unwrap_or_else(|fault| panic!("{action} opens its form: {fault:?}"));
        assert!(emit.artifact_mutations.is_empty(), "{action} edits nothing");
        let [Effect::OpenDialog { dialog_id, args: Some(prefill), .. }] = emit.effects.as_slice() else { panic!("{action} opens exactly one prefilled dialog") };
        assert_eq!(dialog_id.as_str(), case["dialog"].as_str().expect("dialog"), "{action}");
        let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(prefill)).expect("prefill JSON");
        assert_eq!(actual, case["prefill"], "{action}");
    }
}
