use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::{example, features, transfer, view};
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::attributes::{colour_by_attribute, reset_selection_style, select_by_attribute, set_table_view};
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::panels::table as table_panel;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::modes::edit::windows::map;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::panels::{artifact as document_panel, catalogue as catalogue_panel, inspection as inspection_panel};
use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use semio_s_artifact_gis_gismap_gis2d::{GisMapSnapshot, MapFeature, GIS_MAP_SCHEMA};
use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::artifact_declaration::{artifact_kind};
use semio_plugin::ActionDefinition;
use semio_plugin::ActionKind;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::EditorApp;
use semio_plugin::Fault;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::WindowMeasure;
use pack::snapshot::ArtifactPack;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::example::set_active_example;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::features::geometry_operations::{buffer_selection, simplify_selection, hull_selection, centroid_selection, unite_selection, intersect_selection, subtract_selection};
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::features::{add_feature, delete_feature, delete_selection, draw_feature, duplicate_selection, edit_vertex, move_feature, patch_positions, patch_route, patch_routes, rename_feature, set_feature_property, set_feature_style, add_feature_property, remove_feature_property, split_route, join_routes};
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::inference::propose_bounds_region;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::transfer::{export_map_file, import_map_file, import_map_file_content};
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::shell::open_source;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::view::{fit_selection, fit_world, focus_feature, go_to, set_camera, set_layer_stroke_scale, set_lod_mode, set_render_mode, set_vector_style, toggle_layer_visibility, move_layer, toggle_snapping};
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::*;
use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::io::text::snapshot::{default_document, empty_gis_map_snapshot};

#[path = "context.rs"]
pub mod context;

use crate::unit_tests::context::{app, close, dispatch, gis2d_app_manifest_for_tests, render, Gis2dApp, Gis2dTestApp};
use semio_plugin::{ContextMenuRequest, PluginApp, VcsArtifactApp};

#[test]
fn gis_map_durable_three_store_factory_builders_are_exact_role_ports() {
    let parent: std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<GisMapSnapshot, GisMapMutation>> = gis_map_parent_one_item_preparation_factory();
    let drawing: std::sync::Arc<
        dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<
            semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot,
            semio_s_artifact_stdio_semio_drawing::schema::mutations::SemioDrawingMutation,
        >,
    > = gis_map_drawing_one_item_preparation_factory();
    let value: std::sync::Arc<
        dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<
            semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValueSnapshot,
            semio_s_artifact_stdio_semio_value_mutations::schema::mutations::SemioValueMutation,
        >,
    > = gis_map_value_one_item_preparation_factory();
    assert_eq!([std::sync::Arc::strong_count(&parent), std::sync::Arc::strong_count(&drawing), std::sync::Arc::strong_count(&value)], [1, 1, 1]);
    let stamped = GisMapOneItemStampV1 { mutation_id: protocol::MutationId("11111111111111111111111111111111".into()), timestamp: protocol::HybridLogicalTimestamp { actor: 1, physical_ms: 2, logical: 3 } };
    let parent = gis_map_parent_stamped_one_item_preparation_factory(stamped.clone());
    let drawing = gis_map_drawing_stamped_one_item_preparation_factory(stamped.clone());
    let value = gis_map_value_stamped_one_item_preparation_factory(stamped);
    assert_eq!([std::sync::Arc::strong_count(&parent), std::sync::Arc::strong_count(&drawing), std::sync::Arc::strong_count(&value)], [1, 1, 1]);
}

#[semio_framework_async_macros::async_test]
async fn gis_map_window_ownership_one_item_preparation_transfers_its_candidate_once() {
    let outcome = publish_one_gis_map_mutation(GisMapMutation::CreatePosition(semio_s_artifact_gis_gismap_gis2d::mutations::create_position::CreatePosition {
        index: 0,
        item: semio_s_artifact_gis_gismap_gis2d::MapFeature { id: "preparation-law".into(), data: semio_framework_value::DslValue::from(&serde_json::json!({ "id": "preparation-law", "lon": 5.57, "lat": 50.6 })) },
    }))
    .await;
    assert_eq!(outcome, Ok(1), "one create publishes one position after its one-item preparation");
}

/// 🚫️ LAW: a mutation the diff refuses never becomes a candidate — nothing publishes and the document keeps its features.
#[semio_framework_async_macros::async_test]
async fn gis_map_window_ownership_one_item_preparation_refuses_a_rejected_mutation() {
    let outcome = publish_one_gis_map_mutation(GisMapMutation::DeletePosition(semio_s_artifact_gis_gismap_gis2d::mutations::delete_position::DeletePosition { id: "absent".into() })).await;
    assert!(outcome.as_ref().is_err_and(|fault| fault.contains("refused a rejected mutation")), "{outcome:?}");
}

