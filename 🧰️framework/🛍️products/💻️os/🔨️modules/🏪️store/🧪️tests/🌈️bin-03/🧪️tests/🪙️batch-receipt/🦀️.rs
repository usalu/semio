//! 🪙️ The real batch publication reports each preparation child's physical receipt.
use std::sync::Arc;
use semio_os_store_testing_prelude::*;
use semio_os_store_testing_fixtures::*;
use semio_os_store_testing_doubles::*;
use semio_os_store_testing_doubles::store::ArtifactStore;
use semio_os_store_testing_fixtures::demo::{DemoMutation,SetN};
use semio_framework_value::testing::physical_test_close_grant;

#[semio_framework_async_macros::async_test]
async fn artifact_store_batch_reports_the_exact_single_preparation_child_receipt() {
    let mut receiving=FixtureStoreReceiving::new(physical_test_close_grant());
    let mut store=ArtifactStore::bare(create_document_envelope::<DemoSnapshot,DemoMutation>("demo/v1","single-child-receipt",DemoSnapshot{n:Some(0)},None,&semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)).await;
    store.install_document_store_owners_exact(demo_closable_store_owners()).unwrap_or_else(|(error,_)|panic!("funded owners: {error}"));
    let factory:Arc<dyn ArtifactStoreOneItemPreparationFactory<DemoSnapshot,DemoMutation>>=Arc::new(DemoOneItemPreparationFactory::admissible());
    let mut publication=store.begin_apply_batch(semio_framework_job::OperationId(405),store.generation_now(),store.content_revision_now(),"receipt-law".into(),vec![DemoMutation::SetN(SetN{n:13})],HistoryLane::Document,Some(&factory),None).expect("bounded publication");
    let grant=batch_turn_grant();
    let mut observed=false;
    for _ in 0..1_048_576 {
        let child=publication.preparation.is_some()&&!publication.item_closing;
        let (step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||receiving.receive_with_work(|native|store.advance_apply_batch(&mut publication,4096,grant,native)));
        if child { if let ArtifactStoreOneItemAdvance::PreparationProgress(_,receipt)=step.expect("child preparation") {assert!(receipt.fits(grant.retained_grant()));assert_eq!((receipt.retained_capacity_bytes,receipt.released_bytes),(heap.requested_bytes,heap.released_bytes));if receipt.retained_capacity_bytes!=0||receipt.released_bytes!=0{observed=true;break;}} }
    }
    assert!(observed,"one real preparation child reports its physical allocation or release");
    assert!(store.cancel_apply_batch(&mut publication));
    close_durable_publication(&mut publication);
    close_demo_artifact_store(&mut store);
}

