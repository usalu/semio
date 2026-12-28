//! 🔌️ Mounted end-to-end journeys (ticket 26/08/29/LOWPOLY-END-TO-END-COMMANDS-IO-AND-MUTATIONS, 2026-09-17):
//! a registry-backed, instance-bound app driven through the SAME string action lane the React shell uses
//! (`handle_action` → `command_from_action` → retained job → settle), so the arg bridge, the mesh-domain
//! selection, the persisted mesh content and undo are exercised together rather than per unit.

extern crate semio_os_kernel as protocol;
#[path = "../🧰️support/🦀️.rs"]
mod context;

use semio_s_artifact_lowpoly_lowpoly_editor::*;
use semio_s_artifact_lowpoly_lowpoly_commands::{paint::LowpolyPaintTick, paint::lowpoly_paint_tick};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::lowpoly_paint_drive;
use semio_s_artifact_lowpoly_lowpoly_mut_paint::{apply_paint_stroke::ApplyPaintStroke, edit_paint_layer::EditPaintLayer};
use semio_framework_tool_machine::GesturePhase;
use semio_framework_artifact_reference::io::text::artifact_reference::ArtifactReferenceText;
use semio_s_artifact_lowpoly_lowpoly_commands::{add_primitive, camera, chrome, engagement, document, media, mesh_edit, object, paint, patch_object, selection, sun, transform, utility, uv};
use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, SetActiveObjectEdit, SetPaintUtilityEdit, SetUtilityParamsEdit, SetPaintColorEdit, SetEngagementInputEdit, SetSunEdit};
use semio_s_artifact_lowpoly_lowpoly_modes::{self as edit, editor::lowpoly::modes::paint as paint_mode};
use semio_s_artifact_lowpoly_lowpoly_panels::{catalogue as catalogue_panel, document as document_panel, inspection as inspection_panel, layers as layers_panel};
use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::session::LowpolyScratch, editor::lowpoly::session::LowpolyTransient, editor::lowpoly::session::LowpolyTransientMutation};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels;
use semio_s_artifact_lowpoly_lowpoly_view::{resolve_active_object_id, selection_from_interaction, selection_from_state, utility_param_f64, LowpolyView, MESH_GRANULARITY_OBJECT, MESH_INTERACTION_DOMAIN};
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::artifact_kind, snapshot::LowpolyObject, snapshot::LowpolySnapshot, snapshot::LOWPOLY_DOCUMENT_SCHEMA};
use protocol::Mutation;
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory, ToolJobFactoryError};
use semio_framework_job::InteractiveJobCloseStep;
use semio_plugin::app::{ArtifactOwnedToolJobContext, InteractionView};
use semio_plugin::retained_command::{ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDescriptor;
use semio_plugin::ActionRef;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::EphemeralEmit;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_ui_locale::LabelText;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::MergeMode;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::UtilityCategory;
use semio_plugin::UtilityDefinition;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowEngagementInput;
use semio_plugin::WindowEngagementOption;
use semio_plugin::WindowEngagementPossible;
use semio_plugin::WindowEngagementStatus;
use semio_plugin::WindowMeasure;
use std::collections::HashMap;
use pack::snapshot::ArtifactPack;
use semio_framework_2d_compute::EngineHandles;
use camera::set_camera;
use chrome::toggle_show_edges;
use engagement::{engagement_input, engagement_submit};
use document::{replace_snapshot_json, set_snapshot_json};
use media::{export_mesh, import_mesh_file, load_mesh_request};
use object::{delete_selection, duplicate_object};
use mesh_edit::{bevel, decimate, dissolve, extrude, flip_faces, inset, loop_cut, merge, mirror, snap, subdivide, toggle_smooth, triangulate};
use paint::{add_paint_layer, canvas_pointer_down, canvas_pointer_move, canvas_pointer_up, fill_bucket, paint_at, paint_fill, paint_layer, paint_sample, paint_stroke};
use selection::{set_active_object, set_active_paint_layer};
use sun::{set_sun_azimuth, set_sun_elevation, set_sun_intensity, toggle_sun};
use transform::{rotate_selection, scale_selection, translate_selection};
use utility::set_utility_param;
use uv::{clear_seam, mark_uv_seam, unwrap_active};
use semio_plugin::InteractionRef;
use crate::context::{act, app_with_registry, LowpolyApp};

type Mounted = LowpolyApp;

/// 🔌️ The shared unit-test harness IS the mounted harness: registry-backed, instance-bound, settling
/// through the same loop, closing its stores on drop.
fn mounted() -> Mounted {
    ::semio_framework_async::poll::resolve_ready(app_with_registry())
}

fn select(targets: &[(&str, &str)]) -> serde_json::Value {
    let targets: Vec<serde_json::Value> = targets.iter().map(|(granularity, id)| serde_json::json!({ "granularity": granularity, "id": id })).collect();
    serde_json::json!({ "domainId": MESH_INTERACTION_DOMAIN, "targets": serde_json::to_string(&targets).expect("targets"), "merge": "replace", "method": "pick" })
}

fn object(app: &Mounted, id: &str) -> LowpolyObject {
    app.0.snapshot().expect("snapshot").objects.iter().find(|object| object.id == id).cloned().unwrap_or_else(|| panic!("object {id} missing"))
}

fn face_count(object: &LowpolyObject) -> usize {
    object.mesh_state.as_ref().expect("persisted managed mesh").clone().into_mesh().expect("managed mesh loads").face_count()
}

/// 💾️ The mounted edit survives the owning codecs and independent JSON parser, then undo and redo restore exact geometry.
#[semio_framework_async_macros::async_test]
async fn managed_edit_persistence_and_history_follow_the_neutral_contract() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("workflows.json")).expect("journey contract");
    let id = contract["objectId"].as_str().unwrap();
    let mut app = mounted();
    let before = object(&app, id);
    act(&mut app, "interactionSelect", select(&[("face", contract["faceId"].as_str().unwrap())])).await;
    act(&mut app, contract["action"].as_str().unwrap(), contract["arguments"].clone()).await;
    let snapshot = app.0.snapshot().expect("edited snapshot");
    let edited = object(&app, id);
    let packed = LowpolySnapshot::decode_pack(&snapshot.encode_pack()).expect("persisted pack reloads");
    let json = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::lowpoly_json_encode(&snapshot);
    let oracle: serde_json::Value = serde_json::from_str(&json).expect("independent JSON parser");
    let oracle_json = serde_json::to_string(&oracle).expect("independent JSON writer");
    let reloaded: LowpolySnapshot = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::lowpoly_json_decode(&oracle_json).expect("independent JSON reloads");
    let loaded = semio_s_artifact_lowpoly_lowpoly_view::build_doc(&packed, &LowpolyConfig::default(), &LowpolyScratch::default()).expect("persisted geometry opens with fresh scratch");
    assert_eq!(loaded.snapshot().objects[0].mesh_state, edited.mesh_state);
    act(&mut app, "undo", serde_json::json!({})).await;
    let undone = object(&app, id);
    act(&mut app, "redo", serde_json::json!({})).await;
    let redone = object(&app, id);
    let observed = serde_json::json!({
        "geometryChanged": edited.mesh_state != before.mesh_state,
        "literalSourceChanged": edited.mesh_content != before.mesh_content,
        "packRoundtripEqual": packed == snapshot,
        "jsonOracleRoundtripEqual": reloaded == snapshot,
        "undoRestoresGeometry": undone.mesh_state == before.mesh_state,
        "redoRestoresGeometry": redone.mesh_state == edited.mesh_state
    });
    assert_eq!(observed, contract["expect"]);
}

