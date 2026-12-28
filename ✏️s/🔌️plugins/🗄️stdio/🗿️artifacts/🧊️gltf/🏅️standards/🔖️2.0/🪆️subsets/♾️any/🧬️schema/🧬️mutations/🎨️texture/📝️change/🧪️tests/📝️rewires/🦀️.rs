//! 📝️ `change-texture` implementation case `📝️rewires`: the committed fixture bundle
//! `♾️any/🧫️fixtures/🧬️mutations/🎨️texture/📝️change/📝️rewires/` holds every corpus law.
use crate::standards::v2_0::subsets::any::schema::mutations::change_texture::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;

#[test]
fn committed_case_holds_the_corpus_law() {
    assert_eq!(<ChangeTextureMutation as protocol::MutationKind<GltfSnapshot, crate::standards::v2_0::subsets::any::schema::mutations::GltfMutation>>::SEMANTICS.kind, "change-texture");
    crate::standards::v2_0::subsets::any::schema::mutations::fixture_corpus_tests::assert_case("🎨️texture/📝️change/📝️rewires");
}
