//! 🧭️ Lowpoly typed command catalog and action decoding.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
use semio_plugin::Fault;
use semio_s_artifact_lowpoly_lowpoly_commands::{add_primitive, camera, chrome, engagement, document, media, mesh_edit, object, operation, paint, patch_object, selection, sun, transform, utility, uv};
use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyScratch;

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
        "paintStroke" as "paint-stroke" => @retained paint_stroke::PaintStroke,
        "paintAt" as "paint-at" => @retained paint_at::PaintAt,
        "canvasPointerDown" as "canvas-pointer-down" => @retained canvas_pointer_down::CanvasPointerDown,
        "canvasPointerMove" as "canvas-pointer-move" => @retained canvas_pointer_move::CanvasPointerMove,
        "canvasPointerUp" as "canvas-pointer-up" => @retained canvas_pointer_up::CanvasPointerUp,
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
        "worldPointerCancel" as "world-pointer-cancel" => world_pointer_cancel::WorldPointerCancel,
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

use camera::{camera_view, frame_camera, set_camera};
use operation::{adjust_operation, canvas_escape, world_pointer_down, world_pointer_move, world_pointer_up, world_pointer_cancel, cancel_operation, confirm_operation, repeat_operation, start_operation, toggle_snapping, update_operation};
use chrome::toggle_show_edges;
use engagement::{engagement_input, engagement_submit};
use document::{replace_snapshot_json, set_snapshot_json};
use media::{export_mesh, import_mesh_file, load_mesh_request};
use object::{delete_selection, duplicate_object};
use object::{group_objects, isolate_selection, rename_group, select_group, show_all_objects, ungroup_objects};
use mesh_edit::{bevel, decimate, dissolve, extrude, flip_faces, inset, loop_cut, merge, mirror, snap, subdivide, toggle_smooth, triangulate};
use paint::{add_paint_layer, canvas_pointer_down, canvas_pointer_move, canvas_pointer_up, fill_bucket, paint_at, paint_color, paint_fill, paint_layer, paint_sample, paint_stroke, resize_paint_texture, export_paint_texture, import_paint_texture, load_paint_texture_request};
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

#[path = "../../🌉️args-bridge/🦀️.rs"]
pub mod args_bridge;