/// ✂️ Face pick → extrude → undo → extrude again: geometry lives in the document, so undo restores the
/// boot mesh and the next edit still runs (it used to fail closed as `StaleMeshWorkspace`, a silent no-op).
/// The second extrude repeats the FIRST one exactly (same face, same distance) — the react playground
/// does that with the default distance, and `mesh_edit` used to diff the result against the scratch
/// transient's undone mesh, see no change and land nothing (2026-09-17).
#[semio_framework_async_macros::async_test]
async fn face_pick_extrude_undo_and_extrude_again() {
    let mut app = mounted();
    let before = object(&app, "obj-1");
    assert!(before.mesh_state.is_some(), "the boot mesh persists managed geometry");
    let boot_faces = face_count(&before);
    assert!(boot_faces > 6, "concrete forest boot mesh: {boot_faces}");
    act(&mut app, "interactionSelect", select(&[("face", "lowpoly-document.obj-1.face.0")])).await;
    act(&mut app, "extrude", serde_json::json!({ "extrudeDistance": 0.5 })).await;
    let extruded = object(&app, "obj-1");
    assert!(face_count(&extruded) > boot_faces, "extrude adds side faces: {}", face_count(&extruded));
    assert_ne!(extruded.mesh, before.mesh, "the mesh handle follows the content");
    act(&mut app, "undo", serde_json::json!({})).await;
    let undone = object(&app, "obj-1");
    assert_eq!(undone.mesh, before.mesh, "undo restores the prior handle");
    assert_eq!(face_count(&undone), boot_faces, "undo restores the prior geometry");
    act(&mut app, "extrude", serde_json::json!({ "extrudeDistance": 0.5 })).await;
    let again = object(&app, "obj-1");
    assert!(face_count(&again) > boot_faces, "a mesh edit after undo still applies");
    assert_eq!(again.mesh, extruded.mesh, "the repeated extrude lands the identical geometry again");
}


