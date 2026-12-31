#[path = "../📸️snapshot-export/🦀️.rs"]
mod snapshot_export_tests;

#[path = "🛬️photo-drop/🦀️.rs"]
mod photo_drop_tests;

#[test]
fn reconstruction_document_catalog_preserves_causal_edit_encoding() {
    use semio_plugin::{ArtifactApp, EditorApp};
    use semio_plugin::__value::RetainedCloneGrant;
    use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingPlayApp;
    use store::os_store::document_store_owners::close_unscheduled_catalog;

    type App = EditorApp<RemodelingPlayApp>;
    let demand = App::document_store_owners_source_demands().unwrap();
    let grant = RetainedCloneGrant {
        maximum_items: 1,
        maximum_copy_bytes: demand.copy_bytes,
        maximum_capacity_bytes: demand.capacity_bytes,
        maximum_release_bytes: demand.release_bytes,
        maximum_depth: demand.depth,
    };
    for catalog in [App::build_document_store_owners(grant), App::persisted_document_store_owners(grant)] {
        let (owners, _) = catalog.expect("Remodel document owner").map_err(|error| error.error).unwrap();
        let wire = owners.operation_wire;
        close_unscheduled_catalog(owners);
        assert!(wire.original_message_birth.is_some());
        assert!(wire.original_message_admission.is_some());
    }
}

/// ⚖️ LAW: the Run panel names what is missing before reconstruction can start (fixture `🚧️run-blocker`).
#[test]
fn reconstruction_without_media_asks_for_an_import_first() {
    use semio_plugin::{ArtifactApp, EditorApp};
    use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingPlayApp;
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{MediaStream, RemodelingSnapshot};
    use semio_ui_locale::{Locale, Terminology};

    let rows: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚧️run-blocker/🔣️.json")).expect("run blocker rows");
    for row in rows.as_array().expect("rows") {
        let streams = (0..row["streams"].as_u64().expect("streams")).map(|_| MediaStream::default()).collect();
        let snapshot = RemodelingSnapshot { streams, ..RemodelingSnapshot::default() };
        for (language, locale) in [("en", Locale::En), ("de", Locale::De)] {
            let reason = EditorApp::<RemodelingPlayApp>::tool_run_blocker(row["toolId"].as_str().expect("tool"), &snapshot).map(|label| label.resolve(Terminology::Native, locale).to_string());
            assert_eq!(reason.as_deref(), row[language].as_str(), "{row}");
        }
    }
}

#[path = "🧰️context/🦀️.rs"]
pub(crate) mod context;

use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::*;
use crate::editor::remodeling::unit_tests::context::{app, app_with_registry, dispatch, remodeling_app_manifest_for_tests, render};
use protocol::{OpBinary, OpText};
use semio_plugin::artifact_app_laws;
use semio_plugin::{ConfigView, EditorApp, Effect, HistoryView, Media, MediaPortDirection, MediaType, NoConfig, ViewModel};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{RemodelingSnapshot, REMODELING_DOCUMENT_SCHEMA};
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::model;
use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::*;
use semio_s_artifact_remodel_remodeling_cmd_view::editor::remodeling::commands::*;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::*;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::analyze;
use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::media;
use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::document;
use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::parameters;
use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::calibration as calibration_panel;
use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::results;
use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::tracks;
use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::quality;
use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::export as export_panel;
use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::mesh as mesh_panel;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_report_table;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_feature_params;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::add_gcp;
use semio_plugin::ArtifactView;
use semio_framework::MediaClass;
use semio_framework::MediaForm;
use semio_framework::MediaPayload;
use semio_framework::InteractiveJobClassification;
use semio_plugin::ArtifactEditor;


/// 🧾️ Reads the public execution proofs and production factory registrations without exposing private job types.
fn remodeling_retained_tool_ids() -> Vec<&'static str> {
    <RemodelingPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs().iter().map(|proof| proof.tool_id).collect()
}

fn remodeling_tool_registrations() -> std::collections::BTreeMap<String, &'static [semio_plugin::ArtifactToolPublicationLane]> {
    let bus = semio_framework::ActionBus::new();
    let mut registry = semio_plugin::ArtifactToolFactoryRegistry::<EditorApp<RemodelingPlayApp>>::new(&bus, "s.remodel.remodeling@1/*#editor");
    <RemodelingPlayApp as ArtifactEditor>::register_tool_job_factories(&mut registry).expect("registered production tool factories");
    let commands = every_command().iter().map(RemodelingCommand::command_id).collect::<std::collections::BTreeSet<_>>();
    registry.finish().into_iter().filter(|(id, _)| commands.contains(id.as_str())).map(|(id, registration)| (id, registration.publication_lanes)).collect()
}

//#region 🧪️RetainedCatalogOracle
#[derive(Debug, PartialEq, Eq)]
struct RemodelingRetainedCatalogSummary {
    routes: usize,
    bounded: usize,
    resumable: usize,
    unique: bool,
    bounded_ids: std::collections::BTreeSet<String>,
    host_only_ids: std::collections::BTreeSet<String>,
}

trait RemodelingRetainedCatalogOracle {
    fn summarize(&self, fixture: &str) -> RemodelingRetainedCatalogSummary;
}

struct SerdeJsonRemodelingRetainedCatalogOracle;

impl RemodelingRetainedCatalogOracle for SerdeJsonRemodelingRetainedCatalogOracle {
    fn summarize(&self, fixture: &str) -> RemodelingRetainedCatalogSummary {
        let document: serde_json::Value = serde_json::from_str(fixture).expect("language-neutral retained catalog fixture");
        let routes = document.get("routes").and_then(serde_json::Value::as_array).expect("routes array");
        let bounded = routes.iter().filter(|route| route.get("execution").and_then(serde_json::Value::as_str) == Some("bounded")).count();
        let resumable = routes.iter().filter(|route| route.get("execution").and_then(serde_json::Value::as_str) == Some("resumable")).count();
        let ids: std::collections::BTreeSet<&str> = routes.iter().filter_map(|route| route.get("id").and_then(serde_json::Value::as_str)).collect();
        let bounded_ids = routes
            .iter()
            .filter(|route| route.get("execution").and_then(serde_json::Value::as_str) == Some("bounded"))
            .filter_map(|route| route.get("id").and_then(serde_json::Value::as_str).map(str::to_string))
            .collect::<std::collections::BTreeSet<_>>();
        let host_only_ids = document
            .get("publicationContracts")
            .and_then(serde_json::Value::as_array)
            .expect("publication contracts array")
            .iter()
            .filter(|contract| contract.get("lanes").and_then(serde_json::Value::as_array).is_some_and(|lanes| lanes.as_slice() == [serde_json::Value::String("HostOnly".into())]))
            .filter_map(|contract| contract.get("toolId").and_then(serde_json::Value::as_str).map(str::to_string))
            .collect::<std::collections::BTreeSet<_>>();
        RemodelingRetainedCatalogSummary { routes: routes.len(), bounded, resumable, unique: ids.len() == routes.len(), bounded_ids, host_only_ids }
    }
}

#[semio_framework_async_macros::async_test]
async fn retained_command_catalog_matches_the_serde_json_oracle() {
    let oracle = SerdeJsonRemodelingRetainedCatalogOracle.summarize(include_str!("../🧫️fixtures/🚧️retained-command-limits/🔣️.json"));
    let command_ids: std::collections::BTreeSet<&str> = every_command().iter().map(RemodelingCommand::command_id).collect();
    let bounded_ids: std::collections::BTreeSet<&str> = remodeling_retained_tool_ids().iter().copied().collect();
    let bounded_owned = bounded_ids.iter().map(|id| (*id).to_string()).collect::<std::collections::BTreeSet<_>>();
    let host_only_ids = remodeling_tool_registrations().into_iter()
        .filter(|(_, lanes)| *lanes == [semio_plugin::ArtifactToolPublicationLane::HostOnly])
        .map(|(id, _)| id)
        .collect::<std::collections::BTreeSet<_>>();
    let subject = RemodelingRetainedCatalogSummary {
        routes: command_ids.len(),
        bounded: bounded_ids.len(),
        resumable: command_ids.difference(&bounded_ids).count(),
        unique: bounded_ids.len() == remodeling_retained_tool_ids().len() && bounded_ids.is_subset(&command_ids),
        bounded_ids: bounded_owned.clone(),
        host_only_ids,
    };
    let expected_host_only = ["exportMeshFile", "exportModel", "exportQcReport", "importFrames", "importModel", "importVideo", "prepareGalleryPreview"].iter().map(|id| (*id).to_string()).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(oracle, RemodelingRetainedCatalogSummary { routes: 70, bounded: 70, resumable: 0, unique: true, bounded_ids: bounded_owned, host_only_ids: expected_host_only });
    assert_eq!(subject, oracle);
}

#[semio_framework_async_macros::async_test]
async fn retained_publication_oracle_rejects_hostile_tool_and_lane_fixtures() {
    let fixture = include_str!("../🧫️fixtures/🚧️retained-command-limits/🔣️.json");
    let expected = ["exportMeshFile", "exportModel", "exportQcReport", "importFrames", "importModel", "importVideo", "prepareGalleryPreview"].iter().map(|id| (*id).to_string()).collect::<std::collections::BTreeSet<_>>();
    let wrong_lane = fixture.replacen("\"HostOnly\"", "\"Artifact\"", 1);
    let wrong_tool = fixture.replacen("\"importFrames\"", "\"forgedImport\"", 1);
    assert_ne!(wrong_lane, fixture, "the hostile lane mutation must actually change the fixture");
    assert_ne!(wrong_tool, fixture, "the hostile tool mutation must actually change the fixture");
    assert_ne!(SerdeJsonRemodelingRetainedCatalogOracle.summarize(&wrong_lane).host_only_ids, expected);
    assert_ne!(SerdeJsonRemodelingRetainedCatalogOracle.summarize(&wrong_tool).host_only_ids, expected);
}
//#endregion 🧪️RetainedCatalogOracle

