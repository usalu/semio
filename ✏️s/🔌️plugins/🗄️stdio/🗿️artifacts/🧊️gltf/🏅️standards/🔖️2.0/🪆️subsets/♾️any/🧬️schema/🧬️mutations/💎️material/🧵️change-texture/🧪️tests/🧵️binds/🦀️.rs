//! 🧵️ `change-material-texture` implementation case `🧵️binds`: the committed fixture bundle
//! `♾️any/🧫️fixtures/🧬️mutations/💎️material/🧵️change-texture/🧵️binds/` holds every corpus law.
use crate::standards::v2_0::subsets::any::schema::mutations::change_material_texture::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;

#[test]
fn committed_case_holds_the_corpus_law() {
    assert_eq!(<ChangeMaterialTextureMutation as protocol::MutationKind<GltfSnapshot, crate::standards::v2_0::subsets::any::schema::mutations::GltfMutation>>::SEMANTICS.kind, "change-material-texture");
    crate::standards::v2_0::subsets::any::schema::mutations::fixture_corpus_tests::assert_case("💎️material/🧵️change-texture/🧵️binds");
}
