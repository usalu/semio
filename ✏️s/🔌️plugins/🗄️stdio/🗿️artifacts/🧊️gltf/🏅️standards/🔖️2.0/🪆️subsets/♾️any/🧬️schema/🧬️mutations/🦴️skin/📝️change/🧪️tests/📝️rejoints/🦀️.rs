//! 📝️ `change-skin` implementation case `📝️rejoints`: the committed fixture bundle
//! `♾️any/🧫️fixtures/🧬️mutations/🦴️skin/📝️change/📝️rejoints/` holds every corpus law.
use crate::standards::v2_0::subsets::any::schema::mutations::change_skin::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;

#[test]
fn committed_case_holds_the_corpus_law() {
    assert_eq!(<ChangeSkinMutation as protocol::MutationKind<GltfSnapshot, crate::standards::v2_0::subsets::any::schema::mutations::GltfMutation>>::SEMANTICS.kind, "change-skin");
    crate::standards::v2_0::subsets::any::schema::mutations::fixture_corpus_tests::assert_case("🦴️skin/📝️change/📝️rejoints");
}