#[semio_framework_async_macros::async_test]
async fn artifact_face_action_edits_its_captured_mesh_and_undoes_in_one_step() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪞️face-row-target/🔣️.json")).unwrap();
    let mut app = mounted();
    act(&mut app, "addPrimitive", serde_json::json!({ "kind": "plane" })).await;
    let snapshot = app.0.snapshot().expect("two mesh owners");
    let active_id = snapshot.objects[0].id.clone();
    let row_id = snapshot.objects[1].id.clone();
    let active_before = object(&app, &active_id);
    let row_before = object(&app, &row_id);
    let revision = row_before.mesh.as_ref().unwrap().child_id.clone();
    let picked_id = semio_s_artifact_lowpoly_lowpoly_view::document_object_row_id(&active_id);
    act(&mut app, "interactionSelect", select(&[("object", &picked_id)])).await;
    let mut args = law["authored"].clone();
    args["objectId"] = serde_json::json!(row_id);
    args["meshRevision"] = serde_json::json!(revision);
    act(&mut app, "flipFaces", args).await;
    assert_eq!(object(&app, &active_id), active_before);
    assert_ne!(object(&app, &row_id).mesh, row_before.mesh);
    act(&mut app, "undo", serde_json::json!({})).await;
    assert_eq!(object(&app, &row_id), row_before);
    assert_eq!(object(&app, &active_id), active_before);
}

/// ➕️ A catalogue `addPrimitive`, an object pick on it and a gumball translate in the World3d host's own
/// argument shape (`mode` + string `ids`), then a host `setCamera` — none may be refused by the bridge.
#[semio_framework_async_macros::async_test]
async fn add_primitive_pick_translate_and_camera() {
    let mut app = mounted();
    let untouched = object(&app, "obj-1");
    act(&mut app, "addPrimitive", serde_json::json!({ "kind": "cylinder" })).await;
    let snapshot = app.0.snapshot().expect("snapshot");
    assert_eq!(snapshot.objects.len(), 2, "addPrimitive creates an object");
    let id = snapshot.objects[1].id.clone();
    let before = object(&app, &id);
    act(&mut app, "interactionSelect", select(&[("object", &semio_s_artifact_lowpoly_lowpoly_view::document_object_row_id(&id))])).await;
    act(&mut app, "translateSelection", serde_json::json!({ "mode": "mesh", "ids": [semio_s_artifact_lowpoly_lowpoly_view::document_object_row_id(&id)], "dx": 1.0, "dy": 0.0, "dz": 0.0 })).await;
    let moved = object(&app, &id);
    assert_ne!(moved.mesh_state, before.mesh_state, "the picked object moved");
    assert_eq!(moved.mesh_content, before.mesh_content, "an edit preserves literal source text");
    assert_eq!(object(&app, "obj-1"), untouched, "the unpicked object stays unchanged");
    act(&mut app, "setCamera", serde_json::json!({ "windowId": "lowpoly-main", "camera": { "position": [3.0, 2.0, 5.0], "target": [0.0, 0.0, 0.0], "zoom": 1.0 } })).await;
}

