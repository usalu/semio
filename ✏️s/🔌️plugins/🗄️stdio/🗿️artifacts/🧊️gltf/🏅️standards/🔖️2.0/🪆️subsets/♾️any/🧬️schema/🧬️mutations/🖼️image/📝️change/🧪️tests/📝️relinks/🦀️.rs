//! 📝️ `change-image` implementation case `📝️relinks`: the committed fixture bundle
//! `♾️any/🧫️fixtures/🧬️mutations/🖼️image/📝️change/📝️relinks/` holds every corpus law.
use crate::standards::v2_0::subsets::any::schema::mutations::change_image::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;

#[test]
fn committed_case_holds_the_corpus_law() {
    assert_eq!(<ChangeImageMutation as protocol::MutationKind<GltfSnapshot, crate::standards::v2_0::subsets::any::schema::mutations::GltfMutation>>::SEMANTICS.kind, "change-image");
    crate::standards::v2_0::subsets::any::schema::mutations::fixture_corpus_tests::assert_case("🖼️image/📝️change/📝️relinks");
}