/// 📬️ Drives `mutation` through the parent's one-item preparation into an empty map store and closes both; `Ok` carries the
/// published position count, `Err` the publication's own refusal.
async fn publish_one_gis_map_mutation(mutation: GisMapMutation) -> Result<usize, String> {
    let snapshot = empty_gis_map_snapshot();
    let envelope = store::os_store::document_materialize::create_document_envelope(semio_s_artifact_gis_gismap_gis2d::GIS_MAP_SCHEMA, "gis-map-preparation-law", snapshot, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()))
        .await
        .expect("GIS Map preparation-law Store opens");
    let owners = store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<GisMapSnapshot, GisMapMutation>().expect("GIS owner catalog is fully funded");
    if let Err((error, _owners)) = store.install_document_store_owners_exact(owners) {
        panic!("GIS store refused its exact owner catalog: {error}");
    }
    let factory = gis_map_parent_one_item_preparation_factory();
    let mut publication = store
        .begin_apply_batch(
            semio_framework_job::OperationId(991),
            store.generation_now(),
            store.content_revision_now(),
            "gis-map-preparation-law".into(),
            vec![mutation],
            store::os_store::store_schema::HistoryLane::Document,
            Some(&factory),
            None,
        )
        .expect("GIS Map one-item publication admits its exact factory");
    let close = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: 16_384, ..semio_framework_value::testing::physical_test_close_grant() };
    let mut receiving_fixture = semio_os_store_testing_prelude::FixtureStoreReceiving::new(close);
    let grant = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 16_384, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 262_144, maximum_depth: 4096 };
    let mut outcome = Err("GIS Map one-item publication never settled".to_string());
    for _ in 0..1_048_576 {
        match receiving_fixture.receive_with_work(|control| store.advance_apply_batch(&mut publication, close.maximum_copy_bytes, grant, control)).expect("GIS Map candidate transfer turn") {
            store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(..) => {
                assert!(publication.acknowledge());
                outcome = Ok(store.snapshot().expect("published GIS Map snapshot").positions.len());
                break;
            }
            store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::PreparationRefused => {
                outcome = Err(publication.fault().unwrap_or_default().to_string());
                break;
            }
            store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Blocked => panic!("GIS Map one-item preparation blocked after admitting its exact candidate"),
            store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Progress(_) | store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::PreparationProgress(..) => {}
            store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::AwaitingAck(_) => panic!("GIS Map one-item preparation reached ACK without exposing its exact publication receipt"),
            store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Complete => panic!("GIS Map one-item preparation completed before publishing its exact candidate"),
        }
    }
    for _ in 0..4_194_304 {
        let step = if publication.holds_store_custody() {
            semio_os_store_testing_doubles::store::closed_with(close, |effect| store.prepare_apply_batch_close(&mut publication, effect).map(|progress| semio_framework_value::RetainedCloneStep::Progress(progress.unwrap_or_default())).map_err(Into::into))
        } else {
            semio_os_store_testing_doubles::store::closed_with(close, |effect| publication.close_step(effect))
        };
        if matches!(step.expect("GIS Map publication closes"), semio_framework_value::RetainedCloneStep::Complete(_)) {
            break;
        }
    }
    assert!(publication.terminal_is_empty(), "the publication keeps an owner after close: phase {:?}, store custody {}, outcome {outcome:?}", publication.phase(), publication.holds_store_custody());
    drop(publication);
    semio_os_store_testing_doubles::close_test_store(&mut store);
    outcome
}

/// 🧾️ LAW: every parent snapshot this crate can hand a live document replacement projects into the
/// bounded child authority the replacement pump demands before it opens a single member. The pump
/// calls `ChildRestoreProjection::from_snapshot` on the CANDIDATE parent and reports only
/// `candidate parent child projection is invalid`, so the exact
/// `ChildRestoreProjectionError` has to be named here, on each snapshot the fixture below can
/// produce and on each codec round trip that reaches the candidate store.
#[test]
fn every_gis_map_parent_snapshot_projects_its_canonical_child_handles() {
    use pack::snapshot::ArtifactPack;

    let admit = |label: &str, snapshot: &GisMapSnapshot| {
        let projection = semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).unwrap_or_else(|error| panic!("{label} parent is not projectable: {error:?} (drawing {:?}/{:?}, image {:?}, value {:?}/{:?})", snapshot.drawing.child_id, snapshot.drawing.target, snapshot.image, snapshot.value.child_id, snapshot.value.target));
        assert_eq!(projection.len(), 2, "{label} parent declares exactly the drawing and value children");
        for index in 0..projection.len() {
            let (slot, fields) = projection.get(index).expect("admitted row");
            assert_eq!(fields.child_id, fields.artifact_id, "{label} parent slot {slot}: a composed child's id IS its target artifact id");
            assert_eq!(fields.artifact_kind, "s.stdio.semio", "{label} parent slot {slot} kind");
        }
    };

    for (label, snapshot) in [("empty", empty_gis_map_snapshot()), ("default-document", default_document())] {
        admit(label, &snapshot);
        admit(&format!("{label} pack round trip"), &GisMapSnapshot::decode_pack(&snapshot.encode_pack()).unwrap_or_else(|error| panic!("{label} parent pack round trip: {error}")));
        admit(&format!("{label} dsl round trip"), &<GisMapSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&<GisMapSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&snapshot)).unwrap_or_else(|error| panic!("{label} parent dsl round trip: {error}")));
    }
}