/// 🧲️ The composable gumball's three handle groups, exactly as `World3dHost` dispatches a released drag: ONE net
/// delta in the host shape (`mode` + string `ids`, `rotateSelection`'s axis + angle, `scaleSelection`'s factors) —
/// each one undoable document edit; and a face-level translate moves only the picked face's vertices.
#[semio_framework_async_macros::async_test]
async fn gumball_rotate_scale_and_face_translate_land_through_the_host_shape() {
    let mut app = mounted();
    let before = object(&app, "obj-1");
    let row = semio_s_artifact_lowpoly_lowpoly_view::document_object_row_id("obj-1");
    act(&mut app, "interactionSelect", select(&[("object", &row)])).await;
    act(&mut app, "rotateSelection", serde_json::json!({ "mode": "mesh", "ids": [row], "ax": 0.0, "ay": 1.0, "az": 0.0, "angle": 0.5 })).await;
    let rotated = object(&app, "obj-1");
    assert_ne!(rotated.mesh, before.mesh, "a gumball rotate lands");
    act(&mut app, "scaleSelection", serde_json::json!({ "mode": "mesh", "ids": [row], "sx": 2.0, "sy": 1.0, "sz": 1.0 })).await;
    let scaled = object(&app, "obj-1");
    assert_ne!(scaled.mesh, rotated.mesh, "a gumball scale lands");
    act(&mut app, "undo", serde_json::json!({})).await;
    assert_eq!(object(&app, "obj-1").mesh, rotated.mesh, "undo pops the scale as one edit");
    act(&mut app, "undo", serde_json::json!({})).await;
    assert_eq!(object(&app, "obj-1").mesh, before.mesh, "undo pops the rotate as one edit");
    act(&mut app, "interactionSelect", select(&[("face", "lowpoly-document.obj-1.face.0")])).await;
    let mesh_before = object(&app, "obj-1").mesh_state.expect("managed mesh").into_mesh().expect("mesh");
    act(&mut app, "translateSelection", serde_json::json!({ "mode": "face", "ids": [row, "lowpoly-document.obj-1.face.0"], "dx": 0.0, "dy": 0.0, "dz": 2.0 })).await;
    let mesh_after = object(&app, "obj-1").mesh_state.expect("managed mesh").into_mesh().expect("mesh");
    assert_eq!(mesh_after.face_count(), mesh_before.face_count(), "a face translate keeps the topology");
    let moved = (0..mesh_before.vertex_count() as u32).filter(|index| {
        let a = mesh_before.vertex_position(semio_framework_3d::mesh::VertexId(*index)).expect("position");
        let b = mesh_after.vertex_position(semio_framework_3d::mesh::VertexId(*index)).expect("position");
        (a.y() - b.y()).abs() > 1e-4
    }).count();
    let face_vertices = mesh_before.face_vertex_ids(semio_framework_3d::mesh::FaceId(0)).expect("face 0").len();
    assert!(moved > 0 && moved <= face_vertices.max(4), "only the picked face's vertices move: {moved} of {} (face has {face_vertices})", mesh_before.vertex_count());
}

/// 🖌️ A World3d paint drag in the host's own argument shape: streamed `paintAt` ticks leave the document untouched, the
/// release (`phase: "commit"`, no point) writes ONE edit, and a blurred drag (`phase: "abort"`) leaves zero trace.
#[semio_framework_async_macros::async_test]
async fn a_host_paint_drag_is_one_edit_and_a_blurred_drag_is_none() {
    let mut app = mounted();
    let before = object(&app, "obj-1").paint_layers[0].materialized_pixels(256).expect("canonical paint layer");
    let edits = crate::context::committed_edits(&mut app).await;
    act(&mut app, "paintAt", serde_json::json!({ "objectId": "obj-1", "u": 0.4, "v": 0.5, "phase": "stream" })).await;
    act(&mut app, "paintAt", serde_json::json!({ "objectId": "obj-1", "u": 0.45, "v": 0.5, "phase": "stream" })).await;
    assert_eq!(object(&app, "obj-1").paint_layers[0].materialized_pixels(256).expect("canonical paint layer"), before, "a streamed tick never reaches the document");
    act(&mut app, "paintAt", serde_json::json!({ "phase": "commit" })).await;
    assert_ne!(object(&app, "obj-1").paint_layers[0].materialized_pixels(256).expect("canonical paint layer"), before, "the release paints the stroke");
    assert_eq!(crate::context::committed_edits(&mut app).await, edits + 1, "one drag is one edit");
    let painted = object(&app, "obj-1").paint_layers[0].materialized_pixels(256).expect("canonical paint layer");
    act(&mut app, "paintAt", serde_json::json!({ "objectId": "obj-1", "u": 0.6, "v": 0.5, "phase": "stream" })).await;
    act(&mut app, "paintAt", serde_json::json!({ "phase": "abort", "reason": "blur" })).await;
    assert_eq!(object(&app, "obj-1").paint_layers[0].materialized_pixels(256).expect("canonical paint layer"), painted, "a blurred drag paints nothing");
    assert_eq!(crate::context::committed_edits(&mut app).await, edits + 1, "a blurred drag is no edit");
}

