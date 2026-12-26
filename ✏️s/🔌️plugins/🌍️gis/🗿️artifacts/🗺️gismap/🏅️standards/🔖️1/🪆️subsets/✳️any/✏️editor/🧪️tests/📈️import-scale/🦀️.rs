//! 📈️ A large import into a filled map stays one edit and retires each intermediate read in turns that do not grow with the map.

use semio_framework_value::ErasedSnapshotRetirement as _;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::transfer::import_operations;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::gis_map_parent_one_item_preparation_factory;
use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::io::text::snapshot::empty_gis_map_snapshot;
use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use semio_s_artifact_gis_gismap_gis2d::{GisMapSnapshot, MapFeature, GIS_MAP_SCHEMA};
use store::os_store::one_item::ArtifactStoreOneItemGrant;
use store::os_store::one_item_publication::ArtifactStoreOneItemAdvance;

const TURN_BOUND_PER_FEATURE: usize = 256;

/// ♻️ Closes one returned read as the store's own driver does, each turn funded by the owner's quote and settled by one
/// wallet, and answers the turns it took.
fn close_returned_read(owner: &mut dyn semio_framework_value::ErasedSnapshotRetirement) -> usize {
    for turns in 0..PATIENCE_TURNS {
        if owner.terminal_is_empty() {
            return turns;
        }
        let copy = owner.next_copy_byte_demand().expect("copy quote").max(store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES);
        let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: owner.next_capacity_byte_demand(copy).expect("capacity quote"), maximum_release_bytes: owner.next_release_byte_demand().expect("release quote"), maximum_depth: owner.next_depth_demand().expect("depth quote").max(1) };
        let mut wallet = semio_framework_value::AuthoringWallet::new(grant, 1 << 16);
        let Some((turn, _)) = wallet.run_settled(grant, 1 << 16, |effect| semio_framework_value::close_owner(&mut *owner, copy, effect)).expect("settled turn") else { continue };
        turn.result.map_err(semio_framework_value::OriginalRetirementFailure::into_value_error).expect("returned read closes");
    }
    panic!("a returned read is still open after {PATIENCE_TURNS} turns");
}

/// 📏️ Turns one loop may spend without finishing before it counts as stuck.
const PATIENCE_TURNS: usize = 1_000_000;

#[semio_framework_async_macros::async_test]
async fn a_large_import_retires_each_intermediate_read_in_constant_turns() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️cases.json")).expect("cases");
    let count = |value: &serde_json::Value| value.as_u64().expect("count") as usize;
    let bound = count(&cases["maximumTurnsPerReturnedRead"]);
    let mut measured = Vec::new();
    for case in cases["documents"].as_array().expect("documents") {
        let (existing, imported) = (count(&case["existing"]), count(&case["imported"]));
        let (reads, turns, most) = import_and_count_returned_reads(existing, imported).await;
        eprintln!("[returned reads] features={} reads={reads} turns={turns} most per read={most}", existing + imported);
        measured.push(most);
    }
    assert!(measured.iter().all(|most| *most <= bound), "the turns of one returned read grow with the document: {measured:?}");
}

/// 📥️ Imports `imported` features into a map of `existing` and answers the returned reads, their turns and the turns of the
/// longest one.
async fn import_and_count_returned_reads(existing: usize, imported: usize) -> (usize, usize, usize) {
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
    let (mut published, mut read_turns, mut reads, mut idle) = (false, 0usize, 0usize, 0usize);
    let mut per_read = Vec::<usize>::new();
    for _ in 0..imported * TURN_BOUND_PER_FEATURE {
        let advance = receiving.receive_with_work(|control| store.advance_apply_batch(&mut publication, close.maximum_copy_bytes, grant, control)).expect("publication turn");
        while store.returned_snapshot_read_count() > 0 {
            let (owner, _) = semio_framework_value::testing::fx(close, |effect| store.take_returned_snapshot_read_retirement(effect)).expect("returned read admits");
            read_turns += 1;
            let Some(mut owner) = owner else {
                idle += 1;
                assert!(idle <= PATIENCE_TURNS, "after {reads} reads the store handed out no read owner for {idle} turns, {} pending", store.returned_snapshot_read_count());
                continue;
            };
            (idle, reads) = (0, reads + 1);
            let turns = close_returned_read(&mut *owner);
            read_turns += turns;
            per_read.push(turns);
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
    let closing = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: 16_384, ..close };
    for _ in 0..imported * TURN_BOUND_PER_FEATURE {
        let step = if publication.holds_store_custody() {
            semio_os_store_testing_doubles::store::closed_with(closing, |effect| store.prepare_apply_batch_close(&mut publication, effect).map(|progress| semio_framework_value::RetainedCloneStep::Progress(progress.unwrap_or_default())).map_err(Into::into))
        } else {
            semio_os_store_testing_doubles::store::closed_with(closing, |effect| publication.close_step(effect))
        };
        if matches!(step.expect("publication closes"), semio_framework_value::RetainedCloneStep::Complete(_)) {
            break;
        }
    }
    assert!(publication.terminal_is_empty());
    drop(publication);
    semio_os_store_testing_doubles::close_test_store(&mut store);
    (reads, read_turns, per_read.into_iter().max().unwrap_or(0))
}