fn gis_map_envelope_wire() -> Vec<u8> {
    use pack::snapshot::ArtifactPack;

    let snapshot = empty_gis_map_snapshot();
    let snapshot_pack = snapshot.encode_pack();
    let snapshot_hex = snapshot_pack.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let wire = serde_json::to_vec(&serde_json::json!({
        "schema": GIS_MAP_SCHEMA,
        "id": "gis-map-live-load",
        "vcs": {
            "initialPack": snapshot_hex,
            "edits": [],
            "changes": [],
            "checkpoints": [],
            "alternatives": []
        },
        "editMessages": [],
        "conflicts": []
    }))
    .expect("schema-first GIS fixture envelope");
    let envelope = store::os_store::document_materialize::create_document_envelope(GIS_MAP_SCHEMA, "gis-map-live-load", snapshot, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut retirement = semio_s_artifact_gis_gismap_gis2d::host::owned::gis_map_envelope_decode_owner_bundle().retire_envelope(envelope);
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    for _ in 0..100_000 {
        if retirement.terminal_is_empty() {
            break;
        }
        let demand = retirement.next_demand(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES).expect("GIS fixture envelope retirement quote");
        semio_framework_job::close_original_effect_step(scope.cx(), demand, |effect| semio_framework_value::close_owner(&mut *retirement, demand.copy_bytes, effect)).expect("GIS fixture envelope retirement");
    }
    assert!(retirement.terminal_is_empty(), "the GIS fixture envelope retires completely");
    wire
}

fn admit_gis_map_envelope(app: &mut Gis2dTestApp, wire: &[u8]) -> semio_plugin::ArtifactEnvelopeDecodeOperationHandle {
    let pages = wire.len().div_ceil(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES).max(1);
    let handle = app.begin_artifact_envelope_ingress(pages, wire.len().max(1)).expect("GIS live envelope ingress credits");
    for chunk in wire.chunks(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES) {
        let mut bytes = [0; store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES];
        bytes[..chunk.len()].copy_from_slice(chunk);
        let page = store::os_store::owned_schema_decode::ArtifactEnvelopeDecodePage::try_from_array(bytes, chunk.len()).expect("bounded GIS live envelope page");
        app.admit_artifact_envelope_ingress_page(handle, page).unwrap_or_else(|(fault, _page)| panic!("GIS live envelope page admission failed: {fault:?}"));
    }
    assert!(app.0.seal_artifact_envelope_ingress(handle, app.1.cx()).expect("GIS live envelope seal/submit"));
    handle
}

/// ⏱️ Turn budget for one live envelope load at the law's minimum grant (one item, one page per
/// maintenance turn). An accepted load ends by retiring the DISPLACED boot store — the curated Reuse Map
/// — one item per turn: measured 121 160 turns to `Ready` (2026-09-23, identical with and without the
/// publication/worker pumps), so the old 100 000 cut a correct load off mid-retirement. The bound
/// asserts termination, not speed.
const GIS_MAP_LIVE_LOAD_TURN_BUDGET: usize = 1_000_000;

async fn drive_gis_map_live_load(app: &mut Gis2dTestApp, handle: semio_plugin::ArtifactEnvelopeDecodeOperationHandle) -> semio_plugin::ArtifactEnvelopeDecodeOperationPoll {
    let mut last = semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Pending;
    for _ in 0..GIS_MAP_LIVE_LOAD_TURN_BUDGET {
        PluginApp::advance_typed_operation_publication(&mut app.0, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("GIS envelope load reactor turn");
        last = app.0.advance_artifact_envelope_load(handle, app.1.cx()).expect("GIS live load advancement");
        if !matches!(last, semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Pending | semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Progress) {
            return last;
        }
        app.0.maintenance_step(app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).expect("one GIS live maintenance turn");
        let _ = semio_framework_job_worker::pump_worker_job_retirements(8, app.1.cx());
        last = app.0.advance_artifact_envelope_load(handle, app.1.cx()).expect("GIS live load advancement after maintenance");
        if !matches!(last, semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Pending | semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Progress) {
            return last;
        }
        std::thread::yield_now();
    }
    panic!(
        "GIS live envelope load did not reach terminal (last load poll {:?}, decode {:?}, replacement {:?}, refusal {:?})",
        last,
        app.poll_artifact_envelope_decode(handle),
        app.poll_artifact_store_replacement(handle),
        app.artifact_store_replacement_refusal(handle)
    )
}

#[semio_framework_async_macros::async_test]
async fn gis_map_live_envelope_submit_pump_swap_displaced_store_and_exact_ack_succeed() {
    let mut app = app().await;
    let base_generation = app.artifact_generation_now();
    let handle = admit_gis_map_envelope(&mut app, &gis_map_envelope_wire());
    assert_eq!(handle.generation, base_generation);
    assert_eq!(drive_gis_map_live_load(&mut app, handle).await, semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Ready);
    assert_eq!(app.artifact_generation_now().0, base_generation.0 + 1);
    assert!(app.acknowledge_artifact_store_replacement(handle).expect("first exact GIS load acknowledgement"));
    assert!(!app.acknowledge_artifact_store_replacement(handle).expect("duplicate GIS load acknowledgement is a no-op"));
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn gis_map_live_envelope_cancel_closes_retained_pages_without_publication() {
    let mut app = app().await;
    let base_generation = app.artifact_generation_now();
    let wire = gis_map_envelope_wire();
    let pages = wire.len().div_ceil(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES).max(1);
    let handle = app.begin_artifact_envelope_ingress(pages, wire.len()).expect("cancelled GIS ingress credits");
    let first = &wire[..wire.len().min(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES)];
    let mut bytes = [0; store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES];
    bytes[..first.len()].copy_from_slice(first);
    let page = store::os_store::owned_schema_decode::ArtifactEnvelopeDecodePage::try_from_array(bytes, first.len()).expect("cancelled GIS first page");
    app.admit_artifact_envelope_ingress_page(handle, page).unwrap_or_else(|(fault, _page)| panic!("cancelled GIS page admission failed: {fault:?}"));
    app.cancel_artifact_envelope_load(handle).expect("cancel exact GIS ingress");
    assert_eq!(drive_gis_map_live_load(&mut app, handle).await, semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Fault);
    assert_eq!(app.artifact_generation_now(), base_generation);
    close(&mut app);
}

//#region 🔖️CommandSurface
/// 🎯️ One value per `app_commands!` row, in row order — the wire-law loop below and the id
/// uniqueness check both run off this list, so a new row that forgets to appear here fails the
/// coverage assertion.
fn every_command() -> Vec<Gis2dCommand> {
    vec![
        Gis2dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: example::DEFAULT_EXAMPLE_ID.into() }),
        Gis2dCommand::PatchPositions(patch_positions::PatchPositions { positions_json: r#"[{"id":"p1","lon":1.0,"lat":2.0}]"#.into() }),
        Gis2dCommand::PatchRoutes(patch_routes::PatchRoutes { route_ids: vec!["r1".into(), "r2".into()], field: "label".into(), value: "Home".into() }),
        Gis2dCommand::PatchRoute(patch_route::PatchRoute { route_id: "r1".into(), field: "label".into(), value: "Home".into() }),
        Gis2dCommand::ToggleLayerVisibility(toggle_layer_visibility::ToggleLayerVisibility { layer_id: "water".into() }),
        Gis2dCommand::FitWorld(fit_world::FitWorld {}),
        Gis2dCommand::SetCamera(set_camera::SetCamera { camera_json: r#"{"x":0,"y":0,"zoom":1}"#.into() }),
        Gis2dCommand::SetRenderMode(set_render_mode::SetRenderMode { value: "vector".into() }),
        Gis2dCommand::SetVectorStyle(set_vector_style::SetVectorStyle { value: "colored".into() }),
        Gis2dCommand::SetLodMode(set_lod_mode::SetLodMode { value: "automatic".into() }),
        Gis2dCommand::FocusFeature(focus_feature::FocusFeature { feature_id: "p1".into(), feature_kind: "position".into() }),
        Gis2dCommand::SetLayerStrokeScale(set_layer_stroke_scale::SetLayerStrokeScale { layer_id: "roads".into(), value: 1.5 }),
        Gis2dCommand::OpenSource(open_source::OpenSource { feature_id: "p1".into() }),
        Gis2dCommand::ProposeBoundsRegion(propose_bounds_region::ProposeBoundsRegion {}),
        Gis2dCommand::AddFeature(add_feature::AddFeature { collection: "positions".into(), label: "Depot".into(), lon: 1.0, lat: 2.0, span: 0.01 }),
        Gis2dCommand::MoveFeature(move_feature::MoveFeature { collection: "positions".into(), feature_id: "p1".into(), lon: 1.0, lat: 2.0 }),
        Gis2dCommand::RenameFeature(rename_feature::RenameFeature { collection: "positions".into(), feature_id: "p1".into(), label: "Home".into() }),
        Gis2dCommand::DeleteFeature(delete_feature::DeleteFeature { collection: "positions".into(), feature_id: "p1".into() }),
        Gis2dCommand::DeleteSelection(delete_selection::DeleteSelection {}),
        Gis2dCommand::SetFeatureProperty(set_feature_property::SetFeatureProperty { collection: "positions".into(), feature_id: "p1".into(), key: "kind".into(), value: "pin".into() }),
        Gis2dCommand::ImportMapFile(import_map_file::ImportMapFile {}),
        Gis2dCommand::ImportMapFileContent(import_map_file_content::ImportMapFileContent::of("stops.csv", "lat,lon")),
        Gis2dCommand::ExportMapFile(export_map_file::ExportMapFile { format: "gpx".into() }),
        Gis2dCommand::DrawFeature(draw_feature::DrawFeature { collection: "routes".into(), coordinates: "[[1.0,2.0],[3.0,4.0]]".into(), label: "Path".into() }),
        Gis2dCommand::EditVertex(edit_vertex::EditVertex { collection: "routes".into(), feature_id: "r1".into(), operation: "move".into(), ring: 0, index: 1, lon: 1.0, lat: 2.0 }),
        Gis2dCommand::SetFeatureStyle(set_feature_style::SetFeatureStyle { collection: "routes".into(), feature_id: "r1".into(), key: "color".into(), value: "#ff0000".into() }),
        Gis2dCommand::DuplicateSelection(duplicate_selection::DuplicateSelection {}),
        Gis2dCommand::GoTo(go_to::GoTo { query: "p1".into() }),
        Gis2dCommand::FitSelection(fit_selection::FitSelection { area: "8,47,8.1,47.1".into() }),
        Gis2dCommand::MoveLayer(move_layer::MoveLayer { layer_id: "water".into(), direction: "up".into() }),
        Gis2dCommand::AddFeatureProperty(add_feature_property::AddFeatureProperty { collection: "positions".into(), feature_id: "p1".into(), key: "height".into(), kind: "number".into(), value: "4".into() }),
        Gis2dCommand::RemoveFeatureProperty(remove_feature_property::RemoveFeatureProperty { collection: "positions".into(), feature_id: "p1".into(), key: "height".into() }),
        Gis2dCommand::SplitRoute(split_route::SplitRoute { feature_id: "r1".into(), vertex: 2, place: "1,2".into() }),
        Gis2dCommand::JoinRoutes(join_routes::JoinRoutes {}),
        Gis2dCommand::ToggleSnapping(toggle_snapping::ToggleSnapping {}),
        Gis2dCommand::BufferSelection(buffer_selection::BufferSelection { distance: 100.0 }),
        Gis2dCommand::SimplifySelection(simplify_selection::SimplifySelection { tolerance: 10.0 }),
        Gis2dCommand::HullSelection(hull_selection::HullSelection {}),
        Gis2dCommand::CentroidSelection(centroid_selection::CentroidSelection {}),
        Gis2dCommand::UniteSelection(unite_selection::UniteSelection {}),
        Gis2dCommand::IntersectSelection(intersect_selection::IntersectSelection {}),
        Gis2dCommand::SubtractSelection(subtract_selection::SubtractSelection {}),
        Gis2dCommand::SelectByAttribute(select_by_attribute::SelectByAttribute { attribute: "kind".into(), operator: "equals".into(), value: "pin".into() }),
        Gis2dCommand::ColourByAttribute(colour_by_attribute::ColourByAttribute { attribute: "kind".into(), mode: "quantile".into(), classes: 3 }),
        Gis2dCommand::ResetSelectionStyle(reset_selection_style::ResetSelectionStyle {}),
        Gis2dCommand::SetTableView(set_table_view::SetTableView { field: "sort".into(), value: "geometry".into() }),
    ]
}

/// 🏷️ The wire keyword each row prints under — the kebab `as` literal, independent of the camelCase
/// manifest action id. Pinned so a reordered/renamed row is caught here, not in production.
const WIRE_KEYWORDS: &[&str] =
    &["active-example", "patch-positions", "patch-routes", "patch-route", "toggle-layer-visibility", "fit-world", "camera", "render-mode", "vector-style", "lod-mode", "focus-feature", "layer-stroke-scale", "open-source", "propose-bounds-region", "add-feature", "move-feature", "rename-feature", "delete-feature", "delete-selection", "set-feature-property", "import-map-file", "import-map-file-content", "export-map-file", "draw-feature", "edit-vertex", "set-feature-style", "duplicate-selection", "go-to", "fit-selection", "move-layer", "add-feature-property", "remove-feature-property", "split-route", "join-routes", "toggle-snapping", "buffer-selection", "simplify-selection", "hull-selection", "centroid-selection", "unite-selection", "intersect-selection", "subtract-selection", "select-by-attribute", "colour-by-attribute", "reset-selection-style", "set-table-view"];

#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique_and_cover_every_row() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(Gis2dCommand::command_id).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(ids.len(), 46, "every Gis2dCommand row must be covered by every_command()");
}

#[test]
fn retained_factory_owns_every_migrated_command_and_exact_publication_lane() {
    assert_eq!(<Gis2dRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::TOOL_IDS, GIS2D_RETAINED_TOOL_IDS);
    assert_eq!(<Gis2dRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS, GIS2D_RETAINED_PUBLICATION_CONTRACTS);
    assert_eq!(GIS2D_RETAINED_PUBLICATION_CONTRACTS.iter().find(|row| row.tool_id == "setActiveExample").map(|row| row.lanes), Some(&[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowConfig][..]));
    assert_eq!(GIS2D_RETAINED_PUBLICATION_CONTRACTS.iter().find(|row| row.tool_id == "setCamera").map(|row| row.lanes), Some(&[ArtifactToolPublicationLane::WindowConfig][..]));
    assert_eq!(GIS2D_RETAINED_PUBLICATION_CONTRACTS.iter().find(|row| row.tool_id == "openSource").map(|row| row.lanes), Some(&[ArtifactToolPublicationLane::HostOnly][..]));
    assert_eq!(GIS2D_RETAINED_PUBLICATION_CONTRACTS.iter().find(|row| row.tool_id == "proposeBoundsRegion").map(|row| row.lanes), Some(&[ArtifactToolPublicationLane::HostOnly][..]));
}

#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_text_and_binary_under_its_declared_wire_keyword() {
    assert_eq!(every_command().len(), WIRE_KEYWORDS.len());
    for (command, keyword) in every_command().iter().zip(WIRE_KEYWORDS) {
        semio_os_store_test_support::assert_op_text_binary_equivalence(command);
        let printed = protocol::OpText::print_op(command);
        assert!(printed == *keyword || printed.starts_with(&format!("{keyword} ")), "row {} printed {printed:?}, expected the {keyword:?} wire keyword", command.command_id());
    }
}

/// 🧷️ `PatchRoutes`' empty-`Vec` shape round-trips identically to its non-empty shape — the one
/// `Vec`-carrying optional-field case left after the interaction-mechanism migration deleted every
/// other optional-field row (`setSelection`/`setFeatureSelection`/`clearSelection`/`selectAll`).
#[semio_framework_async_macros::async_test]
async fn patch_routes_empty_route_ids_round_trips_text_and_binary() {
    semio_os_store_test_support::assert_op_text_binary_equivalence(&Gis2dCommand::PatchRoutes(patch_routes::PatchRoutes { route_ids: Vec::new(), field: "label".into(), value: String::new() }));
}

/// 🎯️ Every app-declared action must bridge through `command_from_action` and round-trip
/// `command_id`. Uses the framework's own harness, which stages each action's declared args and
/// knows the framework-injected ids to skip (`undo`/`copy`/`recordTutorial`/…).
#[semio_framework_async_macros::async_test]
async fn command_from_action_covers_every_declared_action_and_rejects_unknown_ones() {
    semio_plugin::artifact_app_laws::assert_declared_actions_bridge_to_commands::<EditorApp<Gis2dPlayApp>>(gis2d_app_manifest_for_tests).await;
    assert!(Gis2dPlayApp::command_from_action("noSuchAction", &mut None, &mut None).is_err());
}
//#endregion 🔖️CommandSurface

//#region 🔖️Manifest
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let definition = create_gis2d_app();
    assert_eq!(definition.modes.len(), 1);
    assert_eq!(definition.window_kinds.len(), 1);
    for body_key in [document_panel::GIS2D_PLAY_BODY_ARTIFACT, catalogue_panel::GIS2D_PLAY_BODY_CATALOGUE, inspection_panel::GIS2D_PLAY_BODY_INSPECTION, table_panel::GIS2D_PLAY_BODY_TABLE] {
        assert!(definition.panel_tabs.iter().any(|tab| tab.body_key.as_deref() == Some(body_key)), "panel tab {body_key} is stitched into the manifest");
    }
    assert!(definition.artifact_kinds.iter().any(|kind| kind.id == semio_s_artifact_gis_gismap_gis2d::GISMAP_DIALECT.artifact_kind));
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_falls_back_to_a_text_node() {
    let mut app = app().await;
    assert!(render(&mut app, "gis2d.play.nope").await.contains("Unknown body"));
    close(&mut app);
}
//#endregion 🔖️Manifest

//#region 🔖️Media
#[semio_framework_async_macros::async_test]
async fn export_media_map_out_produces_a_2d_map_structured_payload() {
    let mut app = app().await;
    let document = app.snapshot().expect("projection");
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let media = Gis2dPlayApp::export_media("map:out", &doc).expect("map:out export");
    let MediaPayload::Intrinsic { schema, value } = media.payload else { panic!("expected intrinsic map payload") };
    assert_eq!(schema, "2d.map");
    assert!(value.get("positions").is_some());
    drop(value);
    drop(document);
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn registered_map_out_exports_the_mounted_snapshot() {
    use semio_plugin::artifact_app_laws::export_fixture_media;
    let mut app = app().await;
    let snapshot = app.snapshot().expect("map projection");
    let close_loan = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close;
    let media = match export_fixture_media(&mut app.0, "map:out", app.1.cx(), close_loan).await {
        Ok(media) => media,
        Err(failure) => {
            let cx = app.1.cx();
            let load = semio_plugin::artifact_app_laws::fixture_document_load_diagnostic(&app.0, cx);
            panic!("registered map export: {failure:?}; stage {}, last receipt {:?}, operations [{}], {load}", cx.stage(), cx.retained_progress(), app.0.typed_operation_diagnostic())
        }
    };
    let MediaPayload::Structured { schema, json } = media.payload else { panic!("expected the registered structured map output") };
    assert_eq!(schema, "2d.map");
    assert!(json.len() > semio_plugin::app::ArtifactOutputChunks::CHUNK_BYTES, "the bundled map must exercise multiple output chunks");
    let value: serde_json::Value = serde_json::from_str(&json).expect("map media JSON");
    for (role, features) in [("positions", &snapshot.positions), ("routes", &snapshot.routes), ("regions", &snapshot.regions)] {
        let records = value[role].as_array().expect("complete map collection");
        assert_eq!(records.len(), features.len());
        for (record, feature) in records.iter().zip(features) {
            assert_eq!(*record, serde_json::Value::from(&feature.data));
        }
    }
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn import_media_features_in_adds_new_positions_as_operations() {
    let mut app = app().await;
    let document = app.snapshot().expect("projection");
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let incoming = serde_json::json!({ "positions": [{ "id": "imported-1", "lon": 1.0, "lat": 2.0 }] }).to_string();
    let media = Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector }, payload: MediaPayload::Structured { schema: "2d.map".into(), json: incoming } };
    let emit = Gis2dPlayApp::import_media("features:in", &media, &doc).expect("features:in import");
    assert!(emit.artifact_mutations.iter().any(|operation| matches!(operation, GisMapMutation::CreatePosition(payload) if payload.item.id == "imported-1")));
    drop(emit);
    drop(doc);
    drop(history);
    drop(document);
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn media_ports_declare_features_in_and_map_out() {
    let ports = Gis2dPlayApp::media_ports().await;
    assert!(ports.iter().any(|port| port.id == "features:in"));
    assert!(ports.iter().any(|port| port.id == "map:out"));
}

/// 🧭️ Relocated from the artifact's `⚙️engine` tests (ticket
/// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) alongside `gis2d_io`/`gis2d_map_media`.
#[semio_framework_async_macros::async_test]
async fn gis2d_io_declares_the_features_in_and_map_out_ports() {
    let io = gis2d_io();
    assert_eq!(io.artifact_schema, GIS_MAP_SCHEMA);
    assert_eq!(io.artifact.id, semio_s_artifact_gis_gismap_gis2d::GISMAP_DIALECT.artifact_kind);
    let ports = io.all_ports().await;
    assert!(ports.iter().any(|port| port.id == "features:in" && port.direction == semio_plugin::MediaPortDirection::In));
    let map_out = ports.iter().find(|port| port.id == "map:out").expect("map:out declared");
    assert_eq!(map_out.direction, semio_plugin::MediaPortDirection::Out);
    assert_eq!(map_out.kind_id.as_deref(), Some(semio_s_artifact_gis_gismap_gis2d::GISMAP_DIALECT.artifact_kind));
}

#[semio_framework_async_macros::async_test]
async fn gis2d_map_media_exports_the_document_descriptor() {
    let document = default_document();
    let media = gis2d_map_media(&document);
    let MediaPayload::Intrinsic { schema, value } = media.payload else {
        panic!("expected an intrinsic map:out payload");
    };
    assert_eq!(schema, "2d.map");
    assert!(value.get("positions").is_some());
}

#[semio_framework_async_macros::async_test]
async fn mounted_map_export_preserves_the_original_document_descriptor() {
    use semio_plugin::ArtifactMediaExportPoll;
    use semio_plugin::artifact_app_laws::{poll_fixture_media_export, retain_fixture_media_export_result, submit_fixture_media_export, take_fixture_media_export_chunk};

    let mut app = app().await;
    let original = app.snapshot().unwrap();
    let MediaPayload::Intrinsic { schema, value } = gis2d_map_media(&original).payload else { unreachable!() };
    let expected = semio_framework_pack_json::to_json_string(&value);
    let handle = submit_fixture_media_export(&mut app.0, "map:out", app.1.cx()).await.unwrap();
    let mut result = None;
    let mut yields = 0;
    for _ in 0..10_000 {
        match poll_fixture_media_export(&mut app.0, &handle, app.1.cx()).await.unwrap() {
            ArtifactMediaExportPoll::Running { .. } => yields += 1,
            ArtifactMediaExportPoll::Complete(media) => { result = Some(media); break; }
            other => panic!("Map export failed: {other:?}"),
        }
    }
    assert!(yields > 1);
    let result = result.expect("mounted Map export must complete");
    assert_eq!(result.schema, schema);
    retain_fixture_media_export_result(&mut app.0, &handle, result, app.1.cx()).await.unwrap();
    let mut output = Vec::new();
    let mut terminal = false;
    while let Some(chunk) = take_fixture_media_export_chunk(&mut app.0, &handle, &mut terminal, app.1.cx()).await.unwrap() {
        output.extend(chunk);
    }
    assert_eq!(output, expected.into_bytes());
    assert_eq!(app.snapshot().unwrap(), original);
    close(&mut app);
}
//#endregion 🔖️Media

//#region 🔖️ImportFit
/// 🎥️ An import asks for a fit of its area that leaves a window already showing it usefully where it is (the window decides:
/// the map surface's framing law); the import itself writes no window config.
#[test]
fn imported_features_are_framed_as_the_neutral_fixture_states() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🎥️import-fit/🧫️cases.json")).expect("import fit cases");
    let document = GisMapSnapshot::default();
    for case in fixture["imports"].as_array().expect("imports") {
        let fit = fit_selection::camera(&fit_selection::FitSelection { area: case["area"].as_str().expect("area").into() }, &document, &[]).expect("a framing request");
        assert_eq!(serde_json::from_str::<serde_json::Value>(&fit).expect("camera json")["keep"], true, "{}", case["name"]);
    }
    for case in fixture["imports"].as_array().expect("imports") {
        let file = import_map_file_content::ImportMapFileContent::of(case["name"].as_str().expect("name"), case["source"].as_str().expect("source"));
        let emit = transfer::import_emit(&document, &file, None).expect("import");
        assert!(emit.window_config_mutations.is_empty(), "{}", case["name"]);
        let [semio_plugin::Effect::DispatchAction { action, args, .. }] = emit.effects.as_slice() else { panic!("{}: one follow-up, got {:?}", case["name"], emit.effects) };
        assert_eq!((action.as_str(), args.as_ref().and_then(|args| args.get("area")).and_then(semio_framework_value::DslValue::as_str)), ("fitSelection", case["area"].as_str()), "{}", case["name"]);
    }
}
//#endregion 🔖️ImportFit

//#region 🔖️ContextMenu
/// 🖱️ Grouped disclosure: the empty-canvas context menu (no feature under the pointer) stays
/// within the row budget and keeps the known destructive `clearSelection` last, matching the
/// canonical migration pattern.
#[semio_framework_async_macros::async_test]
async fn context_menu_stays_within_budget_and_keeps_clear_selection_destructive_last() {
    let mut app = app().await;
    let request = ContextMenuRequest { menu: semio_plugin::UiMenuRef { id: "gis2dMap".into(), args: None }, surface: None, window_instance_id: None, point: None };
    let menu = app.context_menu(&request, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).await;
    assert!(menu.len() <= 9, "top-level menu (leaves+groups+separator) should stay within the row budget: {menu:?}");
    let last = menu.last().expect("empty-canvas context menu should not be empty");
    assert_eq!(last.id, "clearSelection", "known destructive clearSelection must be last: {menu:?}");
    assert_eq!(last.destructive, Some(true), "clearSelection must be marked destructive: {menu:?}");
    drop(menu);
    close(&mut app);
}

/// 📍️ A right-click that reports the place under the pointer offers one add per collection, seeded with that place.
#[semio_framework_async_macros::async_test]
async fn context_menu_offers_adding_at_the_reported_coordinate() {
    let mut app = app().await;
    let surface = semio_plugin::ContextMenuSurfaceTarget { surface_id: "map".into(), kind: "tiledMap".into(), hits: vec![semio_plugin::ContextMenuHit { domain: "coordinate".into(), id: "8.54,47.37".into(), label: None }], selection: Vec::new(), text: None };
    let request = ContextMenuRequest { menu: semio_plugin::UiMenuRef { id: "gis2dMap".into(), args: None }, surface: Some(surface), window_instance_id: None, point: None };
    let menu = app.context_menu(&request, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::De, semio_ui_locale::Terminology::Native)).await;
    let submenu = menu.iter().find(|item| item.id == "addFeatureHere").unwrap_or_else(|| panic!("add-here submenu: {menu:?}"));
    assert_eq!(submenu.label.as_deref(), Some("Hier hinzufügen"));
    let rows = submenu.children.as_ref().expect("add-here rows");
    assert_eq!(rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["addPositionHere", "addRouteHere", "addRegionHere"]);
    assert!(rows.iter().all(|row| row.action.as_deref() == Some("addFeature")), "every row dispatches addFeature: {rows:?}");
    drop(menu);
    close(&mut app);
}

/// 🧫️ The neutral context menu cases.
fn context_menu_cases() -> serde_json::Value {
    serde_json::from_str(include_str!("../🖱️context-menu/🧫️cases.json")).expect("context menu cases")
}

/// 🗺️ A fixture app holding two new three-vertex routes and one new position, under the names the cases use.
async fn context_menu_app() -> (crate::unit_tests::context::Gis2dTestApp, std::collections::HashMap<&'static str, String>) {
    let mut app = app().await;
    let mut names = std::collections::HashMap::new();
    for (name, collection, coordinates) in [("routeA", "routes", "[[8.0,47.0],[8.1,47.0],[8.2,47.0]]"), ("routeB", "routes", "[[8.3,47.0],[8.4,47.0],[8.5,47.0]]"), ("position", "positions", "[[8.6,47.0]]")] {
        dispatch(&mut app, Gis2dCommand::DrawFeature(draw_feature::DrawFeature { collection: collection.into(), coordinates: coordinates.into(), label: String::new() })).await;
        let document = app.snapshot().expect("projection");
        let features = if collection == "routes" { &document.routes } else { &document.positions };
        names.insert(name, features.last().expect("the drawn feature").id.clone());
    }
    (app, names)
}

/// 🕹️ Runs one framework interaction verb in the main map window and settles it.
async fn dispatch_interaction(app: &mut crate::unit_tests::context::Gis2dTestApp, action: &str, args: Option<semio_framework_value::DslValue>) {
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    meta.view_state = Some(semio_plugin::artifact_app_laws::receive_view_fixture(crate::unit_tests::context::main_window_view(), semio_plugin::artifact_app_laws::OriginalWorkFixture::stock()));
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, args, &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("interaction admission");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("interaction commit");
}

/// 🕹️ Picks the case's features in the map's own interaction domain, as the host does.
async fn select_case_features(app: &mut crate::unit_tests::context::Gis2dTestApp, names: &std::collections::HashMap<&'static str, String>, case: &serde_json::Value) {
    if case["selected"] == "all" {
        return dispatch_interaction(app, "selectAll", None).await;
    }
    let targets: Vec<serde_json::Value> = case["selected"].as_array().expect("selected").iter().map(|name| serde_json::json!({ "granularity": GIS2D_FEATURE_GRANULARITY, "id": names[name.as_str().expect("name")] })).collect();
    if targets.is_empty() {
        return;
    }
    let args = semio_framework_value::DslValue::from(&serde_json::json!({ "domainId": GIS2D_INTERACTION_DOMAIN, "targets": serde_json::Value::Array(targets).to_string(), "merge": "replace" }));
    dispatch_interaction(app, "interactionSelect", Some(args)).await;
}

/// 🖱️ Checks that the menu of one case holds every row the case names and none it excludes.
async fn assert_context_menu(app: &mut crate::unit_tests::context::Gis2dTestApp, names: &std::collections::HashMap<&'static str, String>, coordinate: &str, case: &serde_json::Value) {
    let mut hits = Vec::new();
    if let Some(hit) = case["hit"].as_object() {
        hits.push(semio_plugin::ContextMenuHit { domain: hit["domain"].as_str().expect("domain").into(), id: names[hit["feature"].as_str().expect("feature")].clone(), label: None });
    }
    if case["coordinate"].as_bool().expect("coordinate") {
        hits.push(semio_plugin::ContextMenuHit { domain: "coordinate".into(), id: coordinate.into(), label: None });
    }
    let surface = semio_plugin::ContextMenuSurfaceTarget { surface_id: "map".into(), kind: "tiledMap".into(), hits, selection: Vec::new(), text: None };
    let request = ContextMenuRequest { menu: semio_plugin::UiMenuRef { id: "gis2dMap".into(), args: None }, surface: Some(surface), window_instance_id: None, point: None };
    let menu = app.context_menu(&request, &crate::unit_tests::context::main_window_view()).await;
    let mut rows = Vec::new();
    let mut pending: Vec<&semio_plugin::ContextMenuItemSpec> = menu.iter().collect();
    while let Some(item) = pending.pop() {
        rows.push(item.id.as_str());
        for preset in context_menu_cases()["presets"].as_array().expect("presets").iter().filter(|preset| preset["command"] == item.id.as_str()) {
            let offered: Vec<_> = item.children.iter().flatten().map(|row| (row.action.clone(), row.args.clone())).collect();
            let expected: Vec<_> = preset["metres"].as_array().expect("metres").iter().map(|metres| (Some(item.id.clone()), Some(semio_framework_value::DslValue::object([(preset["argument"].as_str().expect("argument").to_string(), semio_framework_value::DslValue::float(metres.as_f64().expect("number")))])))).collect();
            assert_eq!(offered, expected, "{}: the presets of {}", case["name"], item.id);
        }
        pending.extend(item.children.iter().flatten());
    }
    for row in case["present"].as_array().expect("present") {
        assert!(rows.contains(&row.as_str().expect("row")), "{}: {row} is missing from {rows:?}", case["name"]);
    }
    for row in case["absent"].as_array().expect("absent") {
        assert!(!rows.contains(&row.as_str().expect("row")), "{}: {row} must not be in {rows:?}", case["name"]);
    }
}

/// 🖱️ Every selection shape offers exactly its verbs; a verb declared under the wrong menu builder would be missing here.
#[semio_framework_async_macros::async_test]
async fn context_menu_rows_follow_the_neutral_fixture() {
    let fixture = context_menu_cases();
    for case in fixture["cases"].as_array().expect("cases") {
        let (mut app, names) = context_menu_app().await;
        select_case_features(&mut app, &names, case).await;
        assert_context_menu(&mut app, &names, fixture["surfaceCoordinate"].as_str().expect("coordinate"), case).await;
        close(&mut app);
    }
}

/// 🪦️ A joined-away route leaves the selection, so the menu addresses the one route that stays.
#[semio_framework_async_macros::async_test]
async fn a_removed_feature_leaves_the_selection() {
    let fixture = context_menu_cases();
    let case = &fixture["joined"];
    let (mut app, names) = context_menu_app().await;
    select_case_features(&mut app, &names, case).await;
    dispatch(&mut app, Gis2dCommand::JoinRoutes(join_routes::JoinRoutes {})).await;
    assert_context_menu(&mut app, &names, fixture["surfaceCoordinate"].as_str().expect("coordinate"), case).await;
    close(&mut app);
}
//#endregion 🔖️ContextMenu

//#region 🎬️StageableActionVocabulary
/// 🔎️ One declared command of the gis2d manifest.
fn declared_command(definition: &semio_plugin::AppDefinition, id: &str) -> semio_plugin::CommandDefinition {
    definition.commands.iter().find(|command| command.id == id).unwrap_or_else(|| panic!("{id} is declared as a command")).clone()
}

/// 🔎️ One declared window action of the gis2d manifest, wherever its window kind declares it.
fn declared_action(definition: &semio_plugin::AppDefinition, id: &str) -> ActionDefinition {
    definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window)).find(|action| action.id == id).unwrap_or_else(|| panic!("{id} is declared")).clone()
}

