//! 🏷️ `change-buffer-view-name` implementation case `🏷️renames`: the committed fixture bundle
//! `♾️any/🧫️fixtures/🧬️mutations/🪟️buffer-view/🏷️rename/🏷️renames/` holds every corpus law.
use crate::standards::v2_0::subsets::any::schema::mutations::change_buffer_view_name::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;

#[test]
fn committed_case_holds_the_corpus_law() {
    assert_eq!(<ChangeBufferViewNameMutation as protocol::MutationKind<GltfSnapshot, crate::standards::v2_0::subsets::any::schema::mutations::GltfMutation>>::SEMANTICS.kind, "change-buffer-view-name");
    crate::standards::v2_0::subsets::any::schema::mutations::fixture_corpus_tests::assert_case("🪟️buffer-view/🏷️rename/🏷️renames");
}
