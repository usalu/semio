//! ✂️ `remove-buffer-bytes` implementation case `✂️removes`: the committed fixture bundle
//! `♾️any/🧫️fixtures/🧬️mutations/💿️buffer/✂️remove-bytes/✂️removes/` holds every corpus law.
use crate::standards::v2_0::subsets::any::schema::mutations::remove_buffer_bytes::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;

#[test]
fn committed_case_holds_the_corpus_law() {
    assert_eq!(<RemoveBufferBytesMutation as protocol::MutationKind<GltfSnapshot, crate::standards::v2_0::subsets::any::schema::mutations::GltfMutation>>::SEMANTICS.kind, "remove-buffer-bytes");
    crate::standards::v2_0::subsets::any::schema::mutations::fixture_corpus_tests::assert_case("💿️buffer/✂️remove-bytes/✂️removes");
}
