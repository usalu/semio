use crate::{mutations::create_position, mutations::delete_position, mutations::delete_route, mutations::reorder_positions, mutations::reorder_routes, mutations::replace_position_data, mutations::replace_region_data, mutations::replace_route_data};
use crate::GisMapSnapshot;
use protocol::{ColdMutation, Mutation};
#[allow(unused_imports)]
use crate::diff::GisMapDiff;
#[allow(unused_imports)]
use crate::{mutations::create_region, mutations::create_route, mutations::delete_region, mutations::reorder_regions, mutations::set_position_property, mutations::remove_position_property, mutations::set_route_property, mutations::remove_route_property, mutations::set_region_property, mutations::remove_region_property};
#[allow(unused_imports)]
use store::{os_store::store_schema::ArtifactEnvelope, ArtifactStore};
use crate::standards::v1::subsets::any::schema::mutations::*;
use crate::standards::v1::subsets::any::io::text::snapshot::gis_map_descriptor_json;
use crate::standards::v1::subsets::any::io::text::snapshot::{gis_map_document_from_descriptor_json};
use crate::standards::v1::subsets::any::io::text::snapshot::{empty_gis_map_snapshot};
use crate::GIS_MAP_SCHEMA;
use serde_json::json;
use store::{os_store::document_materialize::create_document_envelope, os_store::store_schema::ArtifactCommand};

fn round_trip(document: &GisMapSnapshot, operation: &GisMapMutation) -> GisMapSnapshot {
    let (forward, _messages) = vcs::apply_mutation(document, operation).expect("valid mutation");
    let backwards = operation.inverse(document).expect("valid retained mutation inverse fixture");
    let mut restored = forward.clone();
    for back in &backwards {
        let (next, _messages) = vcs::apply_mutation(&restored, back).expect("valid inverse mutation");
        restored = next;
    }
    assert_eq!(&restored, document, "inverse must exactly restore the pre-operation document");
    forward
}

fn dsl_of(value: &serde_json::Value) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::from(value)
}

fn feature(id: &str) -> crate::MapFeature {
    crate::MapFeature { id: id.into(), data: dsl_of(&json!({ "id": id, "lon": 1.0, "lat": 2.0 })) }
}

