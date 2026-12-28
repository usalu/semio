//! 🛤️ `change-animation-channel` implementation case `🛤️retargets`: the committed fixture bundle
//! `♾️any/🧫️fixtures/🧬️mutations/🎞️animation/🛤️change-channel/🛤️retargets/` holds every corpus law.
use crate::standards::v2_0::subsets::any::schema::mutations::change_animation_channel::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;

#[test]
fn committed_case_holds_the_corpus_law() {
    assert_eq!(<ChangeAnimationChannelMutation as protocol::MutationKind<GltfSnapshot, crate::standards::v2_0::subsets::any::schema::mutations::GltfMutation>>::SEMANTICS.kind, "change-animation-channel");
    crate::standards::v2_0::subsets::any::schema::mutations::fixture_corpus_tests::assert_case("🎞️animation/🛤️change-channel/🛤️retargets");
}