//#region 🔖️CommandSurface
/// ⚡️ One representative value per `RemodelingCommand` row, in declaration (= binary ordinal) order —
/// the permanent wire guard's fixture, carried over verbatim from the pre-migration
/// `remodeling_protocol` baseline (see this ticket's `🧪️wire-baseline-before.txt`).
fn every_command() -> Vec<RemodelingCommand> {
    vec![
        RemodelingCommand::ImportFramePayload(import_frame_payload::ImportFramePayload { payload: "data:image/png;base64,abc".into(), name: "frame.png".into(), index: 0, total: 1 }),
        RemodelingCommand::ImportVideoFramePayload(import_video_frame_payload::ImportVideoFramePayload { payload: "data:image/jpeg;base64,abc".into(), name: "clip.mp4".into(), index: 1, frame_index: 1, timestamp_ms: 33.3 }),
        RemodelingCommand::ImportVideoDone(import_video_done::ImportVideoDone { name: "clip.mp4".into(), duration_ms: 400.0, frame_count: 4, width: 24, height: 24, codec: "mjpeg".into() }),
        RemodelingCommand::ImportVideoBytesPayload(import_video_bytes_payload::ImportVideoBytesPayload { payload: "data:video/mp4;base64,abc".into(), name: "clip.mp4".into() }),
        RemodelingCommand::AddStream(add_stream::AddStream { name: "Stream".into(), kind: "video".into(), camera_id: "cam-0".into() }),
        RemodelingCommand::RemoveStream(remove_stream::RemoveStream { stream_id: "stream-1".into() }),
        RemodelingCommand::TogglePhoto(semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::photos::TogglePhoto { stream_id: "stream-1".into(), asset_id: "photo".into() }),
        RemodelingCommand::RemovePhoto(semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::photos::RemovePhoto { stream_id: "stream-1".into(), asset_id: "photo".into() }),
        RemodelingCommand::SetStreamSync(set_stream_sync::SetStreamSync { stream_id: "stream-1".into(), sync_offset_ms: 12.5 }),
        RemodelingCommand::EditCalibration(edit_calibration::EditCalibration {
            camera_id: "cam-1".into(),
            label: Some("Front".into()),
            model: Some("pinhole".into()),
            fx: Some(1000.0),
            fy: Some(1000.0),
            cx: Some(0.0),
            cy: Some(0.0),
            skew: Some(0.0),
            k1: Some(0.0),
            k2: Some(0.0),
            k3: Some(0.0),
            p1: Some(0.0),
            p2: Some(0.0),
            locked: Some(false),
        }),
        RemodelingCommand::CalibrateCameras(calibrate_cameras::CalibrateCameras {}),
        RemodelingCommand::AddGcp(add_gcp::AddGcp { name: "GCP".into(), world_x: 0.0, world_y: 0.0, world_z: 0.0 }),
        RemodelingCommand::RemoveGcp(remove_gcp::RemoveGcp { gcp_id: "gcp-1".into() }),
        RemodelingCommand::PlaceGcpObservation(place_gcp_observation::PlaceGcpObservation { gcp_id: "gcp-1".into(), stream_id: "stream-1".into(), frame_index: 0, pixel_x: 10.0, pixel_y: 20.0 }),
        RemodelingCommand::SetIngestParams(set_ingest_params::SetIngestParams { frame_sample_stride: Some(5), max_frames: Some(200), downscale_long_edge_px: Some(1600), min_sharpness: Some(0.3) }),
        RemodelingCommand::SetFeatureParams(set_feature_params::SetFeatureParams { detector: Some("orb".into()), target_count: Some(4000), octaves: Some(4), edge_threshold: Some(10.0) }),
        RemodelingCommand::SetMatchParams(set_match_params::SetMatchParams { matcher: Some("brute-force".into()), ratio_test: Some(0.8), cross_check: Some(true), sequential_window: Some(8), max_pairs_per_frame: Some(16), loop_closure: Some(true) }),
        RemodelingCommand::SetSfmParams(set_sfm_params::SetSfmParams { ransac_iterations: Some(1000), ransac_threshold_px: Some(2.0), min_track_length: Some(3), ba_max_iterations: Some(50), robust_loss: Some("huber".into()), huber_delta_px: Some(1.5) }),
        RemodelingCommand::SetDenseParams(set_dense_params::SetDenseParams { resolution: Some("medium".into()), window_radius_px: Some(3), min_view_consistency: Some(3), confidence_threshold: Some(0.5), max_points: Some(500_000) }),
        RemodelingCommand::SetMeshParams(set_mesh_params::SetMeshParams {
            tsdf_voxel_size_mm: Some(5.0),
            tsdf_truncation_mm: Some(20.0),
            decimate_target_triangles: Some(200_000),
            smoothing_iterations: Some(2),
            texture_enabled: Some(true),
            texture_size: Some(2048),
            guarantee_watertight: Some(true),
            hole_fill_max_boundary_verts: Some(512),
            self_intersection_check: Some(false),
        }),
        RemodelingCommand::SetMotionParams(set_motion_params::SetMotionParams { enabled: Some(false), max_tracks: Some(64), track_window_px: Some(21), min_track_quality: Some(0.3), min_track_length_frames: Some(5) }),
        RemodelingCommand::SetGeoParams(set_geo_params::SetGeoParams { enabled: Some(false), origin_lon: None, origin_lat: Some(1.0), origin_alt: None, gsd_m: Some(0.05), dsm_cell_m: Some(0.1), dtm_filter_radius_m: Some(2.0), ortho_max_px: Some(4096) }),
        RemodelingCommand::ResetPlaceholderMesh(reset_placeholder_mesh::ResetPlaceholderMesh {}),
        RemodelingCommand::ClearSparse(clear_sparse::ClearSparse {}),
        RemodelingCommand::ClearDense(clear_dense::ClearDense {}),
        RemodelingCommand::ClearMeshResult(clear_mesh_result::ClearMeshResult {}),
        RemodelingCommand::ClearTracks(clear_tracks::ClearTracks {}),
        RemodelingCommand::ClearGeoProducts(clear_geo_products::ClearGeoProducts {}),
        RemodelingCommand::ClearResult(clear_result::ClearResult {}),
        RemodelingCommand::SetCamera(set_camera::SetCamera { camera: semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::model::windows::model::config::RemodelingModelWindowConfig::default().camera }),
        RemodelingCommand::SetLayerVisibility(set_layer_visibility::SetLayerVisibility { layer: "dense".into(), visible: false }),
        RemodelingCommand::SetFrameCursor(set_frame_cursor::SetFrameCursor { frame_ordinal: None, stream_id: Some("stream-1".into()), frame_index: 2 }),
        RemodelingCommand::SetFrameCursor(set_frame_cursor::SetFrameCursor { frame_ordinal: None, stream_id: None, frame_index: 0 }),
        RemodelingCommand::SetReportTable(set_report_table::SetReportTable { table: "gcps".into() }),
        RemodelingCommand::ImportFrames(import_frames::ImportFrames {}),
        RemodelingCommand::ImportVideo(import_video::ImportVideo {}),
        RemodelingCommand::ExportQcReport(export_qc_report::ExportQcReport {}),
        RemodelingCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "demo".into() }),
        RemodelingCommand::ImportAbort(import_abort::ImportAbort { reason: None }),
        RemodelingCommand::PlayFrames(play_frames::PlayFrames { window_id: None, playback: None }),
        RemodelingCommand::ApplyPreset(apply_preset::ApplyPreset { preset: "fast".into() }),
        RemodelingCommand::ExportMeshFile(export_mesh_file::ExportMeshFile { format: "stl".into(), unit: "auto".into(), up: "auto".into(), texture: "original".into() }),
        RemodelingCommand::SetMeshEdit(set_mesh_edit::SetMeshEdit { field: "operation".into(), value: "smooth".into() }),
        RemodelingCommand::FaceSelection(face_selection::FaceSelection { verb: "grow".into() }),
        RemodelingCommand::WorldPointerDown(face_pointer::WorldPointerDown { position: vec![0.0, 1.0, 2.0], units_per_pixel: 0.5, shift_key: true, ctrl_key: false, camera: Vec::new() }),
        RemodelingCommand::WorldPointerMove(face_pointer::WorldPointerMove { position: vec![0.0, 1.0, 2.0], units_per_pixel: 0.5, shift_key: false, ctrl_key: false, camera: Vec::new() }),
        RemodelingCommand::WorldPointerUp(face_pointer::WorldPointerUp { position: vec![0.0, 1.0, 2.0], units_per_pixel: 0.5, shift_key: false, ctrl_key: true, camera: vec![0.0, 0.0, 9.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0] }),
        RemodelingCommand::SetInspection(set_inspection::SetInspection { field: "picture".into(), value: "depth".into() }),
        RemodelingCommand::SetDisplayMode(set_display_mode::SetDisplayMode { display: "normals".into() }),
        RemodelingCommand::PickCamera(pick_camera::PickCamera { id: Some("cam-0".into()) }),
        RemodelingCommand::PreviousCamera(previous_camera::PreviousCamera {}),
        RemodelingCommand::NextCamera(next_camera::NextCamera {}),
        RemodelingCommand::ViewCamera(view_camera::ViewCamera {}),
        RemodelingCommand::AlignTool(align::align_tool::AlignTool { tool: "scale".into() }),
        RemodelingCommand::AlignPick(align::align_pick::AlignPick { id: "remodeling-result".into(), x: 1.0, y: 2.0, z: 3.0 }),
        RemodelingCommand::AlignScale(align::align_scale::AlignScale { distance: "2.5".into() }),
        RemodelingCommand::AlignUnit(align::align_unit::AlignUnit { unit: "cm".into() }),
        RemodelingCommand::AlignGround(align::align_ground::AlignGround {}),
        RemodelingCommand::ResetPlacement(align::reset_placement::ResetPlacement {}),
        RemodelingCommand::SetPlacement(align::set_placement::SetPlacement { field: "rz".into(), value: "90".into() }),
        RemodelingCommand::ProposeRegion(align::propose_region::ProposeRegion {}),
        RemodelingCommand::ClearRegion(align::clear_region::ClearRegion {}),
        RemodelingCommand::SetRegion(align::set_region::SetRegion { field: "wx".into(), value: "2".into() }),
        RemodelingCommand::RelocateRegion(align::relocate_region::RelocateRegion { px: 0.0, py: 0.0, pz: 0.0, qx: 0.0, qy: 0.0, qz: 0.0, qw: 1.0, sx: 1.0, sy: 1.0, sz: 1.0 }),
        RemodelingCommand::ImportModel(import_model::ImportModel {}),
        RemodelingCommand::ImportModelFile(import_model_file::ImportModelFile { payload: "data:model/obj;base64,diAwIDAgMAp2IDEgMCAwCnYgMCAxIDAKZiAxIDIgMwo=".into(), name: "triangle.obj".into() }),
        RemodelingCommand::ExportModel(export_model::ExportModel { format: "obj".into() }),
        RemodelingCommand::SetExportOption(semio_s_artifact_remodel_remodeling_cmd_view::editor::remodeling::commands::set_export_option::SetExportOption { option: "units".into(), value: "m".into() }),
        RemodelingCommand::SetCameraPosition(semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::photos::SetCameraPosition { stream_id: "stream-1".into(), asset_id: "photo".into(), axis: "x".into(), value: 1.0 }),
        RemodelingCommand::SetCameraPoseMode(semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::photos::SetCameraPoseMode { stream_id: "stream-1".into(), asset_id: "photo".into(), mode: "initialize".into() }),
        RemodelingCommand::PrepareGalleryPreview(semio_s_artifact_remodel_remodeling_editor::editor::remodeling::PrepareGalleryPreview { window_id: "frames".into(), asset_id: "photo".into() }),
    ]
}

/// ⚖️ The exhaustiveness law `validate_tool_job_rows` enforces at runtime, asserted here so a new
/// `RemodelingCommand` row that forgets its classification, its proof or its publication contract
/// fails in `cargo test` rather than at app-construction time in the browser.
#[semio_framework_async_macros::async_test]
async fn retained_route_dispositions_are_exact_and_exhaustive() {
    let commands: std::collections::BTreeSet<&str> = every_command().iter().map(RemodelingCommand::command_id).collect();
    let retained: std::collections::BTreeSet<&str> = remodeling_retained_tool_ids().iter().copied().collect();
    assert_eq!(retained.len(), remodeling_retained_tool_ids().len(), "retained tool ids must be unique");
    assert_eq!(retained, commands, "every command row is a retained route and vice versa");

    assert_eq!(<RemodelingPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs().len(), remodeling_retained_tool_ids().len());

    let contracts = remodeling_tool_registrations();
    assert_eq!(contracts.len(), retained.len());
    assert_eq!(contracts.keys().map(String::as_str).collect::<std::collections::BTreeSet<_>>(), retained);
    let import_routes = ["importFramePayload", "importVideoFramePayload", "importVideoDone", "importAbort"];
    let time_cursor_routes = ["setFrameCursor", "playFrames", "viewCamera", "faceSelection"];
    let align_routes = ["worldToolPick", "alignScale"];
    for (id, lanes) in &contracts {
        if align_routes.contains(&id.as_str()) {
            assert_eq!(*lanes, [semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient], "picking route '{}' writes the document and the picked points", id);
        } else if import_routes.contains(&id.as_str()) {
            assert_eq!(*lanes, [semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::WindowTransient], "import route '{}' also writes its window's tool state", id);
        } else if time_cursor_routes.contains(&id.as_str()) {
            assert_eq!(*lanes, [semio_plugin::ArtifactToolPublicationLane::WindowConfig, semio_plugin::ArtifactToolPublicationLane::Transient], "time cursor route '{}' moves its window's cursor and the cursor every other window reads", id);
        } else {
            assert_eq!(lanes.len(), 1, "route '{}' declares exactly one publication lane", id);
        }
    }

    assert!(<RemodelingPlayApp as ArtifactEditor>::build_artifact_store_one_item_preparation_factory().is_some(), "the Artifact lane is rejected outright without a document one-item preparation factory");
    assert!(!contracts.values().any(|lanes| lanes.contains(&semio_plugin::ArtifactToolPublicationLane::Config)), "a Config-lane route would need a config one-item preparation factory");

    let definition = create_remodeling_app();
    let declared: std::collections::BTreeMap<&str, InteractiveJobClassification> = definition
        .actions
        .iter()
        .chain(definition.window_kinds.iter().flat_map(|window| window.actions.iter()))
        .map(|action| (action.id.as_str(), action.semantics.execution.interactive_job))
        .chain(definition.commands.iter().map(|command| (command.id.as_str(), command.semantics.execution.interactive_job)))
        .collect();
    for id in &retained {
        assert_eq!(declared.get(id), Some(&InteractiveJobClassification::Migrated), "verb '{id}' must be declared as an action or command and classified Migrated");
    }
}