/// 🗺️ Every per-feature editing verb is declared a document `Mutation`, is argument-staged so the
/// Actions rail can dispatch it, and every one of its arguments carries an effective default — the
/// palette must be able to run it without the operator typing anything.
#[semio_framework_async_macros::async_test]
async fn every_feature_editing_verb_is_a_fully_defaulted_stageable_mutation() {
    let definition = create_gis2d_app();
    for id in ["addFeature", "moveFeature", "renameFeature", "setFeatureProperty", "deleteFeature"] {
        let action = declared_command(&definition, id);
        assert_eq!(action.kind, ActionKind::Mutation, "{id} writes the document");
        assert!(action.in_palette, "{id} is reachable from the command palette");
        assert!(!action.args.is_empty(), "{id} declares staged arguments");
        for arg in &action.args {
            assert!(arg.default.is_some(), "{id} argument {} must carry a default so the rail can dispatch it unattended", arg.id);
        }
        assert!(action.args.iter().any(|arg| arg.id == "collection"), "{id} addresses a document collection");
    }
}

/// 🗂️ The layer verbs that were unreachable from the rail (no argument schema meant an empty
/// `layerId` and a silent no-op) now stage the same layer vocabulary the panels enumerate.
#[semio_framework_async_macros::async_test]
async fn layer_verbs_stage_every_declared_map_layer() {
    let definition = create_gis2d_app();
    assert_eq!(GIS_MAP_LAYER_IDS.len(), GIS_MAP_LAYER_ARG_NAMES.len(), "the manifest-time layer names mirror the layer stack one-to-one");
    let declared: Vec<&str> = GIS_MAP_LAYER_IDS.iter().map(|(layer_id, _, _)| *layer_id).collect();
    for id in ["toggleLayerVisibility", "setLayerStrokeScale"] {
        let action = declared_action(&definition, id);
        let layer = action.args.iter().find(|arg| arg.id == "layerId").unwrap_or_else(|| panic!("{id} stages a layer"));
        let semio_plugin::ArgSchema::String { options, .. } = &layer.schema else {
            panic!("{id} stages its layer as a discrete choice");
        };
        let staged: Vec<&str> = options.iter().map(|option| option.value.as_str()).collect();
        assert_eq!(staged, declared, "{id} stages exactly the declared layer stack, in order");
    }
}