#[semio_framework_async_macros::async_test]
async fn positions_create_replace_delete_round_trip() {
    let document = GisMapSnapshot::default();
    let added = round_trip(&document, &GisMapMutation::CreatePosition(create_position::CreatePosition { index: 0, item: feature("p1") }));
    assert_eq!(added.positions.len(), 1);
    let replaced = round_trip(&added, &GisMapMutation::ReplacePositionData(replace_position_data::ReplacePositionData { id: "p1".into(), new_data: dsl_of(&json!({ "id": "p1", "label": "Home" })) }));
    assert_eq!(replaced.positions[0].data.get("label").and_then(|value| value.as_str()), Some("Home"));
    let removed = round_trip(&replaced, &GisMapMutation::DeletePosition(delete_position::DeletePosition { id: "p1".into() }));
    assert!(removed.positions.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn positions_reorder_round_trips() {
    let document = crate::standards::v1::subsets::any::map_composition::gis_map_snapshot_with_derived_children(GisMapSnapshot { positions: vec![feature("p1"), feature("p2"), feature("p3")], ..Default::default() });
    let reordered = round_trip(&document, &GisMapMutation::ReorderPositions(reorder_positions::ReorderPositions { id: "p1".into(), to_index: 2 }));
    assert_eq!(reordered.positions.iter().map(|f| f.id.clone()).collect::<Vec<_>>(), vec!["p2", "p3", "p1"]);
}

#[semio_framework_async_macros::async_test]
async fn delete_and_replace_of_a_missing_id_invert_to_nothing() {
    let document = GisMapSnapshot::default();
    assert!(GisMapMutation::DeletePosition(delete_position::DeletePosition { id: "gone".into() }).inverse(&document).expect("valid retained mutation inverse fixture").is_empty());
    assert!(GisMapMutation::ReplacePositionData(replace_position_data::ReplacePositionData { id: "gone".into(), new_data: semio_framework_value::DslValue::Null }).inverse(&document).expect("valid retained mutation inverse fixture").is_empty());
    assert!(GisMapMutation::ReorderPositions(reorder_positions::ReorderPositions { id: "gone".into(), to_index: 0 }).inverse(&document).expect("valid retained mutation inverse fixture").is_empty());
}

#[semio_framework_async_macros::async_test]
async fn create_position_obeys_the_inverse_and_diff_absorb_laws() {
    let base = crate::standards::v1::subsets::any::map_composition::gis_map_snapshot_with_derived_children(GisMapSnapshot { positions: vec![feature("p1")], ..Default::default() });
    let mutation = GisMapMutation::CreatePosition(create_position::CreatePosition { index: 1, item: feature("p2") });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mutation).await;
    let d1 = mutation.diff(&base).into_parts().0;
    let d2 = GisMapMutation::CreatePosition(create_position::CreatePosition { index: 2, item: feature("p3") }).diff(&protocol::apply_diff_cold(&d1, &base).expect("the first insertion applies")).into_parts().0;
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn delete_route_obeys_the_inverse_law() {
    let base = crate::standards::v1::subsets::any::map_composition::gis_map_snapshot_with_derived_children(GisMapSnapshot { routes: vec![feature("r1")], ..Default::default() });
    let mutation = GisMapMutation::DeleteRoute(delete_route::DeleteRoute { id: "r1".into() });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn replace_region_data_obeys_the_inverse_and_diff_absorb_laws() {
    let base = crate::standards::v1::subsets::any::map_composition::gis_map_snapshot_with_derived_children(GisMapSnapshot { regions: vec![feature("g1")], ..Default::default() });
    let mutation = GisMapMutation::ReplaceRegionData(replace_region_data::ReplaceRegionData { id: "g1".into(), new_data: dsl_of(&json!({ "kind": "boundary" })) });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mutation).await;
    let d1 = mutation.diff(&base).into_parts().0;
    let d2 = GisMapMutation::ReplaceRegionData(replace_region_data::ReplaceRegionData { id: "g1".into(), new_data: dsl_of(&json!({ "kind": "district" })) }).diff(&base).into_parts().0;
    protocol::os_spr::protocol_laws::assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn reorder_routes_obeys_the_inverse_law() {
    let base = crate::standards::v1::subsets::any::map_composition::gis_map_snapshot_with_derived_children(GisMapSnapshot { routes: vec![feature("r1"), feature("r2")], ..Default::default() });
    let mutation = GisMapMutation::ReorderRoutes(reorder_routes::ReorderRoutes { id: "r1".into(), to_index: 1 });
    protocol::os_spr::protocol_laws::assert_mutation_inverse_law(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn descriptor_round_trips_through_document() {
    let json = r#"{"positions":[{"id":"a","lon":1.0,"lat":2.0}],"routes":[{"id":"r","points":[]}],"regions":[]}"#;
    let document = gis_map_document_from_descriptor_json(json);
    assert_eq!(document.positions.len(), 1);
    assert_eq!(document.routes.len(), 1);
    let rebuilt = gis_map_document_from_descriptor_json(&gis_map_descriptor_json(&document));
    assert_eq!(rebuilt, document);
}

#[semio_framework_async_macros::async_test]
async fn gis_map_document_vcs_replays_operations() {
    let mut store = GisMapStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(create_document_envelope(GIS_MAP_SCHEMA, "gis", empty_gis_map_snapshot(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("map store");
    let owners = store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<GisMapSnapshot, GisMapMutation>().expect("GIS owner catalog is fully funded");
    if let Err((error, _owners)) = store.install_document_store_owners_exact(owners) {
        panic!("GIS store refused its exact owner catalog: {error}");
    }
    store.dispatch(ArtifactCommand::Apply { mutations: vec![GisMapMutation::CreatePosition(create_position::CreatePosition { index: 0, item: feature("p1") })], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    assert_eq!(store.snapshot().expect("snapshot").positions.len(), 1);
    use semio_plugin::ArtifactOwnedDisposer;
    let mut disposer = semio_plugin::ArtifactDocumentStoreDisposer::<GisMapSnapshot, GisMapMutation>::new();
    let page = store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES;
    let mut caller = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
    for _ in 0..100_000 {
        let demand = disposer.retirement_demands(&store, page).expect("GIS document store quotes its close turn");
        let close = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes.max(page), maximum_depth: demand.depth.max(1) };
        let step = caller.with_effect(close, |effect| disposer.close_step(&mut store, effect)).expect("GIS close turn funds its quote").expect("GIS document store close step");
        if matches!(step, semio_plugin::PluginLifecycleStep::Complete(_)) {
            break;
        }
    }
    caller.finish();
    assert!(disposer.terminal_is_empty(&store));
    drop(disposer);
    drop(store);
}

//#region 🔖️OutcomeLaws
/// 🪧 26/08/16 MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS Pass 3 — one test per
/// verb family, calling the test context laws landed under their frozen names
/// (`assert_missing_target_is_error`/`assert_fatal_never_applies`,
/// `📡️spr/🧪️test/🦀️kit.rs`). `assert_outcome_policy_matrix` is not landed under that
/// name (only the differently-shaped `assert_policy_matrix`) — see this lane's report.
#[semio_framework_async_macros::async_test]
async fn delete_position_missing_target_is_error() {
    let base = GisMapSnapshot::default();
    let mutation = GisMapMutation::DeletePosition(delete_position::DeletePosition { id: "gone".into() });
    protocol::os_spr::protocol_laws::assert_missing_target_is_error(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn reorder_positions_missing_target_is_error() {
    let base = GisMapSnapshot::default();
    let mutation = GisMapMutation::ReorderPositions(reorder_positions::ReorderPositions { id: "gone".into(), to_index: 0 });
    protocol::os_spr::protocol_laws::assert_missing_target_is_error(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn replace_route_data_missing_target_is_error() {
    let base = GisMapSnapshot::default();
    let mutation = GisMapMutation::ReplaceRouteData(replace_route_data::ReplaceRouteData { id: "gone".into(), new_data: semio_framework_value::DslValue::Null });
    protocol::os_spr::protocol_laws::assert_missing_target_is_error(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn create_position_duplicate_id_fatal_never_applies() {
    let base = crate::standards::v1::subsets::any::map_composition::gis_map_snapshot_with_derived_children(GisMapSnapshot { positions: vec![feature("p1")], ..Default::default() });
    let mutation = GisMapMutation::CreatePosition(create_position::CreatePosition { index: 0, item: feature("p1") });
    protocol::os_spr::protocol_laws::assert_fatal_never_applies(&::semio_os_kernel::ColdMutation::diff(&mutation, &base)).await;
}
//#endregion 🔖️OutcomeLaws
