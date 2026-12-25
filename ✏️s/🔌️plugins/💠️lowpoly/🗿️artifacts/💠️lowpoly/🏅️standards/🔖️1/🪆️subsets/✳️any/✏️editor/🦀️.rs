//! 🖌️ Lowpoly editor — the `ArtifactEditor` impl (dispatch-only), the aggregated command enum and the
//! manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, window renders in
//! `🎭️modes/*/🪟️windows/*`, chrome measures/engagement shared by both windows in this file (they are
//! byte-identical between windows — see the master ticket's TEMPLATE.md §12.2 shared-options pattern,
//! extended here across mode boundaries since the Model window is reused by both `edit` and `paint`),
//! panel trees in `📌️panels/*`, labels in `🗣️terminology/🦀️.rs`, view state in
//! `🎚️config/🦀️.rs`, scratch (mid-gesture) state in `🖌️session/🦀️.rs`, shared
//! read-view/selection helpers in `🧭️view/🦀️.rs`.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_lowpoly_lowpoly_commands::{paint::LowpolyPaintTick, paint::lowpoly_paint_tick};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::lowpoly_paint_drive;
use semio_s_artifact_lowpoly_lowpoly_mut_paint::{apply_paint_stroke::ApplyPaintStroke, edit_paint_layer::EditPaintLayer};
use semio_framework_tool_machine::GesturePhase;

use semio_framework_artifact_reference::io::text::artifact_reference::ArtifactReferenceText;
pub use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, HistoryView};

use semio_s_artifact_lowpoly_lowpoly_commands::{add_primitive, camera, chrome, engagement, document, media, mesh_edit, object, operation, paint, patch_object, selection, sun, transform, utility, uv};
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

//#region 🔖️Constants

//#endregion 🔖️Constants

