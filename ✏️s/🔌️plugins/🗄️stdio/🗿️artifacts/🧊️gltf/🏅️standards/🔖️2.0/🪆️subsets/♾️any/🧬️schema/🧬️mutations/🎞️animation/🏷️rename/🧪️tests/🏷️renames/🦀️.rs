//! 🏷️ `change-animation-name` implementation case `🏷️renames`: the committed fixture bundle
//! `♾️any/🧫️fixtures/🧬️mutations/🎞️animation/🏷️rename/🏷️renames/` holds every corpus law.
use crate::standards::v2_0::subsets::any::schema::mutations::change_animation_name::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;

#[test]
fn committed_case_holds_the_corpus_law() {
    assert_eq!(<ChangeAnimationNameMutation as protocol::MutationKind<GltfSnapshot, crate::standards::v2_0::subsets::any::schema::mutations::GltfMutation>>::SEMANTICS.kind, "change-animation-name");
    crate::standards::v2_0::subsets::any::schema::mutations::fixture_corpus_tests::assert_case("🎞️animation/🏷️rename/🏷️renames");
}
