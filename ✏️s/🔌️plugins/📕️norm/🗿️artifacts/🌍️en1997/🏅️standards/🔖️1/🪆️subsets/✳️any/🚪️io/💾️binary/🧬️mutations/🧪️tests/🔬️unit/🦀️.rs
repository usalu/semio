use crate::binary::*;
use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_s_artifact_norm_en1997_mut_design::change_annex;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
use semio_s_artifact_norm_en1997_mut_design::DesignMutation;

fn sample_mutation() -> En1997Mutation {
    En1997Mutation::Design(DesignMutation::ChangeAnnex(change_annex::ChangeAnnex { new_annex: AnnexChoice::De }))
}

#[semio_framework_async_macros::async_test]
async fn op_binary_round_trips_and_agrees_with_text() {
    let mutation = sample_mutation();
    semio_os_store_test_support::assert_op_text_binary_equivalence(&mutation);
    let bytes = encode_op(&mutation).expect("encode");
    assert_eq!(decode_op(&bytes).expect("decode"), mutation);
}

#[semio_framework_async_macros::async_test]
async fn document_text_round_trips_through_store() {
    let envelope = store::os_store::document_materialize::create_document_envelope("norm.en1997/v1", "en1997", En1997Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = semio_os_store_test_support::plain_test_store(envelope).await;
    store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![sample_mutation()], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    semio_os_store_test_support::assert_document_text_round_trip(&store).await;
    semio_os_store_test_support::assert_document_pack_round_trip(&store).await;
    semio_os_store_test_support::close_plain_test_store(&mut store);
}

#[semio_framework_async_macros::async_test]
async fn precaution_evidence_round_trips_binary_and_text() {
    use semio_s_artifact_norm_en1997_mut_load_case::{LoadCaseMutation, change_load_case_precautions::ChangeLoadCasePrecautions};
    let mutation = En1997Mutation::LoadCase(LoadCaseMutation::ChangeLoadCasePrecautions(ChangeLoadCasePrecautions { footing_id: "f1".into(), id: "lc1".into(), reference: None, assessment: Some("reviewed".into()), conclusion: Some(semio_s_artifact_norm_en1997_model::PrecautionConclusion::Adequate) }));
    semio_os_store_test_support::assert_op_text_binary_equivalence(&mutation);
    assert_eq!(decode_op(&encode_op(&mutation).expect("encode")).expect("decode"), mutation);
}