//#region 🔖️Io
/// 🔌️ This app's typed media I/O surface (`AppDefinition.io`) — mirrors the `ArtifactKindSpec` literal
/// `crate::artifact_kind()` declares for `"s.lowpoly.lowpoly"`, plus the two workflow
/// ports: `mesh:in` (Many, unrequired — accepts upstream mesh producers, e.g. cad via a Brep→Mesh
/// conversion) and `mesh:out` (Many, unrequired). Relocated from the deleted
/// `🗿️artifacts/💠️lowpoly/…/⚙️engine/🦀️.rs` (ticket
/// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES): behaviour describing this app's own IO
/// surface belongs on the app, not the artifact.
///
/// 🧱️ `mesh:out`'s `kind_id` was `Some("3d.mesh")`, pinned to the now-deleted duplicate interchange
/// kind (ticket `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` — `3d.mesh` is being removed repo-wide,
/// mesh is canonically `s.stdio.semio@v1/mesh`, a subset of a composite artifact kind, never its own
/// standalone `ArtifactKindSpec`). Set to `None` here (matching `mesh:in`'s existing precedent of
/// accepting without a specific kind pin) rather than repointing at a stdio kind id, since choosing
/// the RIGHT replacement wiring for a cross-plugin media port is a design decision beyond this
/// migration's boundary — flagged under `sharedFileRequests` in this wave's report.
pub fn lowpoly_io() -> semio_plugin::AppIo {
    semio_plugin::AppIo {
        artifact_schema: LOWPOLY_DOCUMENT_SCHEMA.into(),
        artifact_media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh },
        ports: vec![
            semio_plugin::MediaPortSpec {
                id: "mesh:in".into(),
                label: LocalizedLabel::native("Mesh", "Netz"),
                direction: semio_plugin::MediaPortDirection::In,
                media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh },
                kind_id: None,
                required: false,
                multiplicity: semio_plugin::PortMultiplicity::Many,
            },
            semio_plugin::MediaPortSpec {
                id: "mesh:out".into(),
                label: LocalizedLabel::native("Mesh", "Netz"),
                direction: semio_plugin::MediaPortDirection::Out,
                media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh },
                kind_id: None,
                required: false,
                multiplicity: semio_plugin::PortMultiplicity::Many,
            },
        ],
        export_formats: vec![],
        import_formats: vec![],
        artifact: semio_plugin::ArtifactPresentation { id: semio_s_artifact_lowpoly_lowpoly_model::snapshot::LOWPOLY_DIALECT.artifact_kind.into(), name: "3D Lowpoly".into(), dimension: "3d".into(), component_kind: "lowpoly".into() },
    }
}
//#endregion 🔖️Io

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ `LowpolyPlayApp::Command` — the SOLE dispatch surface for lowpoly's own behavior, covering
    /// every declared action. Row order is the binary variant ordinal: appending is safe, reordering is
    /// a wire-format break.
    pub enum LowpolyCommand for LowpolySnapshot, LowpolyMutation, LowpolyConfig, LowpolyConfigMutation, ctx = LowpolyScratch {
        "addPrimitive" as "add-primitive" => add_primitive::AddPrimitive,
        "patchObject" as "patch-object" => patch_object::PatchObject,
        "extrude" as "extrude" => extrude::Extrude,
        "inset" as "inset" => inset::Inset,
        "bevel" as "bevel" => bevel::Bevel,
        "loopCut" as "loop-cut" => loop_cut::LoopCut,
        "subdivide" as "subdivide" => subdivide::Subdivide,
        "triangulate" as "triangulate" => triangulate::Triangulate,
        "mirror" as "mirror" => mirror::Mirror,
        "decimate" as "decimate" => decimate::Decimate,
        "flipFaces" as "flip-faces" => flip_faces::FlipFaces,
        "merge" as "merge" => merge::Merge,
        "dissolve" as "dissolve" => dissolve::Dissolve,
        "snap" as "snap" => snap::Snap,
        "toggleSmooth" as "toggle-smooth" => toggle_smooth::ToggleSmooth,
        "unwrapActive" as "unwrap-active" => unwrap_active::UnwrapActive,
        "markUvSeam" as "mark-uv-seam" => mark_uv_seam::MarkUvSeam,
        "clearSeam" as "clear-seam" => clear_seam::ClearSeam,
        "translateSelection" as "translate-selection" => translate_selection::TranslateSelection,
        "rotateSelection" as "rotate-selection" => rotate_selection::RotateSelection,
        "scaleSelection" as "scale-selection" => scale_selection::ScaleSelection,
        "addPaintLayer" as "add-paint-layer" => add_paint_layer::AddPaintLayer,
        "paintLayer" as "paint-layer" => paint_layer::PaintLayer,
        "paintFill" as "paint-fill" => paint_fill::PaintFill,
        "fillBucket" as "fill-bucket" => fill_bucket::FillBucket,
        "importSnapshotJson" as "import-snapshot-json" => set_snapshot_json::ImportSnapshotJson,
        "replaceSnapshotJson" as "replace-snapshot-json" => replace_snapshot_json::ReplaceSnapshotJson,
        "exportMesh" as "export-mesh" => export_mesh::ExportMesh,
        "loadMeshRequest" as "load-mesh-request" => load_mesh_request::LoadMeshRequest,
        "importMeshFile" as "import-mesh-file" => import_mesh_file::ImportMeshFile,
        "deleteSelection" as "delete-selection" => delete_selection::DeleteSelection,
        "duplicateObject" as "duplicate-object" => duplicate_object::DuplicateObject,
        "engagementSubmit" as "engagement-submit" => engagement_submit::EngagementSubmit,
        "setActiveObject" as "set-active-object" => set_active_object::SetActiveObject,
        "setActivePaintLayer" as "set-active-paint-layer" => set_active_paint_layer::SetActivePaintLayer,
        "setUtilityParam" as "set-utility-param" => set_utility_param::SetUtilityParam,
        "engagementInput" as "engagement-input" => engagement_input::EngagementInput,
        "toggleShowEdges" as "toggle-show-edges" => toggle_show_edges::ToggleShowEdges,
        "toggleSun" as "toggle-sun" => toggle_sun::ToggleSun,
        "setSunAzimuth" as "set-sun-azimuth" => set_sun_azimuth::SetSunAzimuth,
        "setSunElevation" as "set-sun-elevation" => set_sun_elevation::SetSunElevation,
        "setSunIntensity" as "set-sun-intensity" => set_sun_intensity::SetSunIntensity,
        "setCamera" as "set-camera" => set_camera::SetCamera,
        "paintSample" as "paint-sample" => paint_sample::PaintSample,
        "paintStroke" as "paint-stroke" => paint_stroke::PaintStroke,
        "paintAt" as "paint-at" => paint_at::PaintAt,
        "canvasPointerDown" as "canvas-pointer-down" => canvas_pointer_down::CanvasPointerDown,
        "canvasPointerMove" as "canvas-pointer-move" => canvas_pointer_move::CanvasPointerMove,
        "canvasPointerUp" as "canvas-pointer-up" => canvas_pointer_up::CanvasPointerUp,
        "startOperation" as "start-operation" => start_operation::StartOperation,
        "updateOperation" as "update-operation" => update_operation::UpdateOperation,
        "confirmOperation" as "confirm-operation" => confirm_operation::ConfirmOperation,
        "cancelOperation" as "cancel-operation" => cancel_operation::CancelOperation,
        "repeatOperation" as "repeat-operation" => repeat_operation::RepeatOperation,
        "toggleSnapping" as "toggle-snapping" => toggle_snapping::ToggleSnapping,
        "cameraView" as "camera-view" => camera_view::CameraView,
        "frameCamera" as "frame-camera" => frame_camera::FrameCamera,
        "adjustOperation" as "adjust-operation" => adjust_operation::AdjustOperation,
        "canvasEscape" as "canvas-escape" => canvas_escape::CanvasEscape,
        "worldPointerDown" as "world-pointer-down" => world_pointer_down::WorldPointerDown,
        "worldPointerMove" as "world-pointer-move" => world_pointer_move::WorldPointerMove,
        "worldPointerUp" as "world-pointer-up" => world_pointer_up::WorldPointerUp,
        "updatePrimitive" as "update-primitive" => update_primitive::UpdatePrimitive,
        "knife" as "knife" => knife::Knife,
        "knifePath" as "knife-path" => knife_path::KnifePath,
        "fillHoles" as "fill-holes" => fill_holes::FillHoles,
        "bridge" as "bridge" => bridge::Bridge,
        "recalculateNormals" as "recalculate-normals" => recalculate_normals::RecalculateNormals,
        "selectNone" as "select-none" => select_none::SelectNone,
        "selectInvert" as "select-invert" => select_invert::SelectInvert,
        "selectGrow" as "select-grow" => select_grow::SelectGrow,
        "selectShrink" as "select-shrink" => select_shrink::SelectShrink,
        "selectLoop" as "select-loop" => select_loop::SelectLoop,
        "selectRing" as "select-ring" => select_ring::SelectRing,
        "selectLinked" as "select-linked" => select_linked::SelectLinked,
        "selectSimilar" as "select-similar" => select_similar::SelectSimilar,
        "toggleObjectHidden" as "toggle-object-hidden" => toggle_object_hidden::ToggleObjectHidden,
        "toggleObjectLocked" as "toggle-object-locked" => toggle_object_locked::ToggleObjectLocked,
        "moveObjectOrder" as "move-object-order" => move_object_order::MoveObjectOrder,
        "joinObjects" as "join-objects" => join_objects::JoinObjects,
        "separateSelection" as "separate-selection" => separate_selection::SeparateSelection,
        "setObjectOrigin" as "set-object-origin" => set_object_origin::SetObjectOrigin,
        "applyTransform" as "apply-transform" => apply_transform::ApplyTransform,
        "setObjectTransform" as "set-object-transform" => set_object_transform::SetObjectTransform,
        "alignObjects" as "align-objects" => align_objects::AlignObjects,
        "distributeObjects" as "distribute-objects" => distribute_objects::DistributeObjects,
        "isolateSelection" as "isolate-selection" => isolate_selection::IsolateSelection,
        "showAllObjects" as "show-all-objects" => show_all_objects::ShowAllObjects,
        "groupObjects" as "group-objects" => group_objects::GroupObjects,
        "ungroupObjects" as "ungroup-objects" => ungroup_objects::UngroupObjects,
        "renameGroup" as "rename-group" => rename_group::RenameGroup,
        "selectGroup" as "select-group" => select_group::SelectGroup,
        "packUvIslands" as "pack-uv-islands" => pack_uv_islands::PackUvIslands,
        "averageUvScale" as "average-uv-scale" => average_uv_scale::AverageUvScale,
        "projectUv" as "project-uv" => project_uv::ProjectUv,
        "seamByAngle" as "seam-by-angle" => seam_by_angle::SeamByAngle,
        "transformUv" as "transform-uv" => transform_uv::TransformUv,
        "snapUv" as "snap-uv" => snap_uv::SnapUv,
        "alignUv" as "align-uv" => align_uv::AlignUv,
        "distributeUv" as "distribute-uv" => distribute_uv::DistributeUv,
        "paintColor" as "paint-color" => paint_color::PaintColor,
        "resizePaintTexture" as "resize-paint-texture" => resize_paint_texture::ResizePaintTexture,
        "exportPaintTexture" as "export-paint-texture" => export_paint_texture::ExportPaintTexture,
        "loadPaintTextureRequest" as "load-paint-texture-request" => load_paint_texture_request::LoadPaintTextureRequest,
        "importPaintTexture" as "import-paint-texture" => import_paint_texture::ImportPaintTexture,
    }
}

