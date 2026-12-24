//! 🧪️ The applied annotation and construction plane vectors replayed through the production `CadMutation`: the committed
//! diff and after-snapshot of the independent reference, and the inverse law.

use crate::CadMutation;
use protocol::{ColdMutation, Mutation};
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_framework_test_fixtures::fixture_path;
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

const VECTORS: [&str; 5] = [
    "🗒️create-annotation/🌱️appends",
    "🖍️replace-annotation/✏️relabels",
    "🚮delete-annotation/🚮️removes-first",
    "🛬create-construction-plane/🌱️appends",
    "🛫delete-construction-plane/🛫️removes",
];

/// ▶️ Each mutation emits exactly the committed diff, lands on the committed after-snapshot and inverts back.
#[semio_framework_async_macros::async_test]
async fn applied_annotation_and_plane_vectors_match_the_reference() {
    for vector in VECTORS {
        let directory = fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations").join(vector);
        let read = |name: &str| std::fs::read_to_string(directory.join(name)).unwrap_or_else(|error| panic!("{vector}/{name}: {error}"));
        let before: CadSnapshot = from_json_str(&read("📸️snapshot/⬅️before/🔣️.json"), JsonMemberPolicy::Reject).expect("before decodes");
        let after: CadSnapshot = from_json_str(&read("📸️snapshot/➡️after/🔣️.json"), JsonMemberPolicy::Reject).expect("after decodes");
        let mutation: CadMutation = from_json_str(&read("🦠️mutation/🔣️.json"), JsonMemberPolicy::Reject).expect("mutation decodes");
        let outcome = mutation.diff(&before);
        assert!(outcome.messages().is_empty(), "{vector}: {:?}", outcome.messages());
        let produced: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(outcome.diff())).expect("diff encodes");
        assert_eq!(produced, serde_json::from_str::<serde_json::Value>(&read("🔺️diff/🔣️.json")).expect("committed diff"), "{vector}: diff");
        let applied = protocol::apply_diff_cold(outcome.diff(), &before).expect("applies");
        assert_eq!(applied, after, "{vector}: after");
        let mut restored = applied;
        for step in mutation.inverse(&before).expect("inverse") {
            restored = protocol::apply_diff_cold(step.diff(&restored).diff(), &restored).expect("inverse applies");
        }
        assert_eq!(restored, before, "{vector}: inverse");
    }
}