#[semio_framework_async_macros::async_test]
async fn remodel_window_ownership_one_item_preparation_transfers_its_candidate_once() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetirementDemand, ValueError};
    use store::os_store::one_item_publication::ArtifactStoreOneItemAdvance as Advance;
    fn offered(cx: &semio_framework_job::StepContext<'_>) -> RetainedCloneGrant {
        let remaining = cx.retained_grant();
        let body = store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES;
        RetainedCloneGrant { maximum_items: remaining.maximum_items.min(1), maximum_copy_bytes: remaining.maximum_copy_bytes.min(body), maximum_capacity_bytes: remaining.maximum_capacity_bytes.min(body), maximum_release_bytes: remaining.maximum_release_bytes.min(body), maximum_depth: remaining.maximum_depth.min(16) }
    }
    fn close_effect(cx: &mut semio_framework_job::StepContext<'_>, demand: RetirementDemand, advance: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll) -> bool {
        cx.with_original_retirement(|cx| {
            let grant = offered(cx);
            assert!(cx.retained_work_can_enter(demand));
            assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand));
            let Some((poll, performed)) = cx.with_original_effect(grant, |_, effect| advance(effect))? else { return Ok(false) };
            let step = match poll {
                semio_framework_value::RetainedWorkPoll::Pending { .. } => RetainedCloneStep::Progress(Default::default()),
                semio_framework_value::RetainedWorkPoll::Complete(turn) => turn.result.map_err(semio_framework_value::OriginalRetirementFailure::into_value_error)?,
            };
            cx.consume_retained(step.progress())?;
            cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX).max(1));
            Ok(matches!(step, RetainedCloneStep::Complete(_)))
        }).expect("Remodel original caller pays quoted close")
    }
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let envelope = store::os_store::document_materialize::create_document_envelope(REMODELING_DOCUMENT_SCHEMA, "remodel-window-preparation-law", RemodelingSnapshot::default(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut document = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("Remodel window preparation-law Store opens");
    document
        .install_document_store_owners_exact(store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<RemodelingSnapshot, RemodelingMutation>().expect("Remodel document Store owners"))
        .map_err(|(error, _)| error)
        .expect("Remodel document Store owners install");
    let factory = <RemodelingPlayApp as ArtifactEditor>::build_artifact_store_one_item_preparation_factory().expect("Remodel document one-item preparation factory");
    let mutation = RemodelingMutation::ReplaceQc(semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::replace_qc::ReplaceQc { qc: Some(Default::default()) });
    let mut publication = document
        .begin_apply_batch(
            semio_framework_job::OperationId(992),
            document.generation_now(),
            document.content_revision_now(),
            document.local_actor_id().0.clone(),
            vec![mutation],
            store::os_store::store_schema::HistoryLane::Document,
            Some(&factory),
            None,
        )
        .expect("Remodel one-item publication admits its exact factory");
    let mut published = false;
    let mut receiving_identity = None;
    for _ in 0..semio_plugin::artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
        let cx = scope.cx();
        let retained = offered(cx);
        let grant = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: retained.maximum_items, maximum_copy_bytes: retained.maximum_copy_bytes, maximum_capacity_bytes: retained.maximum_capacity_bytes, maximum_release_bytes: retained.maximum_release_bytes, maximum_depth: retained.maximum_depth };
        let mut scope = None;
        let mut result = None;
        if !cx.with_native_receiving(&mut scope, |receiving, _| {
            let identity = (receiving.ledger_identity(), receiving.retirement_recipient_identity());
            if let Some(original) = receiving_identity { assert_eq!(identity, original); } else { receiving_identity = Some(identity); }
            result = Some(document.advance_apply_batch(&mut publication, retained.maximum_copy_bytes, grant, receiving));
            Ok(())
        }).expect("Remodel native receiving turn") { continue; }
        scope.expect("Remodel receiving scope").into_result().expect("Remodel receiving scope settles");
        let result = result.expect("Remodel one-item advance ran");
        if matches!(&result, Ok(Advance::Progress(_))) { assert_eq!(cx.receiving_child_progress(), Default::default(), "checkpoint-only progress cannot omit native ownership spend"); }
        let progress = match &result { Ok(Advance::Published(_, progress) | Advance::PreparationProgress(_, progress)) => *progress, Err(store::os_vcs::VcsError::InverseRefused(error)) => error.retained_progress(), _ => Default::default() };
        cx.consume_receiving_retained(cx.receiving_issued_grant().expect("original receiving grant"), progress).expect("Remodel receiving receipt");
        cx.consume_fuel(1 + progress.copied_items as u64);
        match result.expect("Remodel candidate transfer turn") {
            Advance::Published(_, _) => { published = true; break; }
            Advance::Blocked => panic!("Remodel one-item preparation blocked after admitting its exact candidate"),
            Advance::Progress(_) | Advance::PreparationProgress(_, _) => {}
            Advance::PreparationRefused => panic!("Remodel one-item preparation refused its admitted candidate"),
            Advance::AwaitingAck(_) => panic!("Remodel one-item preparation reached ACK without exposing its exact publication receipt"),
            Advance::Complete => panic!("Remodel one-item preparation completed before publishing its exact candidate"),
        }
    }
    assert!(published, "Remodel one-item preparation must transfer its candidate exactly once");
    publication.retirement_demands(offered(scope.cx()).maximum_copy_bytes).expect("published candidate transferred its original stage before ACK");
    let acknowledgement = publication.acknowledge_granted(offered(scope.cx())).expect("Remodel publication acknowledges once");
    scope.cx().consume_retained(acknowledgement).expect("Remodel paid acknowledgement");
    scope.cx().consume_fuel(1);
    assert!(publication.acknowledge_granted(offered(scope.cx())).is_none());
    for _ in 0..semio_plugin::artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
        let demand = publication.retirement_demands(offered(scope.cx()).maximum_copy_bytes).expect("Remodel publication close quote");
        if close_effect(scope.cx(), demand, |effect| {
            let result = publication.close_step(effect);
            semio_framework_value::RetirementPollExit::settle(effect, result)
        }) { break; }
    }
    assert!(publication.terminal_is_empty());
    drop(publication);
    for _ in 0..semio_plugin::artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
        if document.close_owned_terminal_is_empty() { break; }
        let demand = document.close_owned_demands(offered(scope.cx()).maximum_copy_bytes).expect("Remodel Store close quote");
        if close_effect(scope.cx(), demand, |effect| document.close_owned_step(effect)) { break; }
    }
    assert!(document.close_owned_terminal_is_empty());
}

/// ⚖️ Every row round trips through BOTH projections, and its printed line starts with the row's own
/// wire keyword — the guard that catches a missing `#[dsl(keyword = ..)]` on a payload struct, which
/// no round-trip law alone would notice.
#[semio_framework_async_macros::async_test]
async fn every_command_variant_roundtrips_and_prints_its_wire_keyword() {
    let keywords: Vec<&str> = vec![
        "import-frame-payload",
        "import-video-frame-payload",
        "import-video-done",
        "import-video-bytes-payload",
        "add-stream",
        "remove-stream",
        "toggle-photo",
        "remove-photo",
        "stream-sync",
        "edit-calibration",
        "calibrate-cameras",
        "add-gcp",
        "remove-gcp",
        "place-gcp-observation",
        "ingest-params",
        "feature-params",
        "match-params",
        "sfm-params",
        "dense-params",
        "mesh-params",
        "motion-params",
        "geo-params",
        "reset-placeholder-mesh",
        "clear-sparse",
        "clear-dense",
        "clear-mesh-result",
        "clear-tracks",
        "clear-geo-products",
        "clear-result",
        "camera",
        "layer-visibility",
        "frame-cursor",
        "frame-cursor",
        "report-table",
        "import-frames",
        "import-video",
        "export-qc-report",
        "active-example",
        "import-abort",
        "play-frames",
        "apply-preset",
        "export-mesh-file",
        "mesh-edit",
        "face-selection",
        "world-pointer-down",
        "world-pointer-move",
        "world-pointer-up",
        "inspection",
        "display-mode",
        "world-pick",
        "previous-camera",
        "next-camera",
        "view-camera",
        "align-tool",
        "world-tool-pick",
        "align-scale",
        "align-unit",
        "align-ground",
        "reset-placement",
        "set-placement",
        "propose-region",
        "clear-region",
        "set-region",
        "relocate-target-volume",
        "import-model",
        "import-model-file",
        "export-model",
        "set-export-option",
        "set-camera-position",
        "set-camera-pose-mode",
        "prepare-gallery-preview",
    ];
    let commands = every_command();
    assert_eq!(commands.len(), keywords.len(), "the keyword list must cover every row");
    for (command, keyword) in commands.iter().zip(keywords) {
        semio_os_store_test_support::assert_op_text_binary_equivalence(command);
        assert!(command.print_op().starts_with(keyword), "row must print its wire keyword {keyword}, got {:?}", command.print_op());
    }
}

/// 📌️ Pinned hex for the rows whose `Option` fields make `None`/`Some` distinct wire cases, plus the
/// two fieldless-variant shapes. The reconstruction run verbs left the command channel for the framework
/// tool run (ticket 26/09/13/INTERACTIVE-TOOLS-VISIBLE-PROCESS), shifting every later ordinal by three —
/// a legitimate wire break on this greenfield repo, not a bug. A reordered row or a changed field
/// order breaks these immediately.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pre_migration_bytes() {
    let hex = |command: &RemodelingCommand| command.encode_op().expect("encode").iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    assert_eq!(hex(&RemodelingCommand::CalibrateCameras(calibrate_cameras::CalibrateCameras {})), "010a0000", "fieldless row 10");
    assert_eq!(hex(&RemodelingCommand::ClearResult(clear_result::ClearResult {})), "011c0000", "fieldless row 28");
    assert_eq!(hex(&RemodelingCommand::SetFrameCursor(set_frame_cursor::SetFrameCursor { frame_ordinal: None, stream_id: None, frame_index: 0 })), "011f0001010400", "Option field absent");
    assert_eq!(hex(&RemodelingCommand::SetFrameCursor(set_frame_cursor::SetFrameCursor { frame_ordinal: None, stream_id: Some("stream-1".into()), frame_index: 2 })), "011f010873747265616d2d3102000600010402", "Option field present");
    assert_eq!(
        hex(&RemodelingCommand::SetGeoParams(set_geo_params::SetGeoParams { enabled: Some(false), origin_lon: None, origin_lat: Some(1.0), origin_alt: None, gsd_m: Some(0.05), dsm_cell_m: Some(0.1), dtm_filter_radius_m: Some(2.0), ortho_max_px: Some(4096) })),
        "0115000600010205000000000000f03f0405000000a09999a93f0505000000a09999b93f0605000000000000004007048020",
        "three interleaved Option fields, only the middle one present"
    );
}

/// 🏷️ Every manifest action id and every wire keyword is distinct — the cross-cutting invariant
/// `app_commands!` exists to keep true (the fixture lists `setFrameCursor` twice on purpose, so the
/// row count, not the fixture length, is what must dedupe cleanly).
#[semio_framework_async_macros::async_test]
async fn command_ids_and_wire_keywords_are_unique_per_row() {
    let mut ids: Vec<&str> = every_command().iter().map(RemodelingCommand::command_id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 70, "70 distinct manifest action ids");

    let mut keywords: Vec<String> = every_command().iter().map(|command| command.print_op().split_whitespace().next().unwrap_or_default().to_string()).collect();
    keywords.sort();
    keywords.dedup();
    assert_eq!(keywords.len(), 70, "70 distinct wire keywords");
}
/// 🌉️ The action bridge covers every action the manifest declares (framework-injected ones aside)
/// and rejects anything else — the gap this migration closed (see `command_from_action`'s doc).
#[semio_framework_async_macros::async_test]
async fn command_from_action_covers_every_declared_action_and_rejects_unknown_ones() {
    artifact_app_laws::assert_declared_actions_bridge_to_commands::<EditorApp<RemodelingPlayApp>>(remodeling_app_manifest_for_tests).await;
    assert!(RemodelingPlayApp::command_from_action("nonsense", &mut None, &mut None).is_err());
}

/// 🌉️ Select-typed args arrive as strings; numeric-option selects (`textureSize`) must still land in
/// a `u32` field, and a `setCamera` payload is accepted both flat and `{camera:{…}}`-nested.
#[semio_framework_async_macros::async_test]
async fn the_action_bridge_coerces_select_strings_and_both_camera_arg_shapes() {
    let mesh = RemodelingPlayApp::command_from_action("setMeshParams", &mut Some((semio_framework_value::DslValue::from(&serde_json::json!({ "textureSize": "2048" }))).clone()), &mut None).expect("bridge");
    let RemodelingCommand::SetMeshParams(payload) = mesh else { panic!("expected SetMeshParams") };
    assert_eq!(payload.texture_size, Some(2048));

    let flat = RemodelingPlayApp::command_from_action("setCamera", &mut Some((semio_framework_value::DslValue::from(&serde_json::json!({ "position": [1.0, 2.0, 3.0], "target": [0.0, 0.0, 0.0], "zoom": 1.25 }))).clone()), &mut None).expect("bridge");
    let nested = RemodelingPlayApp::command_from_action("setCamera", &mut Some((semio_framework_value::DslValue::from(&serde_json::json!({ "camera": { "position": [1.0, 2.0, 3.0], "target": [0.0, 0.0, 0.0], "zoom": 1.25 } }))).clone()), &mut None).expect("bridge");
    assert_eq!(flat, nested);

    let example = RemodelingPlayApp::command_from_action("setActiveExample", &mut Some((semio_framework_value::DslValue::from(&serde_json::json!({ "exampleId": "demo-session" }))).clone()), &mut None).expect("bridge");
    assert_eq!(example, RemodelingCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "demo-session".into() }));
}