// 🧷️ `app_commands!` addresses each payload module by a single identifier, so every `🎮️commands/*`
// payload module is imported here under its own flat name. `mesh_edit`/`uv`/`transform`/`paint`/
// `selection`/`sun`/`utility`/`engagement`/`fixture` collide with their containing command-group
// modules and are flattened via glob-free explicit `use`.
use camera::{camera_view, frame_camera, set_camera};
use operation::{adjust_operation, canvas_escape, world_pointer_down, world_pointer_move, world_pointer_up, cancel_operation, confirm_operation, repeat_operation, start_operation, toggle_snapping, update_operation};
use chrome::toggle_show_edges;
use engagement::{engagement_input, engagement_submit};
use document::{replace_snapshot_json, set_snapshot_json};
use media::{export_mesh, import_mesh_file, load_mesh_request};
use object::{delete_selection, duplicate_object};
use object::{group_objects, isolate_selection, rename_group, select_group, show_all_objects, ungroup_objects};
use mesh_edit::{bevel, decimate, dissolve, extrude, flip_faces, inset, loop_cut, merge, mirror, snap, subdivide, toggle_smooth, triangulate};
use paint::{add_paint_layer, canvas_pointer_down, canvas_pointer_move, canvas_pointer_up, fill_bucket, paint_at, paint_color, paint_fill, paint_layer, paint_sample, paint_stroke, resize_paint_texture, export_paint_texture, import_paint_texture, load_paint_texture_request};
use paint::armed_config;
use selection::{set_active_object, set_active_paint_layer};
use sun::{set_sun_azimuth, set_sun_elevation, set_sun_intensity, toggle_sun};
use transform::{rotate_selection, scale_selection, translate_selection};
use utility::set_utility_param;
use uv::{clear_seam, mark_uv_seam, unwrap_active};
use uv::{align_uv, average_uv_scale, distribute_uv, pack_uv_islands, project_uv, seam_by_angle, snap_uv, transform_uv};
use add_primitive::update_primitive;
use mesh_edit::{knife, knife_path, fill_holes, bridge, recalculate_normals};
use object::{toggle_object_hidden, toggle_object_locked, move_object_order, join_objects, separate_selection, set_object_origin, apply_transform, set_object_transform, align_objects, distribute_objects};
use selection::{select_none, select_invert, select_grow, select_shrink, select_loop, select_ring, select_linked, select_similar};
//#endregion 🔖️Commands

