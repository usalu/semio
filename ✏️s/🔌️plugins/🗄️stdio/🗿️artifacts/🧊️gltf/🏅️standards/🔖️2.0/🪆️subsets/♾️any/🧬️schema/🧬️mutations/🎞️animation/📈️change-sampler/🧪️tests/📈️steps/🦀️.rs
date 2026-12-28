//! 📈️ `change-animation-sampler` implementation case `📈️steps`: the committed fixture bundle
//! `♾️any/🧫️fixtures/🧬️mutations/🎞️animation/📈️change-sampler/📈️steps/` holds every corpus law.
use crate::standards::v2_0::subsets::any::schema::mutations::change_animation_sampler::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;

#[test]
fn committed_case_holds_the_corpus_law() {
    assert_eq!(<ChangeAnimationSamplerMutation as protocol::MutationKind<GltfSnapshot, crate::standards::v2_0::subsets::any::schema::mutations::GltfMutation>>::SEMANTICS.kind, "change-animation-sampler");
    crate::standards::v2_0::subsets::any::schema::mutations::fixture_corpus_tests::assert_case("🎞️animation/📈️change-sampler/📈️steps");
}