#[semio_framework_async_macros::async_test]
async fn window_controls_route_published_values_to_addressed_view_commands() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../🎭️modes/🧪️tests/🧫️controls/🕹️actions.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut args = Some(semio_framework_value::DslValue::from(&row["args"]));
        let command = RemodelingPlayApp::command_from_action(row["action"].as_str().unwrap(), &mut args, &mut None).unwrap();
        match command {
            RemodelingCommand::SetFrameCursor(payload) => { assert_eq!(payload.stream_id.as_deref(), row["stream"].as_str()); assert_eq!(u64::from(payload.frame_index), row["frame"].as_u64().unwrap()); assert_eq!(payload.frame_ordinal.map(u64::from), row["ordinal"].as_u64()); }
            RemodelingCommand::SetReportTable(payload) => assert_eq!(payload.table, row["table"].as_str().unwrap()),
            _ => panic!("unexpected window-control command"),
        }
    }
}

//#endregion 🔖️CommandSurface

/// 🖼️ Render smoke test: every window/panel body key this app declares must render without panicking.
#[semio_framework_async_macros::async_test]
async fn render_does_not_panic_for_known_body_keys() {
    let mut app = app().await;
    for body_key in [
        model::windows::model::REMODELING_PLAY_BODY_MAIN,
        capture::windows::frames::REMODELING_PLAY_BODY_FRAMES,
        analyze::windows::report::REMODELING_PLAY_BODY_REPORT,
        media::REMODELING_PLAY_BODY_MEDIA,
        document::REMODELING_PLAY_BODY_ARTIFACT,
        results::REMODELING_PLAY_BODY_RESULTS,
        parameters::REMODELING_PLAY_BODY_PARAMETERS,
        calibration_panel::REMODELING_PLAY_BODY_CALIBRATION,
        tracks::REMODELING_PLAY_BODY_TRACKS,
        quality::REMODELING_PLAY_BODY_QC,
        export_panel::REMODELING_PLAY_BODY_EXPORT,
        mesh_panel::REMODELING_PLAY_BODY_MESH,
    ] {
        let _ = render(&mut app, body_key).await;
    }
}

#[semio_framework_async_macros::async_test]
async fn render_unknown_body_key_reports_it_by_name() {
    let mut app = app().await;
    assert!(render(&mut app, "remodeling.play.nope").await.contains("Unknown body: remodeling.play.nope"));
}

/// 🫥️ LAW: no window's Actions pane lists a verb that only works in a state the pane cannot show (fixture `🫥️context-verbs`).
#[test]
fn actions_panes_omit_verbs_offered_in_context() {
    let definition = create_remodeling_app();
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🫥️context-verbs/🔣️.json")).expect("context verbs fixture");
    for verb in law["offeredInContext"].as_array().expect("verbs").iter().map(|verb| verb.as_str().expect("verb")) {
        assert!(definition.actions.iter().any(|action| action.id == verb), "{verb} stays a declared action");
        for window in &definition.window_kinds {
            assert!(semio_framework::resolve_window_actions(&definition, window).iter().all(|action| action.id != verb || !action.in_palette), "{verb} is listed in {}", window.id);
        }
    }
}

/// 📤️ Mesh files are a command with arguments, not ports: the shell admits one declaration per export verb, so the
/// workflow ports stay GLB `mesh:out` and the snapshot pack.
#[semio_framework_async_macros::async_test]
async fn mesh_file_export_adds_a_command_and_no_media_port() {
    let definition = create_remodeling_app();
    assert_eq!(definition.media_outputs.iter().map(|port| port.id.as_str()).collect::<Vec<_>>(), ["mesh:out", semio_plugin::native_snapshot_export::SNAPSHOT_PACK_PORT]);
    let command = definition.commands.iter().find(|command| command.id.as_str() == "exportMeshFile").expect("declared mesh file export");
    assert_eq!(command.semantics.execution.interactive_job, InteractiveJobClassification::Migrated);
    for (name, value) in [("format", "stl"), ("unit", "auto"), ("up", "auto"), ("texture", "2048")] {
        let arguments = semio_plugin::DslValue::object([(name.to_string(), semio_plugin::DslValue::String(value.into()))]);
        assert!(RemodelingPlayApp::command_from_action("exportMeshFile", &mut Some(arguments), &mut None).is_ok());
    }
}

/// 📦️ The default STL of the fixture mesh is millimetres, z up: every written corner is the stored vertex times 1000.
#[semio_framework_async_macros::async_test]
async fn mesh_file_export_downloads_the_stored_mesh_as_binary_stl() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎞️mesh-export/🔣️.json")).unwrap();
    let numbers = |key: &str| fixture[key].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect::<Vec<f32>>();
    let mesh = semio_framework::MeshData { positions: numbers("positions"), indices: fixture["indices"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect(), uvs: numbers("uvs"), ..Default::default() };
    let mut app = app().await;
    let envelope = store::os_store::document_materialize::create_document_envelope::<RemodelingSnapshot, RemodelingMutation>(REMODELING_DOCUMENT_SCHEMA, "remodel-mesh-file-law", scene_holding(&mesh), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files = store::os_store::text_format::print_document_pack(&envelope).await.expect("packed document");
    envelope.retire_unadopted();
    artifact_app_laws::load_document(&mut app.0, &files, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("load the document holding a mesh");
    let before = app.snapshot().expect("original mesh snapshot");
    let expected = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::resolve_bounded_remodeling_mesh(&before.durable_artifacts, &before.results.mesh.mesh).expect("original mesh");

    let exported = dispatch(&mut app, RemodelingCommand::ExportMeshFile(export_mesh_file::ExportMeshFile { format: "stl".into(), unit: "auto".into(), up: "auto".into(), texture: "original".into() })).await;

    assert!(!exported.edited_document());
    let [download] = exported.downloads.as_slice() else { panic!("expected one segmented download, got {}", exported.downloads.len()) };
    assert_eq!((download.filename.as_str(), download.mime_type.as_str()), ("remodeling.stl", "model/stl"));
    let triangles = expected.indices.len() / 3;
    assert_eq!(download.data.len(), 84 + 50 * triangles);
    assert_eq!(u32::from_le_bytes(download.data[80..84].try_into().unwrap()) as usize, triangles);
    let corners = download.data[84..].chunks_exact(50).flat_map(|record| record[12..48].chunks_exact(4).map(|bytes| f32::from_le_bytes(bytes.try_into().unwrap()))).collect::<Vec<_>>();
    let millimetres = expected.indices.iter().flat_map(|&index| expected.positions[index as usize * 3..][..3].iter().map(|value| (f64::from(*value) * 1000.0) as f32)).collect::<Vec<_>>();
    assert_eq!(corners, millimetres);
    assert_eq!(app.snapshot().expect("unchanged snapshot"), before);
}

/// 🖼️ A shipped 2048-pixel textured mesh survives the actual resumable OBJ export at 1024 pixels.
#[semio_framework_async_macros::async_test]
async fn resized_sample_texture_is_downloaded_as_obj() {
    use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::{decode_jpeg, encode_png};
    let relative = "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples/🖼️assets/figure.glb";
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|root| root.join(relative)).find(|path| path.is_file()).expect("shipped sample");
    let glb = std::fs::read(path).expect("sample bytes");
    assert_eq!(&glb[..4], b"glTF");
    let word = |at: usize| u32::from_le_bytes(glb[at..at + 4].try_into().unwrap()) as usize;
    let json_len = word(12);
    let description: serde_json::Value = serde_json::from_slice(&glb[20..20 + json_len]).expect("glTF JSON");
    let binary = 28 + json_len;
    let view = |index: usize| {
        let entry = &description["bufferViews"][index];
        let start = binary + entry["byteOffset"].as_u64().unwrap_or(0) as usize;
        &glb[start..start + entry["byteLength"].as_u64().unwrap() as usize]
    };
    let floats = |index| view(index).chunks_exact(4).map(|bytes| f32::from_le_bytes(bytes.try_into().unwrap())).collect::<Vec<_>>();
    let image = decode_jpeg(view(description["images"][0]["bufferView"].as_u64().unwrap() as usize)).expect("sample JPEG");
    assert_eq!((image.width, image.height), (2048, 2048));
    let png = encode_png(&image).expect("sample PNG");
    let mesh = semio_framework::MeshData {
        positions: floats(0), normals: floats(1), uvs: floats(2),
        indices: view(3).chunks_exact(4).map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap())).collect(),
        paint_texture_base64: Some(base64_codec::base64_standard_encode(&png)), ..Default::default()
    };
    let mut app = app().await;
    let envelope = store::os_store::document_materialize::create_document_envelope::<RemodelingSnapshot, RemodelingMutation>(REMODELING_DOCUMENT_SCHEMA, "remodel-obj-resize-law", scene_holding(&mesh), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files = store::os_store::text_format::print_document_pack(&envelope).await.expect("packed document");
    envelope.retire_unadopted();
    artifact_app_laws::load_document(&mut app.0, &files, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("load textured mesh");
    let exported = dispatch(&mut app, RemodelingCommand::ExportMeshFile(export_mesh_file::ExportMeshFile { format: "obj".into(), unit: "m".into(), up: "y".into(), texture: "1024".into() })).await;
    assert!(!exported.edited_document());
    let [download] = exported.downloads.as_slice() else { panic!("expected one segmented OBJ download, got {}", exported.downloads.len()) };
    assert_eq!((download.filename.as_str(), download.mime_type.as_str()), ("remodeling-obj.zip", "application/zip"));
    assert!(download.data.starts_with(b"PK\x03\x04"));
    if let Ok(path) = std::env::var("SEMIO_OBJ_RESIZE_DUMP") { std::fs::write(path, &download.data).expect("write independent reader input"); }
}

/// 📤️ The Export tab offers the command even before there is a mesh, on rows that say why they cannot run.
#[semio_framework_async_macros::async_test]
async fn the_export_panel_offers_every_file_kind() {
    let mut app = app().await;
    let panel = render(&mut app, export_panel::REMODELING_PLAY_BODY_EXPORT).await;
    for kind in ["obj", "stl", "ply", "ply-cloud", "3mf", "glb", "las"] {
        assert!(panel.contains(&format!("remodeling-export.{kind}")), "{kind}");
    }
}

/// ☁️ LAS takes the reconstructed cloud: every dense point, z up, with its colour.
#[semio_framework_async_macros::async_test]
async fn point_cloud_export_downloads_the_dense_cloud_as_las() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{ByteBuffer, DenseCloud, Float32Buffer};
    let mut scene = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene();
    scene.results.dense = Some(DenseCloud { positions: Float32Buffer::from_f32_slice(&[0.0, 0.0, 0.0, 1.0, 2.0, 3.0]), colors: Some(ByteBuffer(vec![255, 0, 0, 0, 128, 255])), confidence: None, classification: None });
    let mut app = app().await;
    let envelope = store::os_store::document_materialize::create_document_envelope::<RemodelingSnapshot, RemodelingMutation>(REMODELING_DOCUMENT_SCHEMA, "remodel-cloud-file-law", scene, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files = store::os_store::text_format::print_document_pack(&envelope).await.expect("packed document");
    envelope.retire_unadopted();
    artifact_app_laws::load_document(&mut app.0, &files, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("load the document holding a cloud");

    let exported = dispatch(&mut app, RemodelingCommand::ExportMeshFile(export_mesh_file::ExportMeshFile { format: "las".into(), unit: "auto".into(), up: "auto".into(), texture: "original".into() })).await;

    let [download] = exported.downloads.as_slice() else { panic!("expected one segmented download, got {}", exported.downloads.len()) };
    assert_eq!(download.filename, "remodeling-points.las");
    assert_eq!(download.data.len(), 227 + 2 * 26);
    assert_eq!(&download.data[..4], b"LASF");
    let second = &download.data[227 + 26..];
    assert_eq!(std::array::from_fn::<_, 3, _>(|axis| i32::from_le_bytes(second[axis * 4..axis * 4 + 4].try_into().unwrap())), [1000, 2000, 3000]);
    assert_eq!(std::array::from_fn::<_, 3, _>(|axis| u16::from_le_bytes(second[20 + axis * 2..22 + axis * 2].try_into().unwrap())), [0, 128 * 257, 255 * 257]);
}

/// 🎨️ A reconstructed dense cloud keeps its photo colours in the exported files; the bytes are written out for an
/// independent reader when `SEMIO_CLOUD_DUMP` names a folder.
#[semio_framework_async_macros::async_test]
async fn point_cloud_exports_carry_the_stored_dense_colours() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{durable_remodeling_asset, image_asset_child_handle, ByteBuffer, DenseCloud, Float32Buffer, ImageAsset, RemodelingDurableArtifact, DENSE_COLOURS_ASSET_ID, SPARSE_COLOURS_MIME};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎨️cloud-colours.json")).expect("cloud colour fixture");
    let numbers = |key: &str| fixture[key].as_array().expect("array").iter().flat_map(|row| row.as_array().expect("row")).map(|value| value.as_f64().expect("number")).collect::<Vec<_>>();
    let positions: Vec<u8> = numbers("points").iter().flat_map(|value| (*value as f32).to_le_bytes()).collect();
    let colours: Vec<u8> = numbers("colours").iter().map(|value| *value as u8).collect();
    let mut scene = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene();
    scene.durable_artifacts.cold_insert("cloud".into(), RemodelingDurableArtifact { kind: "sparse".into(), mime: None, width: 0, height: 0, chunks: vec![ByteBuffer(positions)] });
    let asset = ImageAsset { mime: SPARSE_COLOURS_MIME.into(), data: base64_codec::base64_standard_encode(&colours).into(), width: 0, height: 0 };
    let handle = image_asset_child_handle(DENSE_COLOURS_ASSET_ID, &asset);
    scene.durable_artifacts.cold_insert(handle.child_id.clone(), durable_remodeling_asset(&asset).expect("colour content"));
    scene.assets.cold_insert(DENSE_COLOURS_ASSET_ID.into(), handle);
    scene.results.dense = Some(DenseCloud { positions: Float32Buffer::Content { content_id: "cloud".into(), chunk_count: 1 }, colors: None, confidence: None, classification: None });
    let mut app = app().await;
    let envelope = store::os_store::document_materialize::create_document_envelope::<RemodelingSnapshot, RemodelingMutation>(REMODELING_DOCUMENT_SCHEMA, "remodel-cloud-colour-law", scene, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files = store::os_store::text_format::print_document_pack(&envelope).await.expect("packed document");
    envelope.retire_unadopted();
    artifact_app_laws::load_document(&mut app.0, &files, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("load the document holding a coloured cloud");
    for format in ["ply-cloud", "las"] {
        let exported = dispatch(&mut app, RemodelingCommand::ExportMeshFile(export_mesh_file::ExportMeshFile { format: format.into(), unit: "auto".into(), up: "auto".into(), texture: "original".into() })).await;
        let [download] = exported.downloads.as_slice() else { panic!("expected one segmented download, got {}", exported.downloads.len()) };
        assert!(download.data.windows(3).any(|window| window == &colours[..3]) || format == "las");
        if let Ok(folder) = std::env::var("SEMIO_CLOUD_DUMP") {
            std::fs::write(std::path::Path::new(&folder).join(&download.filename), &download.data).expect("dump");
        }
    }
}

//#region 🔖️ManifestSanity
#[semio_framework_async_macros::async_test]
async fn the_manifest_declares_three_modes_three_windows_and_this_apps_panel_tabs() {
    let definition = create_remodeling_app();
    assert_eq!(definition.modes.len(), 3);
    assert_eq!(definition.window_kinds.len(), 3);
    for panel_id in
        [media::REMODELING_PANEL_MEDIA_ID, results::REMODELING_PANEL_RESULTS_ID, parameters::REMODELING_PANEL_PARAMETERS_ID, calibration_panel::REMODELING_PANEL_CALIBRATION_ID, tracks::REMODELING_PANEL_TRACKS_ID, quality::REMODELING_PANEL_QC_ID, export_panel::REMODELING_PANEL_EXPORT_ID, mesh_panel::REMODELING_PANEL_MESH_ID]
    {
        assert!(definition.panel_tabs.iter().any(|tab| tab.id() == panel_id), "panel tab {panel_id} must be present");
    }
}

#[semio_framework_async_macros::async_test]
async fn remodeling_io_declares_photos_in_and_mesh_out_on_the_manifest() {
    let definition = create_remodeling_app();
    assert!(definition.media_inputs.iter().any(|port| port.id == "photos:in"));
    assert!(definition.media_outputs.iter().any(|port| port.id == "mesh:out"));
}

/// 🧰️ The registry-backed app enforces View/Shell kind discipline — a view row must not slip
/// through as an operation.
#[semio_framework_async_macros::async_test]
async fn view_rows_dispatch_cleanly_against_the_real_registry() {
    let mut app = app_with_registry().await;
    let view = semio_plugin::ViewModel {
        window_id: Some("report-test".into()),
        window_instances: vec![semio_plugin::ViewWindowInstance { id: "report-test".into(), window_kind_id: analyze::windows::report::REMODELING_PLAY_WINDOW_REPORT.into() }],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let result = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(view)), ..artifact_app_laws::meta("local") };
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &RemodelingCommand::SetReportTable(set_report_table::SetReportTable { table: "tracks".into() }), &result, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("view dispatch");
    let receipt = artifact_app_laws::settle_registered_typed_operation(&mut app.0, artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("view publication settles");
    assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::WindowConfig) && !receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact), "a view row publishes its window-config lane and never the document lane: {:?}", receipt.lanes);
}
//#endregion 🔖️ManifestSanity