//#region 🔖️ActionBridge

/// 🎯️ Folds the host's `{action, args}` vocabulary (camelCase keys, JSON floats, merged control `value`s)
/// into the snake_case `FromValue` payloads of `🎮️commands/*`. Without it every shell-dispatched verb is
/// refused as "not a framework-reserved action".
#[path = "🌉️args-bridge/🦀️.rs"]
mod args_bridge;

//#endregion 🔖️ActionBridge

//#region 🧵️RetainedCommands

#[path = "🧵️retained-commands/🦀️.rs"]
mod retained_commands;
use retained_commands::*;

//#endregion 🧵️RetainedCommands

//#region 📬️StorePreparation

#[path = "📬️store-preparation/🦀️.rs"]
mod store_preparation;
use store_preparation::*;

//#endregion 📬️StorePreparation

//#region 🔖️LowpolyPlayApp

#[path = "🕹️play-app/🦀️.rs"]
mod play_app;
pub use play_app::*;

//#endregion 🔖️LowpolyPlayApp

//#region 🔖️Manifest

#[path = "📋️manifest/🦀️.rs"]
mod manifest;
pub use manifest::*;

//#endregion 🔖️Manifest

#[cfg(test)]
use semio_plugin::InteractionRef;

//#region 🪢️TaxonomyMounts
#[path = "📚️examples/🎬️demo-session/🦀️.rs"]
pub mod demo_session;
#[cfg(test)]
#[path = "📚️examples/🎬️demo-session/🧪️tests/🧩️example/🦀️.rs"]
mod example;
//#endregion 🪢️TaxonomyMounts

