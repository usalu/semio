use crate::binary::*;
use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_s_artifact_norm_en1996_mut_project::change_annex;
use semio_s_artifact_norm_en1996_mut_walls::{change_wall_height, remove_wall};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;

fn sample_mutation() -> En1996Mutation {
    En1996Mutation::ChangeAnnex(change_annex::ChangeAnnex { new_annex: AnnexChoice::En })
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
    let envelope = store::os_store::document_materialize::create_document_envelope("norm.en1996/v1", "en1996", En1996Snapshot::compliant_clay_wall(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = semio_os_store_test_support::plain_test_store(envelope).await;
    store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![sample_mutation()], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    semio_os_store_test_support::assert_document_text_round_trip(&store).await;
    semio_os_store_test_support::assert_document_pack_round_trip(&store).await;
    semio_os_store_test_support::close_plain_test_store(&mut store);
}

/// ↩️ Undo withdraws an edit from the log and folds the document without it, so an old value outside its bound comes back although no new edit may enter one.
#[semio_framework_async_macros::async_test]
async fn undo_restores_an_old_value_outside_its_bound() {
    use store::os_store::store_schema::ArtifactCommand;
    let mut old = En1996Snapshot::compliant_clay_wall();
    old.walls[0].height_m = -2.75;
    let id = old.walls[0].id.clone();
    let height = |new_height_m| En1996Mutation::ChangeWallHeight(change_wall_height::ChangeWallHeight { id: id.clone(), new_height_m });
    for repair in [height(2.75), En1996Mutation::RemoveWall(remove_wall::RemoveWall { id: id.clone() })] {
        let envelope = store::os_store::document_materialize::create_document_envelope("norm.en1996/v1", "en1996", old.clone(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
        let mut store = semio_os_store_test_support::plain_test_store(envelope).await;
        let refused = store.dispatch(ArtifactCommand::Apply { mutations: vec![height(-1.0)], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        assert!(refused.is_err(), "a new edit keeps the bound");
        assert_eq!(store.snapshot_ref(), &old);
        store.dispatch(ArtifactCommand::Apply { mutations: vec![repair], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("repair");
        let repaired = store.snapshot_ref().clone();
        assert_ne!(repaired, old);
        for (command, expected) in [(ArtifactCommand::Undo, &old), (ArtifactCommand::Redo, &repaired), (ArtifactCommand::Undo, &old)] {
            store.dispatch(command, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("history step");
            assert_eq!(store.snapshot_ref(), expected);
        }
        semio_os_store_test_support::close_plain_test_store(&mut store);
    }
}