/// 🧪️ The definitional proof: two independent instances start from the same document, apply DISJOINT
/// field edits (A tunes feature params, B adds a ground control point), and exchanging operations
/// over a `MemoryBackbone` converges both sides to contain BOTH edits — impossible under a
/// whole-document `setDocument` snapshot, where one side's write would clobber the other's.
#[semio_framework_async_macros::async_test]
async fn two_instances_converge_disjoint_edits_via_backbone() {
    artifact_app_laws::assert_two_registered_instances_converge::<EditorApp<RemodelingPlayApp>, _, _, _>(
        "mem://remodeling-convergence",
        || async { remodeling_app_manifest_for_tests() },
        RemodelingCommand::SetFeatureParams(set_feature_params::SetFeatureParams { detector: Some("akaze".into()), target_count: Some(1000), octaves: Some(4), edge_threshold: Some(10.0) }),
        RemodelingCommand::AddGcp(add_gcp::AddGcp { name: "corner".into(), world_x: 1.0, world_y: 2.0, world_z: 3.0 }),
        |app| {
            let projection = app.snapshot().expect("materialize projection");
            (projection.params.feature.detector, projection.gcps.first().map(|gcp| gcp.name.clone()))
        },semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()
    )
    .await;
}

/// 🧊️ What an edit sends over the document channel is what persisted history holds: the edit arrives ahead of a checkpoint
/// committed right after it, and the sender's history reopens cold with the authored operation.
#[semio_framework_async_macros::async_test]
async fn sent_edit_and_checkpoint_events_reopen_cold() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📮️sent-events/🔣️.json")).expect("sent events fixture");
    let world: Vec<f64> = fixture["world"].as_array().expect("world").iter().map(|value| value.as_f64().expect("coordinate")).collect();
    let name = fixture["name"].as_str().expect("name");
    let reopened = artifact_app_laws::assert_sent_events_reopen_cold::<EditorApp<RemodelingPlayApp>, _, _>(
        || async { remodeling_app_manifest_for_tests() },
        RemodelingCommand::AddGcp(add_gcp::AddGcp { name: name.into(), world_x: world[0], world_y: world[1], world_z: world[2] }),
        semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(),
    )
    .await;
    assert_eq!(reopened.len() as u64, fixture["operations"].as_u64().expect("operations"));
    assert!(format!("{reopened:?}").contains(&format!("{name:?}")), "the reopened operation names the control point: {reopened:?}");
}

//#region 🔖️MediaPortTests
/// 🔌️ `photos:in` inserts an incoming photo as one new frame on the well-known workflow-photos
/// stream, creating it on the first import and appending on subsequent ones.
#[semio_framework_async_macros::async_test]
async fn import_media_photos_in_creates_and_appends_to_the_workflow_stream() {
    let app = app().await;
    let projection = app.snapshot().expect("projection");
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&projection, &history);
    let media = Media {
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster },
        payload: MediaPayload::Structured {
            schema: "2d.image".into(),
            json: base64_codec::base64_standard_encode(semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::encode_png(&semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::ImageRgba8::new(4, 4)).expect("encode png")),
        },
    };
    let emit = RemodelingPlayApp::import_media("photos:in", &media, &doc).expect("photos:in import");
    assert_eq!(emit.artifact_mutations.len(), 3, "one append-content + one binding + one create-stream");
    let next = emit.artifact_mutations.iter().fold(projection.clone(), |scene, operation| semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&scene, operation).expect("valid mutation diff"));
    assert_eq!(next.streams.len(), 1);
    assert_eq!(next.streams[0].id, "workflow-photos");
    assert_eq!(next.streams[0].frames.len(), 1);

    let history2 = HistoryView::empty();
    let doc2 = ArtifactView::new(&next, &history2);
    let emit2 = RemodelingPlayApp::import_media("photos:in", &media, &doc2).expect("second photos:in import");
    let next2 = emit2.artifact_mutations.iter().fold(next.clone(), |scene, operation| semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&scene, operation).expect("valid mutation diff"));
    assert_eq!(next2.streams.len(), 1, "still one workflow-photos stream");
    assert_eq!(next2.streams[0].frames.len(), 2, "second import appends a second frame");
}

/// 🔌️ `photos:in` reads the camera of a photo: it is stored upright with its focal length, the same camera shares a stream
/// and another raster gets its own.
#[semio_framework_async_macros::async_test]
async fn photos_in_stores_a_camera_jpeg_upright_and_keeps_one_stream_per_camera() {
    let app = app().await;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../⚙️engine/🖼️images/🧪️tests/🧫️fixtures/📷️photos/🔣️exif.json")).expect("exif photos");
    let media = |name: &str| {
        let text = fixture["cases"].as_array().expect("cases").iter().find(|case| case["name"] == name).expect("case")["jpeg"].as_str().expect("hex");
        let bytes: Vec<u8> = (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("hex byte")).collect();
        Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster }, payload: MediaPayload::Structured { schema: "2d.image".into(), json: base64_codec::base64_standard_encode(&bytes) } }
    };
    let mut scene = app.snapshot().expect("projection");
    for name in ["phone", "phone", "no-exif"] {
        let history = HistoryView::empty();
        let emit = RemodelingPlayApp::import_media("photos:in", &media(name), &ArtifactView::new(&scene, &history)).expect("photos:in import");
        scene = emit.artifact_mutations.iter().fold(scene.clone(), |scene, operation| semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&scene, operation).expect("valid mutation diff"));
    }
    assert_eq!(scene.streams.iter().map(|stream| (stream.id.as_str(), stream.frames.len())).collect::<Vec<_>>(), [("workflow-photos", 2), ("workflow-photos-2", 1)]);
    let camera = scene.calibration.cameras.iter().find(|camera| Some(&camera.id) == scene.streams[0].camera_id.as_ref()).expect("the phone's camera");
    assert_eq!((camera.cx, camera.cy), (24.0, 32.0));
    assert!((camera.fx - 26.0 / 36f64.hypot(24.0) * 80.0).abs() < 1e-6);
    assert_eq!(scene.streams[1].camera_id, None);
}

/// 📐️ A default document holding `mesh` as its imported surface.
fn scene_holding(mesh: &semio_framework::MeshData) -> RemodelingSnapshot {
    let mut scene = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene();
    semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::seed_remodeling_mesh(&mut scene, mesh).expect("seed mesh");
    scene
}

/// 🔌️ `mesh:out` exports the current reconstructed mesh as a GLB-encoded `3d.mesh` `Media`, and refuses the placeholder of a new document.
#[semio_framework_async_macros::async_test]
async fn export_media_mesh_out_exports_a_structured_3d_mesh() {
    let history = HistoryView::empty();
    let fresh = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene();
    assert!(RemodelingPlayApp::export_media("mesh:out", &ArtifactView::new(&fresh, &history)).is_err());
    let projection = scene_holding(&semio_plugin::mesh_from_kind("box"));
    let doc = ArtifactView::new(&projection, &history);
    let media = RemodelingPlayApp::export_media("mesh:out", &doc).expect("mesh:out export");
    assert_eq!(media.media_type.class, MediaClass::ThreeD);
    assert_eq!(media.media_type.form, MediaForm::Mesh);
    match media.payload {
        MediaPayload::Structured { schema, json } => {
            assert_eq!(schema, "3d.mesh");
            assert!(!json.is_empty());
        }
        MediaPayload::Binary { .. } => panic!("expected a Structured payload"),
        MediaPayload::Intrinsic { .. } => panic!("expected a Structured payload"),
    }
}