/// 🪡️ The points of a drag across the flat texture, with every gap to the held stroke and between two samples filled, so a
/// fast stroke stays one line; a stroke over the model keeps its points, since there a jump can lead to another island.
pub fn joined_points(gesture: Option<&LowpolyMutation>, surface: bool, points: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let Some(LowpolyMutation::ApplyPaintStroke(stroke)) = gesture.filter(|_| !surface) else { return points.to_vec() };
    let mut last = stroke.points.last().map(|point| (point[0], point[1]));
    points
        .iter()
        .flat_map(|&point| match last.replace(point) {
            Some(from) => semio_s_artifact_lowpoly_lowpoly_commands::paint::straight_line(from, point).split_off(1),
            None => vec![point],
        })
        .collect()
}

//#region 🖌️PaintTick
/// 🛠️ The retained route of every paint verb: builds the dispatch's tick on the committed `snapshot`, drives the
/// dispatching window's paint tool through its phase against the gesture the transient holds for that window, and
/// publishes the committed transaction as ONE edit stamped with its ref plus the window's next transient. A stream
/// tick of a window with no open gesture opens one only when `opens` (a press), so a stray canvas move leaves nothing.
#[expect(clippy::too_many_arguments, reason = "One retained paint dispatch: its phase, reason, target and points, whether it may open a gesture, plus the retained inputs it reads.")]
pub fn lowpoly_paint_step(
    phase: Option<&str>,
    reason: Option<&str>,
    object_id: Option<&str>,
    points: &[(f32, f32)],
    opens: bool,
    surface: bool,
    snapshot: &LowpolySnapshot,
    config: &LowpolyConfig,
    context: &ArtifactOwnedToolJobContext<EditorApp<LowpolyPlayApp>>,
    operation: &AppOperationContext,
) -> Result<ArtifactCommandWorkStep<EditorApp<LowpolyPlayApp>>, Fault> {
    let phase = GesturePhase::parse(phase, reason).ok_or_else(|| Fault::from("lowpoly.paint.phase-unknown"))?;
    let armed = armed_config(config, context.view_state.as_deref().and_then(|view| view.active_utility_id.as_deref()));
    let config = armed.as_ref();
    let window = lowpoly_paint_window(context);
    if phase == GesturePhase::Stream && !opens && context.transient.paint(&window).is_none() {
        return Ok(ArtifactCommandWorkStep::Complete(Emit::default()));
    }
    let gesture_leaf = context.transient.paint(&window).and_then(|gesture| gesture.leaf().ok());
    let filling = matches!(gesture_leaf, Some(LowpolyMutation::EditPaintLayer(_))) && matches!(phase, GesturePhase::Stream | GesturePhase::Commit);
    let joined = joined_points(gesture_leaf.as_ref().filter(|_| !opens), surface, points);
    let points = joined.as_slice();
    let gesture_object = gesture_leaf.and_then(|leaf| match leaf {
        LowpolyMutation::ApplyPaintStroke(stroke) => Some(stroke.object_id),
        LowpolyMutation::EditPaintLayer(fill) => Some(fill.object_id),
        _ => None,
    });
    let object_id = object_id.map(str::to_string).or(gesture_object).unwrap_or_else(|| resolve_active_object_id(snapshot, config));
    let (tick, sample) = if filling || matches!(phase, GesturePhase::Abort(_)) {
        (None, None)
    } else {
        match lowpoly_paint_tick(snapshot, config, &object_id, points)? {
            LowpolyPaintTick::Sample(mutation) => (None, Some(mutation)),
            LowpolyPaintTick::Leaf(mut leaf) => {
                if let LowpolyMutation::ApplyPaintStroke(stroke) = &mut leaf {
                    stroke.surface = surface;
                }
                (Some(leaf), None)
            }
            LowpolyPaintTick::Nothing => (None, None),
        }
    };
    lowpoly_paint_publish(&window, phase, tick, sample, snapshot, context, operation)
}

/// 🪟️ The window whose paint gesture one dispatch drives.
pub fn lowpoly_paint_window(context: &ArtifactOwnedToolJobContext<EditorApp<LowpolyPlayApp>>) -> String {
    context.view_state.as_deref().and_then(|view| view.window_id.clone()).unwrap_or_default()
}