/// 📐️ Vertex and edge picks select through the same `<object>.<granularity>.<id>` targets, and the
/// Model window scene publishes the domain binding, the component ids and a gumball anchor.
#[semio_framework_async_macros::async_test]
async fn component_selection_reaches_the_model_scene() {
    let mut app = mounted();
    act(&mut app, "interactionSelect", select(&[("vertex", "lowpoly-document.obj-1.vertex.0"), ("vertex", "lowpoly-document.obj-1.vertex.1")])).await;
    act(&mut app, "snap", serde_json::json!({})).await;
    act(&mut app, "interactionSelect", select(&[("edge", "lowpoly-document.obj-1.edge.0")])).await;
    act(&mut app, "bevel", serde_json::json!({ "bevelAmount": 0.1 })).await;
    let domain_selection = protocol::DomainSelection { granularity: "face".into(), ids: vec!["lowpoly-document.obj-1.face.2".into()], ..Default::default() };
    let snapshot = app.0.snapshot().expect("snapshot");
    let config = LowpolyConfig::default();
    let world = semio_s_artifact_lowpoly_lowpoly_view::world_selection_from_state(&snapshot, &config, &domain_selection, Some("face"));
    assert_eq!(world.component_ids, vec![2]);
    let scratch = LowpolyScratch::default();
    let loaded = semio_s_artifact_lowpoly_lowpoly_view::build_doc(&snapshot, &config, &scratch).expect("document loads from persisted content");
    assert_eq!(world.granularity, "face");
    assert_eq!(world.active_object_id, "obj-1");
    edit::windows::model::render(LowpolyView { snapshot: &snapshot, config: &config }, Some(&loaded), "move", &world, &LowpolyLabels::NATIVE_EN, None).expect("the model scene renders from persisted content");
}

/// 🔬️ Diagnostic twin: a transient-only threaded command (`snap` with nothing selected) before the first
/// artifact-publishing one.
#[semio_framework_async_macros::async_test]
async fn warmed_extrude_commits() {
    let mut app = mounted();
    act(&mut app, "snap", serde_json::json!({})).await;
    act(&mut app, "interactionSelect", select(&[("face", "lowpoly-document.obj-1.face.0")])).await;
    act(&mut app, "extrude", serde_json::json!({ "extrudeDistance": 0.5 })).await;
    assert!(face_count(&object(&app, "obj-1")) > 6);
}

/// 🔬️ Diagnostic: a SMALL artifact mutation (rename) through the same retained route.
#[semio_framework_async_macros::async_test]
async fn small_artifact_mutation_commits() {
    let mut app = mounted();
    act(&mut app, "patchObject", serde_json::json!({ "objectId": "obj-1", "field": "name", "value": "Hull" })).await;
    assert_eq!(object(&app, "obj-1").name, "Hull");
}

/// 🔬️ Diagnostic: is the publication threshold the MUTATION's own size? A plane is a small mesh.
#[semio_framework_async_macros::async_test]
async fn add_plane_primitive_commits() {
    let mut app = mounted();
    act(&mut app, "addPrimitive", serde_json::json!({ "kind": "plane" })).await;
    assert_eq!(app.0.snapshot().expect("snapshot").objects.len(), 2);
}

#[path = "cancellation.rs"]
mod cancellation;

#[path = "import.rs"]
mod import;

#[path = "effects.rs"]
mod effects;

#[path = "export.rs"]
mod export;

#[path = "snapshot.rs"]
mod snapshot;

#[path = "sequences.rs"]
mod sequences;

#[path = "panels.rs"]
mod panels;