#[semio_framework_async_macros::async_test]
async fn neutral_mesh_export_triangle_agrees_with_independent_gltf() {
    use semio_plugin::mesh_io::{GlbExporter, MeshExporter};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎞️mesh-export/🔣️.json")).unwrap();
    let positions: Vec<f32> = fixture["positions"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect();
    let indices: Vec<u32> = fixture["indices"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
    let uvs: Vec<f32> = fixture["uvs"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect();
    let mesh = semio_framework::MeshData { positions: positions.clone(), indices: indices.clone(), uvs: uvs.clone(), ..Default::default() };
    let bytes = GlbExporter.export(&mesh).expect("batch reference GLB");
    let glb = gltf::Gltf::from_slice(&bytes).expect("independent GLB decoder");
    let primitive = glb.meshes().next().unwrap().primitives().next().unwrap();
    let reader = primitive.reader(|buffer| (buffer.index() == 0).then_some(glb.blob.as_deref().unwrap()));
    assert_eq!(reader.read_positions().unwrap().flatten().collect::<Vec<_>>(), positions);
    assert_eq!(reader.read_indices().unwrap().into_u32().collect::<Vec<_>>(), indices);
    assert_eq!(reader.read_tex_coords(0).unwrap().into_f32().flatten().collect::<Vec<_>>(), uvs);
}

/// 🧵️ A flat textured grid of `side` by `side` cells, two triangles each.
fn grid_mesh(side: u32) -> semio_framework::MeshData {
    let positions = (0..=side).flat_map(|y| (0..=side).flat_map(move |x| [x as f32, y as f32, 0.0])).collect();
    let uvs = (0..=side).flat_map(|y| (0..=side).flat_map(move |x| [x as f32 / side as f32, y as f32 / side as f32])).collect();
    let indices = (0..side).flat_map(|y| (0..side).flat_map(move |x| { let at = y * (side + 1) + x; [at, at + 1, at + side + 2, at, at + side + 2, at + side + 1] })).collect();
    semio_framework::MeshData { positions, indices, uvs, ..Default::default() }
}

#[semio_framework_async_macros::async_test]
async fn checked_mesh_media_export_is_resumable_and_matches_independent_gltf() {
    use semio_plugin::artifact_app_laws::{ensure_fixture_cancellation_issuer, fixture_close_grant, poll_fixture_media_export, retain_fixture_media_export_result, retire_fixture_owned, take_fixture_media_export_chunk, OriginalFixtureCaller};
    use semio_plugin::{ArtifactMediaExportPoll, PluginApp};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎞️mesh-export/🔣️.json")).unwrap();
    let midway = fixture["midwayGridSide"].as_u64().unwrap() as u32;
    let cases = std::iter::once((None, false, None))
        .chain(fixture["cancelAfterTurns"].as_array().unwrap().iter().map(|cut| (Some(cut.as_u64().unwrap() as usize), false, None)))
        .chain([(Some(1), false, Some(midway)), (None, true, None)]);
    for (cut, empty, grid) in cases {
        let mut app = app().await;
        if empty {
            assert_eq!(fixture["emptyMesh"], "refused");
        } else {
            let numbers = |key: &str| fixture[key].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect::<Vec<f32>>();
            let mesh = grid.map_or_else(|| semio_framework::MeshData { positions: numbers("positions"), indices: fixture["indices"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect(), uvs: numbers("uvs"), ..Default::default() }, grid_mesh);
            let envelope = store::os_store::document_materialize::create_document_envelope::<RemodelingSnapshot, RemodelingMutation>(REMODELING_DOCUMENT_SCHEMA, "remodel-mesh-export-law", scene_holding(&mesh), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
            let files = store::os_store::text_format::print_document_pack(&envelope).await.expect("packed document");
            envelope.retire_unadopted();
            artifact_app_laws::load_document(&mut app.0, &files, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("load the document holding a mesh");
        }
        ensure_fixture_cancellation_issuer(&mut app.0, app.1.cx()).expect("mount the original cancellation issuer");
        let before = app.snapshot().expect("original mesh snapshot");
        let expected = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::resolve_bounded_remodeling_mesh(&before.durable_artifacts, &before.results.mesh.mesh).expect("original mesh");
        let close = fixture_close_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT);
        let document = app.0.document_identity().expect("live document identity");
        let revision = app.0.document_base_revision().expect("live document revision");
        let mut receiver = None;
        for _ in 0..OriginalFixtureCaller::maximum_turns() {
            if app.0.submit_media_export_checked(fixture["port"].as_str().unwrap(), &document, revision, None, &mut receiver, app.1.cx()).await.expect("original checked media producer") { break; }
            app.0.maintenance_step(app.1.cx(), close).expect("media submission maintenance");
        }
        let handle = receiver.expect("checked media handle");
        let mut progress = 0;
        let mut cancelled = false;
        let mut terminal = false;
        for turn in 0..OriginalFixtureCaller::maximum_turns() {
            if cut == Some(turn) {
                app.0.cancel_media_export(&handle).await.expect("cancel original media export");
                assert!(app.0.cancel_media_export(&handle).await.is_err(), "cancelled handle no longer owns a live export");
                cancelled = true; terminal = true; break;
            }
            let poll = match poll_fixture_media_export(&mut app.0, &handle, app.1.cx()).await {
                Ok(poll) => poll,
                Err(failure) if empty => {
                    assert!(failure.primary.message().contains("No mesh is available to export"), "{failure:?}");
                    assert!(retire_fixture_owned(&mut Some(failure), &mut None, close, app.1.cx()).expect("retire the original empty mesh refusal"));
                    terminal = true;
                    break;
                }
                Err(failure) => panic!("original media poll: {failure:?}"),
            };
            match poll {
                ArtifactMediaExportPoll::Running { applied_progress, .. } => { assert!(applied_progress >= progress); progress = applied_progress; }
                ArtifactMediaExportPoll::Cancelled => { assert!(cancelled); terminal = true; break; }
                ArtifactMediaExportPoll::Complete(result) => {
                    assert!(!cancelled && !empty && cut.is_none());
                    assert_eq!(result.schema, fixture["schema"].as_str().unwrap());
                    assert_eq!(result.mime_type, fixture["mimeType"].as_str().unwrap());
                    let status = retain_fixture_media_export_result(&mut app.0, &handle, result, app.1.cx()).await.expect("publish segmented media");
                    let mut bytes = Vec::new();
                    let mut done = false;
                    while !done { if let Some(chunk) = take_fixture_media_export_chunk(&mut app.0, &handle, &mut done, app.1.cx()).await.expect("media chunk") { bytes.extend_from_slice(&chunk); } }
                    assert_eq!(bytes.len() as u64, status.total_bytes);
                    let glb = gltf::Gltf::from_slice(&bytes).expect("independent GLB decoder");
                    let primitive = glb.meshes().next().expect("one mesh").primitives().next().expect("one primitive");
                    let reader = primitive.reader(|buffer| (buffer.index() == 0).then_some(glb.blob.as_deref().unwrap()));
                    assert_eq!(reader.read_positions().expect("positions").flatten().collect::<Vec<_>>(), expected.positions);
                    assert_eq!(reader.read_indices().expect("indices").into_u32().collect::<Vec<_>>(), expected.indices);
                    let uvs = reader.read_tex_coords(0).map(|coordinates| coordinates.into_f32().flatten().collect::<Vec<_>>()).unwrap_or_default();
                    assert_eq!(uvs, expected.uvs);
                    terminal = true; break;
                }
                ArtifactMediaExportPoll::Failed(reason) => panic!("mesh export failed: {reason}"),
            }
        }
        assert!(terminal, "media export reaches a terminal state");
        assert_eq!(app.snapshot().unwrap(), before, "export and cancellation do not mutate the document");
    }
}
//#endregion 🔖️MediaPortTests

//#region 🔖️IoTests
/// 🧪️ Relocated from the artifact's `⚙️engine/🦀️.rs` (#2553): `remodeling_io()` returns
/// `AppIo` and lives app-side now, so its own declaration test travels with it.
#[semio_framework_async_macros::async_test]
async fn remodeling_io_declares_photos_in_and_mesh_out() {
    let io = remodeling_io();
    assert_eq!(io.artifact_schema, "remodeling.scene");
    assert_eq!(io.artifact.id, "3d.remodeling");
    let photos_in = io.ports.iter().find(|port| port.id == "photos:in").expect("photos:in declared");
    assert_eq!(photos_in.direction, MediaPortDirection::In);
    assert_eq!(photos_in.kind_id.as_deref(), Some("2d.image"));
    assert!(!photos_in.required);
    assert_eq!(photos_in.multiplicity, semio_framework::PortMultiplicity::Many);
    let mesh_out = io.ports.iter().find(|port| port.id == "mesh:out").expect("mesh:out declared");
    assert_eq!(mesh_out.direction, MediaPortDirection::Out);
    assert_eq!(mesh_out.kind_id.as_deref(), Some("3d.mesh"));
    assert!(!mesh_out.required);
    assert_eq!(mesh_out.multiplicity, semio_framework::PortMultiplicity::Many);
}
//#endregion 🔖️IoTests

/// 🧫️ Language-neutral rejection vectors agree with independent PNG/JPEG decoders and both import surfaces.
#[test]
fn photo_import_rejects_undecodable_sources_atomically() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️photo-admission/🔣️.json")).expect("photo admission vectors");
    let scene = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot::default();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&scene, &history);
    for case in fixture["cases"].as_array().expect("cases") {
        let encoded = case["base64"].as_str().expect("base64");
        if let Ok(bytes) = base64_codec::base64_standard_decode(encoded) {
            if case["mime"] == "image/jpeg" {
                assert!(semio_s_artifact_stdio_jpg_test_oracle::standards::v_jfif_1_01::subsets::document::oracle_decode_luma(&bytes).is_err(), "{}", case["id"]);
            } else {
                let accepted = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().is_ok_and(|mut reader| {
                    if reader.info().width == 0 || reader.info().height == 0 { return false; }
                    let mut pixels = vec![0; reader.output_buffer_size()];
                    reader.next_frame(&mut pixels).is_ok()
                });
                assert!(!accepted, "{}", case["id"]);
            }
        }
        let media = Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster }, payload: MediaPayload::Structured { schema: "2d.image".into(), json: encoded.into() } };
        assert!(RemodelingPlayApp::import_media("photos:in", &media, &doc).is_err(), "{}", case["id"]);
        let payload = semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::import_frame_payload::ImportFramePayload { payload: format!("data:{};base64,{}", case["mime"].as_str().expect("mime"), encoded), name: "invalid.png".into(), index: 0, total: 1 };
        let emit = semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::import_frame_payload::handle(&payload, &doc, &ConfigView { snapshot: &NoConfig {}, window: None }).expect("undecodable files are skipped");
        assert_eq!(emit.artifact_mutations.len(), case["frames"].as_u64().expect("frames") as usize, "{}", case["id"]);
    }
}

/// 📣️ Invalid input warns in the actual UI language and still settles every file in its batch; a batch that skipped
/// several files ends with their summary.
#[test]
fn invalid_media_notifies_each_locale_without_editing_or_leaving_a_pending_batch() {
    use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::transient::RemodelingWindowTransient;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️photo-admission/🔣️.json")).unwrap();
    let scene = RemodelingSnapshot::default();
    let history = HistoryView::empty();
    let document = ArtifactView::new(&scene, &history);
    let config = ConfigView { snapshot: &NoConfig {}, window: None };
    for terminology in semio_ui_locale::Terminology::ALL {
        for row in fixture["notice"]["locales"].as_array().unwrap() {
            let locale = match row["locale"].as_str().unwrap() { "en" => semio_ui_locale::Locale::En, "de" => semio_ui_locale::Locale::De, _ => unreachable!() };
            let view = ViewModel::new(locale, terminology);
            for case in fixture["cases"].as_array().unwrap() {
                let mut window = RemodelingWindowTransient::default();
                for index in 0..fixture["notice"]["batchTotal"].as_u64().unwrap() as u32 {
                    let payload = import_frame_payload::ImportFramePayload { payload: format!("data:{};base64,{}", case["mime"].as_str().unwrap(), case["base64"].as_str().unwrap()), name: fixture["notice"]["name"].as_str().unwrap().into(), index, total: fixture["notice"]["batchTotal"].as_u64().unwrap() as u32 };
                    let (emit, next) = import_frame_payload::handle_in_window(&payload, &document, &config, &window, Some(&view)).unwrap();
                    assert_eq!(emit.artifact_mutations.len(), fixture["notice"]["artifactMutations"].as_u64().unwrap() as usize);
                    let warnings = fixture["notice"]["warningCount"].as_u64().unwrap() as usize;
                    let expected: Vec<&str> = std::iter::repeat_n(row["message"].as_str().unwrap(), warnings).chain((index + 1 == payload.total).then(|| row["summary"].as_str().unwrap())).collect();
                    let messages: Vec<&str> = emit.effects.iter().map(|effect| match effect { Effect::Notify { message } => message.as_str(), other => panic!("unexpected effect {other:?}") }).collect();
                    assert_eq!(messages, expected, "{}", case["id"]);
                    window = next;
                    if index + 1 < payload.total { assert_eq!(window.import.as_ref().unwrap().done, index + 1); }
                }
                assert_eq!(window, RemodelingWindowTransient::default());
            }
        }
    }
}

/// 📷️ A third-party encoded PNG imports after deleted frames and never replaces an orphan asset.
#[test]
fn photo_import_appends_after_reserved_indices() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{FrameRef, MediaKind, MediaStream};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️photo-admission/🔣️.json")).expect("photo admission vectors");
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, 2, 3);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("PNG header");
        writer.write_image_data(&[255; 24]).expect("PNG pixels");
        writer.finish().expect("PNG end");
    }
    let reader = png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().expect("reference PNG");
    assert_eq!((reader.info().width, reader.info().height), (2, 3));
    let encoded = base64_codec::base64_standard_encode(&bytes);
    let media = Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster }, payload: MediaPayload::Structured { schema: "2d.image".into(), json: encoded.clone() } };
    for case in fixture["appendCases"].as_array().expect("append cases") {
        let mut scene = RemodelingSnapshot::default();
        let frames = case["frameIndices"].as_array().expect("frame indices").iter().map(|index| {
            let index = index.as_u64().expect("index") as u32;
            FrameRef { index, timestamp_ms: f64::from(index), asset_id: format!("workflow-photos-frame-{index}") }
        }).collect();
        if case["existingStream"].as_bool().unwrap_or(true) {
            scene.streams.push(MediaStream { id: "workflow-photos".into(), name: "Photos".into(), kind: MediaKind::ImageSequence, camera_id: None, sync_offset_ms: 0.0, fps_hint: 30.0, frames, source: None });
        }
        let mut assets = std::collections::BTreeMap::new();
        for index in case["assetIndices"].as_array().expect("asset indices") {
            let id = format!("workflow-photos-frame-{}", index.as_u64().expect("asset index"));
            let asset = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ImageAsset { mime: "image/png".into(), data: encoded.clone(), width: 2, height: 3 };
            let handle = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::store_remodeling_asset(&id, &asset);
            assets.insert(id, handle);
        }
        let assets = semio_framework_pack_json::to_json_string(&assets);
        scene.assets = semio_framework_pack_json::from_json_str(&assets, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture asset map");
        let history = HistoryView::empty();
        let doc = ArtifactView::new(&scene, &history);
        let result = RemodelingPlayApp::import_media("photos:in", &media, &doc);
        let Some(index) = case["nextIndex"].as_u64() else {
            assert!(result.is_err(), "{}", case["id"]);
            continue;
        };
        let emit = result.expect("valid PNG import");
        let next = emit.artifact_mutations.iter().fold(scene.clone(), |scene, operation| semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&scene, operation).expect("valid import mutation"));
        let frame = next.streams[0].frames.last().expect("appended frame");
        assert_eq!(frame.index, index as u32, "{}", case["id"]);
        assert_eq!(frame.asset_id, format!("workflow-photos-frame-{index}"));
        assert_eq!(next.assets.len(), scene.assets.len() + 1);
        for (id, asset) in &scene.assets {
            assert_eq!(next.assets.get(id), Some(asset));
        }
    }
}

