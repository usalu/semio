//! 📈️ A large import into a filled map stays one edit and pays per imported feature, not per feature times map.

use semio_framework_value::ErasedSnapshotRetirement as _;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::transfer::import_operations;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::gis_map_parent_one_item_preparation_factory;
use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::io::text::snapshot::empty_gis_map_snapshot;
use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use semio_s_artifact_gis_gismap_gis2d::{GisMapSnapshot, MapFeature, GIS_MAP_SCHEMA};
use store::os_store::one_item::ArtifactStoreOneItemGrant;
use store::os_store::one_item_publication::ArtifactStoreOneItemAdvance;

const TURN_BOUND_PER_FEATURE: usize = 256;

#[semio_framework_async_macros::async_test]
async fn a_large_import_retires_each_intermediate_read_in_constant_turns() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️cases.json")).expect("cases");
    let count = |key: &str| cases[key].as_u64().expect("count") as usize;
    let (existing, imported, bound) = (count("existingFeatures"), count("importedFeatures"), count("maximumReturnedReadTurnsPerImport"));
    let positions = (0..existing)
        .map(|index| MapFeature { id: format!("existing-{index}"), data: semio_framework_value::DslValue::from(&serde_json::json!({ "id": format!("existing-{index}"), "lon": 5.57, "lat": 50.6 })) })
        .collect();
    let snapshot = GisMapSnapshot { positions, ..empty_gis_map_snapshot() };
    let rows = (0..imported).map(|index| format!("stop {index},50.6,5.57\n")).collect::<String>();
    let mutations: Vec<GisMapMutation> = import_operations(&snapshot, "stops.csv", &format!("name,lat,lon\n{rows}")).expect("import");
    assert_eq!(mutations.len(), imported);

    let envelope = store::os_store::document_materialize::create_document_envelope(GIS_MAP_SCHEMA, "gis-map-import-scale", snapshot, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("store opens");
    let owners = store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<GisMapSnapshot, GisMapMutation>().expect("funded owners");
    if let Err((error, _owners)) = store.install_document_store_owners_exact(owners) {
        panic!("GIS store refused its owner catalog: {error}");
    }
    let factory = gis_map_parent_one_item_preparation_factory();
    let mut publication = store
        .begin_apply_batch(semio_framework_job::OperationId(992), store.generation_now(), store.content_revision_now(), "gis-map-import-scale".into(), mutations, store::os_store::store_schema::HistoryLane::Document, Some(&factory), None)
        .expect("batch admits");
    let close = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 8 << 20, maximum_release_bytes: 8 << 20, maximum_depth: 64 };
    let mut receiving = semio_os_store_testing_prelude::FixtureStoreReceiving::new(close);
    let grant = ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 16_384, maximum_capacity_bytes: 8 << 20, maximum_release_bytes: 8 << 20, maximum_depth: 4096 };
    let (mut published, mut read_turns) = (false, 0usize);
    for _ in 0..imported * TURN_BOUND_PER_FEATURE {
        let advance = receiving.receive_with_work(|control| store.advance_apply_batch(&mut publication, close.maximum_copy_bytes, grant, control)).expect("publication turn");
        while store.returned_snapshot_read_count() > 0 {
            let (owner, _) = semio_framework_value::testing::fx(close, |effect| store.take_returned_snapshot_read_retirement(effect)).expect("returned read admits");
            read_turns += 1;
            let Some(mut owner) = owner else { continue };
            while !owner.terminal_is_empty() {
                let _ = semio_framework_value::testing::fx(close, |effect| semio_framework_value::close_owner(&mut *owner, close.maximum_copy_bytes, effect));
                read_turns += 1;
                assert!(read_turns <= imported * bound, "returned reads walk whole intermediate documents: {read_turns} turns");
            }
        }
        match advance {
            ArtifactStoreOneItemAdvance::Published(..) => {
                published = true;
                break;
            }
            ArtifactStoreOneItemAdvance::PreparationRefused => panic!("batch refused: {:?}", publication.fault()),
            _ => {}
        }
    }
    assert!(published, "the import publishes within {TURN_BOUND_PER_FEATURE} turns per feature");
    assert_eq!(store.snapshot_ref().positions.len(), existing + imported);
    assert_eq!(store.applied_edit_ids().len(), 1, "one import is one undo step");
    assert!(publication.acknowledge());
    for _ in 0..imported * TURN_BOUND_PER_FEATURE {
        if publication.terminal_is_empty() {
            break;
        }
        let _ = semio_framework_value::AuthoringWallet::new(close, 4096).run(close, 4096, |effect| publication.close_step(effect)).expect("close wallet");
    }
    assert!(publication.terminal_is_empty());
    drop(publication);
    semio_os_store_testing_doubles::close_test_store(&mut store);
}