/// 📤️ Drives `window`'s paint tool with an already computed tick and publishes what it committed and its next transient.
pub fn lowpoly_paint_publish(
    window: &str,
    phase: GesturePhase,
    tick: Option<LowpolyMutation>,
    sample: Option<LowpolyConfigMutation>,
    snapshot: &LowpolySnapshot,
    context: &ArtifactOwnedToolJobContext<EditorApp<LowpolyPlayApp>>,
    operation: &AppOperationContext,
) -> Result<ArtifactCommandWorkStep<EditorApp<LowpolyPlayApp>>, Fault> {
    let base_revision: String = operation.canonical_base_revision.iter().map(|byte| format!("{byte:02x}")).collect();
    let drive = lowpoly_paint_drive(snapshot, &context.transient, window, phase, tick, &operation.authoring_seed, &base_revision)?;
    let mut emit = match drive.committed {
        Some((reference, mutations)) if !operation.authoring_seed.is_empty() => Emit::commit_transaction(reference, mutations),
        Some((_, mutations)) => Emit::mutations(mutations),
        None => Emit::default(),
    };
    if let Some(sample) = sample {
        emit.config_mutations.push(sample);
    }
    Ok(match drive.transient {
        Some(transient) => ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { presence: Vec::new(), transient: vec![LowpolyTransientMutation::Snapshot { transient }], window_transient: Vec::new() } },
        None => ArtifactCommandWorkStep::Complete(emit),
    })
}
//#endregion 🖌️PaintTick

//#region 🖱️UvPointer
/// 🖱️ The retained route of the UV window's pointer while a texture utility is armed: advances the window's drag on the committed
/// document and publishes the selection or edit it ends in with the window's next transient. `None` leaves the sample to painting.
pub fn lowpoly_uv_step(
    command: &LowpolyCommand,
    snapshot: &LowpolySnapshot,
    config: &LowpolyConfig,
    interaction: &protocol::InteractionState,
    context: &ArtifactOwnedToolJobContext<EditorApp<LowpolyPlayApp>>,
) -> Result<Option<ArtifactCommandWorkStep<EditorApp<LowpolyPlayApp>>>, Fault> {
    let view = context.view_state.as_deref();
    let utility = view.and_then(|view| view.active_utility_id.as_deref()).unwrap_or_default();
    if !uv::is_uv_utility(utility) {
        return Ok(None);
    }
    let window = view.and_then(|view| view.window_id.clone()).unwrap_or_default();
    let point = |x: Option<f32>, y: Option<f32>| x.zip(y).map(|(x, y)| [x, y]);
    let mut event = uv::UvPointer { window: window.clone(), utility: utility.to_string(), ..Default::default() };
    match command {
        LowpolyCommand::CanvasPointerDown(payload) => {
            event.down = true;
            event.points.extend(point(payload.x, payload.y));
        }
        LowpolyCommand::CanvasPointerMove(payload) => event.points = payload.samples.clone().unwrap_or_else(|| point(payload.x, payload.y).into_iter().collect()),
        LowpolyCommand::CanvasPointerUp(payload) => {
            event.up = true;
            event.cancelled = payload.cancelled == Some(true);
            event.shift = payload.shift == Some(true);
            event.ctrl = payload.ctrl == Some(true);
        }
        _ => return Ok(None),
    }
    let drag = context.transient.uv(&window);
    let empty = protocol::DomainSelection::default();
    let selected = interaction.selection.get(MESH_INTERACTION_DOMAIN).unwrap_or(&empty);
    let object_id = drag.map_or_else(|| semio_s_artifact_lowpoly_lowpoly_view::active_object_for_selection(snapshot, config, selected), |drag| drag.object_id.clone());
    let Some(object) = snapshot.objects.iter().find(|object| object.id == object_id) else { return Ok(Some(ArtifactCommandWorkStep::Complete(Emit::default()))) };
    let selection = selection_from_state(&object_id, selected);
    let granularity = interaction.active_granularity.get(MESH_INTERACTION_DOMAIN).map_or(selected.granularity.as_str(), String::as_str);
    let outcome = uv::pointer(&event, object, config, &selection, granularity, drag)?;
    Ok(Some(match outcome.drag {
        Some(drag) => ArtifactCommandWorkStep::CompleteWithEphemeral { emit: outcome.emit, ephemeral: EphemeralEmit { presence: Vec::new(), transient: vec![LowpolyTransientMutation::Snapshot { transient: context.transient.with_uv(&window, drag) }], window_transient: Vec::new() } },
        None => ArtifactCommandWorkStep::Complete(outcome.emit),
    }))
}
//#endregion 🖱️UvPointer