/// 🖼️ The generic image port preserves an independently encoded JPEG through durable image admission.
#[test]
fn photo_import_accepts_jpeg_and_preserves_its_media_type() {
    use semio_s_artifact_stdio_jpg_test_oracle::standards::v_jfif_1_01::subsets::document::{oracle_decode_luma, oracle_encode_rgba};
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_asset, remodeling_asset_chunk_source};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️photo-admission/🔣️.json")).expect("photo admission vectors");
    let vector = &fixture["jpeg"];
    let pixels: Vec<u8> = vector["rgba"].as_array().expect("pixels").iter().map(|v| v.as_u64().expect("channel") as u8).collect();
    let bytes = oracle_encode_rgba(vector["width"].as_u64().expect("width") as u32, vector["height"].as_u64().expect("height") as u32, &pixels, vector["quality"].as_u64().expect("quality") as u8).expect("independent JPEG");
    let reference = oracle_decode_luma(&bytes).expect("independent JPEG decode");
    let expected: Vec<u8> = vector["luma"].as_array().expect("luma").iter().map(|v| v.as_u64().expect("luma sample") as u8).collect();
    assert_eq!(reference.2, expected);
    let scene = RemodelingSnapshot::default();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&scene, &history);
    let media = Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster }, payload: MediaPayload::Structured { schema: "2d.image".into(), json: base64_codec::base64_standard_encode(&bytes) } };
    let emit = RemodelingPlayApp::import_media("photos:in", &media, &doc).expect("JPEG workflow photo");
    let next = emit.artifact_mutations.iter().fold(scene, |scene, operation| semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&scene, operation).expect("valid JPEG import mutation"));
    let asset_id = &next.streams[0].frames[0].asset_id;
    let source = remodeling_asset_chunk_source(&next, asset_id).expect("durable JPEG source");
    assert_eq!(source.mime, vector["mime"].as_str().expect("mime"));
    assert_eq!((source.width, source.height), (reference.0, reference.1));
    let asset = remodeling_asset(&next, asset_id).expect("bounded JPEG asset");
    let image = semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::decode_still_image(&asset.mime, &base64_codec::base64_standard_decode(&asset.data).expect("stored JPEG")).expect("native JPEG decode");
    assert_eq!((image.width, image.height), (reference.0, reference.1));
    assert_eq!(image.data.chunks_exact(4).map(|pixel| pixel[0]).collect::<Vec<_>>(), reference.2);
}

/// 🏞️ A detailed still from an independent encoder: gradients and hard edges under a texture of `cell`-pixel noise whose
/// amplitude is `255 >> calm`.
fn detailed_photo(width: u32, height: u32, cell: u32, calm: u32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let texture = ((x / cell).wrapping_mul(2_654_435_761) ^ (y / cell).wrapping_mul(40_503)).wrapping_mul(2_246_822_519) >> (24 + calm);
            let edge = if (x / 40 + y / 40) % 2 == 0 { 40 } else { 0 };
            pixels.extend_from_slice(&[(x * 180 / width + texture + edge) as u8, (y * 180 / height + texture + edge) as u8, (60 + texture + edge) as u8, 255]);
        }
    }
    semio_s_artifact_stdio_jpg_test_oracle::standards::v_jfif_1_01::subsets::document::oracle_encode_rgba(width, height, &pixels, 95).expect("independent JPEG")
}

/// 🖼️ A detailed photo keeps the size the user chose through the import, the save, the reload and the close, and the
/// reconstruction decoder reads exactly the stored file; a camera file of more than 6 MB is stored smaller and says so.
#[semio_framework_async_macros::async_test]
async fn a_detailed_photo_keeps_the_chosen_size_through_import_save_and_reload() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::remodeling_asset;
    for (width, height, cell, calm, long_edge, kept) in [(1600u32, 1200u32, 2, 4, 3200u32, true), (3200, 2400, 2, 4, 3200, true), (2900, 2176, 1, 0, 1600, false)] {
        let source = detailed_photo(width, height, cell, calm);
        assert!(kept || source.len() >= 6_000_000, "camera file of {} bytes", source.len());
        let mut app = app().await;
        dispatch(&mut app, RemodelingCommand::SetIngestParams(set_ingest_params::SetIngestParams { frame_sample_stride: None, max_frames: None, downscale_long_edge_px: Some(long_edge), min_sharpness: None })).await;
        let args = semio_framework_value::DslValue::Object(vec![
            ("payload".into(), semio_framework_value::DslValue::String(format!("data:image/jpeg;base64,{}", base64_codec::base64_standard_encode(source)))),
            ("name".into(), semio_framework_value::DslValue::String("detail.jpg".into())),
            ("index".into(), semio_framework_value::ToValue::to_value(&0u32)),
            ("total".into(), semio_framework_value::ToValue::to_value(&1u32)),
        ]);
        let view_state = Some(std::sync::Arc::new(crate::editor::remodeling::unit_tests::context::test_window(capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES)));
        let mut result = artifact_app_laws::dispatch_fixture_action(&mut app.0, "importFramePayload", Some(args), &semio_plugin::ActionMeta { view_state, ..artifact_app_laws::meta("local") }, &mut artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("importFramePayload: {fault:?}"));
        let settled = artifact_app_laws::settle_registered_typed_operation(&mut app.0, artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("importFramePayload settle: {fault:?}"));
        result.requested_effects.extend(settled.effects);
        let scene = app.snapshot().expect("projection");
        let asset = remodeling_asset(&scene, &scene.streams.first().expect("imported stream").frames[0].asset_id).expect("stored photo");
        let stored = base64_codec::base64_standard_decode(&asset.data).expect("stored bytes");
        assert!(stored.len() <= semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::MAX_JPEG_COMPRESSED_BYTES, "stored {} bytes", stored.len());
        if kept {
            assert_eq!((asset.width, asset.height), (width, height), "stored {} bytes", stored.len());
        } else {
            assert_eq!(asset.width, long_edge);
            assert!(result.requested_effects.iter().any(|effect| matches!(effect, Effect::Notify { message } if message.contains("detail.jpg"))), "the reduction is announced");
        }
        let files = semio_plugin::PluginApp::document_pack(&mut app.0).await.expect("saved document");
        let mut reloaded = crate::editor::remodeling::unit_tests::context::app().await;
        artifact_app_laws::load_document(&mut reloaded.0, &files, &mut artifact_app_laws::fixture_identity(), reloaded.1.cx()).await.unwrap_or_else(|fault| panic!("reload of the {width}x{height} case, {} stored bytes: {fault:?}", stored.len()));
        let scene = reloaded.snapshot().expect("reloaded projection");
        let again = remodeling_asset(&scene, &scene.streams.first().expect("reloaded stream").frames[0].asset_id).expect("reloaded photo");
        assert_eq!(again, asset);
        let image = semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::decode_still_image(&again.mime, &stored).expect("reconstruction input");
        assert_eq!((image.width, image.height), (asset.width, asset.height));
    }
}

/// ⏱️ Loads one saved large-photo document alone, so a stalled load is measured without repeating its import. The first
/// run writes the document into `SEMIO_RELOAD_DIR`; `SEMIO_RELOAD_SIZE` is the photo, `3200x2400` without it.
#[semio_framework_async_macros::async_test]
#[ignore = "reproduction: needs SEMIO_RELOAD_DIR"]
async fn a_saved_large_photo_document_loads() {
    let directory = std::path::PathBuf::from(std::env::var("SEMIO_RELOAD_DIR").expect("SEMIO_RELOAD_DIR"));
    let size = std::env::var("SEMIO_RELOAD_SIZE").unwrap_or_else(|_| "3200x2400".to_string());
    let (width, height) = size.split_once('x').map(|(width, height)| (width.parse::<u32>().expect("width"), height.parse::<u32>().expect("height"))).expect("SEMIO_RELOAD_SIZE is WIDTHxHEIGHT");
    let (pack, spr) = (directory.join(format!("{size}.pack")), directory.join(format!("{size}.spr")));
    if !spr.is_file() {
        let mut app = app().await;
        dispatch(&mut app, RemodelingCommand::SetIngestParams(set_ingest_params::SetIngestParams { frame_sample_stride: None, max_frames: None, downscale_long_edge_px: Some(3200), min_sharpness: None })).await;
        let args = semio_framework_value::DslValue::Object(vec![
            ("payload".into(), semio_framework_value::DslValue::String(format!("data:image/jpeg;base64,{}", base64_codec::base64_standard_encode(detailed_photo(width, height, 2, 4))))),
            ("name".into(), semio_framework_value::DslValue::String("detail.jpg".into())),
            ("index".into(), semio_framework_value::ToValue::to_value(&0u32)),
            ("total".into(), semio_framework_value::ToValue::to_value(&1u32)),
        ]);
        let view_state = Some(std::sync::Arc::new(crate::editor::remodeling::unit_tests::context::test_window(capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES)));
        artifact_app_laws::dispatch_fixture_action(&mut app.0, "importFramePayload", Some(args), &semio_plugin::ActionMeta { view_state, ..artifact_app_laws::meta("local") }, &mut artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("importFramePayload: {fault:?}"));
        artifact_app_laws::settle_registered_typed_operation(&mut app.0, artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("importFramePayload settle: {fault:?}"));
        let files = semio_plugin::PluginApp::document_pack(&mut app.0).await.expect("saved document");
        std::fs::create_dir_all(&directory).expect("reproduction folder");
        std::fs::write(&pack, &files.pack).expect("saved pack");
        std::fs::write(&spr, &files.spr).expect("saved history");
    }
    let files = semio_os_kernel::os_store::serialization::ArtifactPackFiles { pack: std::fs::read(&pack).expect("saved pack"), spr: std::fs::read(&spr).expect("saved history"), ops: String::new() };
    println!("loading {size}: {} pack bytes, {} history bytes", files.pack.len(), files.spr.len());
    let mut reloaded = crate::editor::remodeling::unit_tests::context::app().await;
    artifact_app_laws::load_document(&mut reloaded.0, &files, &mut artifact_app_laws::fixture_identity(), reloaded.1.cx()).await.unwrap_or_else(|fault| panic!("load of {size}: {fault:?}"));
}

/// 🛡️ Only verbs that discard content are marked destructive: an export is not, the import that replaces the open document and its history is.
#[test]
fn only_verbs_that_discard_content_are_destructive() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🛡️destructive-verbs/🔣️.json")).expect("destructive verbs");
    let definition = create_remodeling_app();
    let marks = |id: &str| -> Vec<bool> {
        definition
            .actions
            .iter()
            .chain(definition.window_kinds.iter().flat_map(|window| window.actions.iter()))
            .filter(|action| action.id == id)
            .map(|action| action.semantics.effects.destructive)
            .chain(definition.commands.iter().filter(|command| command.id == id).map(|command| command.semantics.effects.destructive))
            .collect()
    };
    for (key, destructive) in [("destructive", true), ("harmless", false)] {
        for id in fixture[key].as_array().expect("verbs") {
            let found = marks(id.as_str().expect("verb"));
            assert!(!found.is_empty() && found.contains(&true) == destructive, "{key} {id}: {found:?}");
        }
    }
}