/// 🎚️ The editor's layer stack is exactly the GIS policy's declared layer toggles, in order, so every
/// row the chrome shows switches a layer the map host knows.
#[semio_framework_async_macros::async_test]
async fn the_layer_stack_is_the_gis_policy_toggle_list() {
    use semio_framework_surface::tiled_map::MapPolicy;
    let stack: Vec<&str> = GIS_MAP_LAYER_IDS.iter().map(|(layer_id, _, _)| *layer_id).collect();
    let toggles: Vec<&str> = semio_s_artifact_gis_gismap_gis2d::tile_coordinates::gis_policy::gis_map_policy().descriptor().layer_toggles.iter().map(|toggle| toggle.key.as_str()).collect();
    assert_eq!(stack, toggles);
}

/// 🧬️ The retained tool surface, the publication contracts and the bounded-first-step proof catalog
/// must agree on the tool set — a command missing from any one of the three is dead at runtime even
/// though `cargo check` is green (the `TOOL_JOB_IDS` + factory + proofs chain).
#[semio_framework_async_macros::async_test]
async fn the_retained_tool_surface_proofs_and_publication_contracts_cover_every_command() {
    use std::collections::BTreeSet;
    let retained: BTreeSet<String> = GIS2D_RETAINED_TOOL_IDS.iter().map(|id| (*id).to_string()).collect();
    let published: BTreeSet<String> = GIS2D_RETAINED_PUBLICATION_CONTRACTS.iter().map(|contract| contract.tool_id.to_string()).collect();
    assert_eq!(retained, published, "every retained tool declares its publication lanes");
    let proofs: BTreeSet<String> = <Gis2dPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs().into_iter().map(|proof| proof.tool_id().to_string()).collect();
    let proven: BTreeSet<String> = retained.into_iter().chain(["importMapFileContent", "exportMapFile"].map(String::from)).collect();
    assert_eq!(proofs, proven, "every retained and file transfer tool carries its owner-local bounded reducer proof");
}
//#endregion 🎬️StageableActionVocabulary

semio_plugin::history_edit_acceptance_law!("gis", semio_s_artifact_gis_gismap_gis2d::editor::gis2d::Gis2dPlayApp, || semio_plugin::App { definition: semio_s_artifact_gis_gismap_gis2d::editor::gis2d::create_gis2d_app(), examples: Vec::new() }, "../../../../..");

/// 🎨️ Everything the command panel offers can be run from there: an input that no form asks for is never a required one.
#[semio_framework_async_macros::async_test]
async fn the_palette_offers_only_what_a_person_can_fill_in() {
    let definition = create_gis2d_app();
    let actions = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window).into_iter().map(|action| (action.id.clone(), action.in_palette, action.args.clone())).collect::<Vec<_>>());
    let commands = definition.commands.iter().map(|command| (command.id.clone(), command.in_palette, command.args.clone()));
    for (id, _, args) in actions.chain(commands).filter(|(_, in_palette, _)| *in_palette) {
        for arg in args.iter().filter(|arg| arg.required && arg.default.is_none()) {
            assert!(!matches!(arg.presentation, Some(semio_plugin::ArgPresentation::Hidden)), "{id} needs {} and no form asks for it", arg.id);
        }
    }
}