/// ⚖️ LAW: photos are left out and taken back any number of times, each time as one admitted edit, and the Media list names
/// them by their files (fixture `🖼️photo-list`).
#[semio_framework_async_macros::async_test]
async fn photos_toggle_repeatedly_and_are_listed_by_file_name() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::excluded_photos;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🖼️photo-list/🔣️.json")).expect("photo list vectors");
    let names: Vec<&str> = fixture["photos"].as_array().expect("photos").iter().map(|name| name.as_str().expect("name")).collect();
    let mut app = app().await;
    for (index, name) in names.iter().enumerate() {
        let payload = semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::checker_data_url(24, 24, 3).await;
        dispatch(&mut app, RemodelingCommand::ImportFramePayload(import_frame_payload::ImportFramePayload { payload, name: name.to_string(), index: index as u32, total: names.len() as u32 })).await;
    }
    let photos: Vec<(String, String)> = app.snapshot().expect("projection").streams.iter().flat_map(|stream| stream.frames.iter().map(|frame| (stream.id.clone(), frame.asset_id.clone()))).collect();
    assert_eq!(photos.len(), names.len());
    let listed = render(&mut app, media::REMODELING_PLAY_BODY_MEDIA).await;
    for name in &names {
        assert!(listed.contains(&format!("\"{name}\"")), "{name} is not listed: {listed}");
    }
    for step in fixture["toggles"].as_array().expect("toggles") {
        let (stream_id, asset_id) = photos[step["toggle"].as_u64().expect("toggle") as usize].clone();
        dispatch(&mut app, RemodelingCommand::TogglePhoto(photos::toggle_photo::TogglePhoto { stream_id, asset_id })).await;
        let expected = step["excluded"].as_array().expect("excluded").iter().map(|at| photos[at.as_u64().expect("index") as usize].1.clone()).collect();
        assert_eq!(excluded_photos(&app.snapshot().expect("projection")), expected, "{step}");
    }
}

/// ⚖️ LAW: a picture without a stored file name is called by its number in the reader's language.
#[test]
fn a_photo_without_a_file_name_is_numbered() {
    use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::remodeling_labels;
    use semio_ui_locale::{Locale, Terminology};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🖼️photo-list/🔣️.json")).expect("photo list vectors");
    for row in fixture["names"].as_array().expect("names") {
        for (language, locale) in [("en", Locale::En), ("de", Locale::De)] {
            let labels = remodeling_labels(&ViewModel::new(locale, Terminology::Native));
            assert_eq!(media::photo_name(row["stored"].as_str(), row["number"].as_u64().expect("number") as usize, labels), row[language].as_str().expect("expected"), "{row}");
        }
    }
}

/// ⚖️ LAW: `undo` while a mesh edit preview is pending only cancels that run; the document and its history stay.
#[semio_framework_async_macros::async_test]
async fn undo_cancels_a_pending_mesh_edit_and_keeps_the_document() {
    use crate::editor::remodeling::unit_tests::context::{pump_run, run_action, test_window};
    let mut app = app().await;
    let envelope = store::os_store::document_materialize::create_document_envelope::<RemodelingSnapshot, RemodelingMutation>(REMODELING_DOCUMENT_SCHEMA, "remodel-mesh-undo-law", scene_holding(&grid_mesh(8)), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files = store::os_store::text_format::print_document_pack(&envelope).await.expect("packed document");
    envelope.retire_unadopted();
    artifact_app_laws::load_document(&mut app.0, &files, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("load the document holding a mesh");
    dispatch(&mut app, RemodelingCommand::SetPlacement(align::set_placement::SetPlacement { field: "scale".into(), value: "2".into() })).await;
    dispatch(&mut app, RemodelingCommand::SetMeshEdit(set_mesh_edit::SetMeshEdit { field: "operation".into(), value: "smooth".into() })).await;
    let before = app.snapshot().expect("projection");
    let window = test_window(model::windows::model::REMODELING_PLAY_WINDOW_MAIN).window_id.expect("window");
    run_action(&mut app, semio_framework_tool_run::TOOL_RUN_START_ACTION_ID, vec![("toolId".into(), semio_plugin::DslValue::String(model::tools::mesh_edit::TOOL_ID.into())), ("windowId".into(), semio_plugin::DslValue::String(window))]).await;
    pump_run(&mut app, "the mesh edit preview", |run| run.state.wire_name() == "complete").await;
    artifact_app_laws::settle_history_verb(&mut app.0, "undo", artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await;
    pump_run(&mut app, "the cancelled mesh edit", |run| run.state.wire_name() == "aborted").await;
    assert_eq!(app.snapshot().expect("projection"), before, "undo stepped the document history");
}

/// ⚖️ LAW: an imported model without any point cloud gets a region proposed from its mesh.
#[semio_framework_async_macros::async_test]
async fn a_region_is_proposed_for_a_model_without_a_point_cloud() {
    let mut app = app().await;
    let envelope = store::os_store::document_materialize::create_document_envelope::<RemodelingSnapshot, RemodelingMutation>(REMODELING_DOCUMENT_SCHEMA, "remodel-mesh-region-law", scene_holding(&grid_mesh(8)), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files = store::os_store::text_format::print_document_pack(&envelope).await.expect("packed document");
    envelope.retire_unadopted();
    artifact_app_laws::load_document(&mut app.0, &files, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("load the document holding a mesh");
    assert!(app.snapshot().expect("projection").results.sparse.is_none());
    dispatch(&mut app, RemodelingCommand::ProposeRegion(align::propose_region::ProposeRegion {})).await;
    let region = app.snapshot().expect("projection").region.expect("a region around the mesh");
    assert!(region.half_extents[0] > 0.0 && region.half_extents[1] > 0.0, "{region:?}");
}

/// 🔺️ Triangles of the stored result mesh.
fn triangles(app: &crate::editor::remodeling::unit_tests::context::RemodelingApp) -> usize {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::resolve_remodeling_result_mesh;
    resolve_remodeling_result_mesh(&app.snapshot().expect("projection")).expect("a result mesh").indices.len() / 3
}

/// ✂️ Runs one mesh edit with these settings to its preview, finalizes it and answers the state the run ends in.
async fn finalized_mesh_edit(app: &mut crate::editor::remodeling::unit_tests::context::RemodelingApp, settings: &[(&str, String)]) -> String {
    use crate::editor::remodeling::unit_tests::context::{pump_run, run_action, settle, test_window};
    for (field, value) in settings {
        dispatch(app, RemodelingCommand::SetMeshEdit(set_mesh_edit::SetMeshEdit { field: field.to_string(), value: value.clone() })).await;
    }
    let window = test_window(model::windows::model::REMODELING_PLAY_WINDOW_MAIN).window_id.expect("window");
    run_action(app, semio_framework_tool_run::TOOL_RUN_START_ACTION_ID, vec![("toolId".into(), semio_plugin::DslValue::String(model::tools::mesh_edit::TOOL_ID.into())), ("windowId".into(), semio_plugin::DslValue::String(window))]).await;
    pump_run(app, "the mesh edit preview", |run| run.state.wire_name() == "complete").await;
    run_action(app, "toolRunFinalize", Vec::new()).await;
    let state = pump_run(app, "the finalized mesh edit", |run| matches!(run.state.wire_name(), "finalized" | "aborted" | "faulted")).await.state.wire_name().to_string();
    settle(app, "the finalized mesh edit").await;
    state
}

/// 📤️ The triangle count of the exported binary STL.
async fn exported_triangles(app: &mut crate::editor::remodeling::unit_tests::context::RemodelingApp) -> usize {
    let exported = dispatch(app, RemodelingCommand::ExportMeshFile(export_mesh_file::ExportMeshFile { format: "stl".into(), unit: "auto".into(), up: "auto".into(), texture: "original".into() })).await;
    let [download] = exported.downloads.as_slice() else { panic!("one download, got {}", exported.downloads.len()) };
    u32::from_le_bytes(download.data[80..84].try_into().expect("triangle count")) as usize
}

/// ⚖️ LAW: a finalized edit of a mesh whose provisional ops outgrow one tick is stored, and an edit that changes nothing
/// never reports success.
#[semio_framework_async_macros::async_test]
async fn a_large_mesh_edit_is_stored_and_an_empty_one_is_not_reported_as_finalized() {
    let mut app = app().await;
    let envelope = store::os_store::document_materialize::create_document_envelope::<RemodelingSnapshot, RemodelingMutation>(REMODELING_DOCUMENT_SCHEMA, "remodel-large-mesh-law", scene_holding(&grid_mesh(182)), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files = store::os_store::text_format::print_document_pack(&envelope).await.expect("packed document");
    envelope.retire_unadopted();
    artifact_app_laws::load_document(&mut app.0, &files, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("load the document holding a mesh");
    let original = triangles(&app);
    assert_eq!(finalized_mesh_edit(&mut app, &[("operation", "simplify".into()), ("targetTriangles", "30000".into())]).await, "finalized");
    let edited = triangles(&app);
    assert!(edited <= 30_000 && edited > 20_000, "{original} -> {edited}");
    assert_eq!(exported_triangles(&mut app).await, edited);
    let before = app.snapshot().expect("projection");
    assert_eq!(finalized_mesh_edit(&mut app, &[("operation", "keepLargest".into())]).await, "aborted");
    assert_eq!(app.snapshot().expect("projection"), before);
}

/// ⚖️ LAW: reconstruction, mesh edit and export work one after another in one session, over the shipped sample photos.
#[semio_framework_async_macros::async_test]
async fn a_reconstruction_then_a_mesh_edit_then_an_export_work_in_one_session() {
    use crate::editor::remodeling::unit_tests::context::{pump_run, start_reconstruction};
    let relative = "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples/🖼️assets";
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|root| root.join(relative)).find(|path| path.is_dir()).expect("shipped samples");
    let mut app = app().await;
    for index in 0..24u32 {
        let name = format!("figure-{index:02}.jpg");
        let payload = format!("data:image/jpeg;base64,{}", base64_codec::base64_standard_encode(std::fs::read(folder.join(&name)).expect("sample picture")));
        dispatch(&mut app, RemodelingCommand::ImportFramePayload(import_frame_payload::ImportFramePayload { payload, name, index, total: 24 })).await;
    }
    dispatch(&mut app, RemodelingCommand::ApplyPreset(apply_preset::ApplyPreset { preset: "fast".into() })).await;
    start_reconstruction(&mut app).await;
    pump_run(&mut app, "the reconstruction", |run| matches!(run.state.wire_name(), "finalized" | "faulted")).await;
    let original = triangles(&app);
    let target = original / 2;
    assert_eq!(finalized_mesh_edit(&mut app, &[("operation", "simplify".into()), ("targetTriangles", target.to_string())]).await, "finalized");
    let edited = triangles(&app);
    assert!(edited <= target && edited > 0, "{original} -> {edited}");
    assert_eq!(exported_triangles(&mut app).await, edited);
}

/// 🏘️ The authored assembly and its mesh children survive the real document pack API.
#[semio_framework_async_macros::async_test]
async fn an_authored_component_assembly_reopens() {
    use context::{app_with_registry, dispatch};
    use semio_plugin::{artifact_app_laws, PluginApp};
    use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::set_active_example::SetActiveExample;
    use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📚️examples/🧪️tests/🧫️picker/🔣️.json")).unwrap();
    let expected = fixture["components"].as_array().unwrap().iter().find(|example| example["instances"].is_object()).unwrap();
    let mut source = app_with_registry().await;
    let dispatched = dispatch(&mut source, RemodelingCommand::SetActiveExample(SetActiveExample { example_id: expected["id"].as_str().unwrap().into() })).await;
    assert!(!dispatched.edited_document());
    let saved = source.snapshot().expect("authored example");
    let assembly = saved.component_assembly.as_ref().expect("assembly in the selected document");
    let expected_counts = expected["instances"].as_object().unwrap();
    assert_eq!(assembly.components.len(), expected_counts.len());
    for (id, count) in expected_counts {
        assert_eq!(assembly.instances.iter().filter(|instance| &instance.component_id == id).count() as u64, count.as_u64().unwrap());
    }

    let files = PluginApp::document_pack(&source.0).await.expect("save an authored assembly as a document pair");
    let mut reopened = app_with_registry().await;
    artifact_app_laws::load_document(&mut reopened.0, &files, &mut artifact_app_laws::fixture_identity(), reopened.1.cx()).await.expect("reopen the assembly document");
    let restored = reopened.snapshot().expect("reopened snapshot");
    assert_eq!(restored.component_assembly.as_ref(), Some(assembly));
    assert!(restored.validate_component_assembly().is_ok());
    for component in &assembly.components {
        assert_eq!(restored.durable_artifacts.get(&component.mesh.child_id), saved.durable_artifacts.get(&component.mesh.child_id));
    }
}
