//! 🎯️ Layout typed commands and their host-action bridge.
#![allow(clippy::result_large_err)]
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, DslValue};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_editor_commands::config::{LayoutConfig, LayoutConfigMutation};
use semio_s_artifact_layout_layout_editor_panels::catalogue as catalogue_panel;
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_framework_schema as schema;

fn local_transform_without_window<T>(_: &T, _: &ArtifactView<'_, LayoutSnapshot>, _: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> { Err(semio_s_artifact_layout_layout_editor_commands::faults::WINDOW_REQUIRED.fault()) }
mod stream_translate { pub type StreamTranslateSelection = super::gumball::TranslateSelection; pub(super) use super::local_transform_without_window as handle; }
mod stream_rotate { pub type StreamRotateSelection = super::gumball::RotateSelection; pub(super) use super::local_transform_without_window as handle; }
mod stream_scale { pub type StreamScaleSelection = super::gumball::ScaleSelection; pub(super) use super::local_transform_without_window as handle; }
mod abort_transform { pub type AbortTransform = super::gumball::TranslateSelection; pub(super) use super::local_transform_without_window as handle; }

use semio_s_artifact_layout_layout_editor_commands::pick_image;

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ `LayoutPlayApp::Command` — the SOLE dispatch surface for layout's own behavior, assembled from
    /// the `🎮️commands/*` payload modules. Each row states BOTH the manifest action id (`command_id()`,
    /// the camelCase id declared in `🔖️Manifest` below) and the `dsl` wire keyword (the kebab-case
    /// `#[dsl(key = ..)]` the binary/text codec uses) — they are genuinely different vocabularies.
    /// **Row order is the binary variant ordinal: appending is safe, reordering is a wire-format break.**
    pub enum LayoutCommand for LayoutSnapshot, LayoutMutation, LayoutConfig, LayoutConfigMutation {
        "setActivePage" as "active-page" => set_active_page::SetActivePage,
        "focusPreflightIssue" as "focus-preflight-issue" => focus_preflight_issue::FocusPreflightIssue,
        "canvasPointerDown" as "canvas-pointer-down" => canvas_pointer_down::CanvasPointerDown,
        "canvasPointerMove" as "canvas-pointer-move" => canvas_pointer_move::CanvasPointerMove,
        "canvasPointerUp" as "canvas-pointer-up" => canvas_pointer_up::CanvasPointerUp,
        "canvasDragOver" as "canvas-drag-over" => canvas_drag_over::CanvasDragOver,
        "canvasDragLeave" as "canvas-drag-leave" => canvas_drag_leave::CanvasDragLeave,
        "setCamera" as "camera" => set_camera::SetCamera,
        "addFrame" as "add-frame" => add_frame::AddFrame,
        "addPage" as "add-page" => add_page::AddPage,
        "patchPage" as "patch-page" => patch_page::PatchPage,
        "patchFrame" as "patch-frame" => patch_frame::PatchFrame,
        "canvasDrop" as "canvas-drop" => canvas_drop::CanvasDrop,
        "importFile" as "import-file" => import_file::ImportFile,
        "exportPng" as "export-png" => export_png::ExportPng,
        "exportSvg" as "export-svg" => export_svg::ExportSvg,
        "exportPdf" as "export-pdf" => export_pdf::ExportPdf,
        "exportStep" as "export-step" => export_step::ExportStep,
        "exportIdml" as "export-idml" => export_idml::ExportIdml,
        "exportDxf" as "export-dxf" => export_dxf::ExportDxf,
        "exportDwg" as "export-dwg" => export_dwg::ExportDwg,
        "exportPackage" as "export-package" => export_package::ExportPackage,
        "deleteSelection" as "delete-selection" => delete_selection::DeleteSelection,
        "translateSelection" as "translate-selection" => gumball::TranslateSelection,
        "rotateSelection" as "rotate-selection" => rotate_selection::RotateSelection,
        "scaleSelection" as "scale-selection" => scale_selection::ScaleSelection,
        "patchDocument" as "patch-document" => patch_document::PatchDocument,
        "streamTranslateSelection" as "stream-translate-selection" => stream_translate::StreamTranslateSelection,
        "streamRotateSelection" as "stream-rotate-selection" => stream_rotate::StreamRotateSelection,
        "streamScaleSelection" as "stream-scale-selection" => stream_scale::StreamScaleSelection,
        "abortTransform" as "abort-transform" => abort_transform::AbortTransform,
        "zoomToPage" as "zoom-to-page" => zoom_to_page::ZoomToPage,
        "zoomToSelection" as "zoom-to-selection" => zoom_to_selection::ZoomToSelection,
        "setWindowOption" as "set-window-option" => set_window_option::SetWindowOption,
        "setTransformHandle" as "set-transform-handle" => set_transform_handle::SetTransformHandle,
        "clearPageDrawing" as "clear-page-drawing" => clear_page_drawing::ClearPageDrawing,
        "pickImage" as "pick-image" => pick_image::PickImage,
        "createPageDrawing" as "create-page-drawing" => create_page_drawing::CreatePageDrawing,
    }
}

// 🧷️ `app_commands!` addresses each payload module by a single identifier, so every `🎮️commands/*`
// payload module is imported here under its own flat name.
use semio_s_artifact_layout_layout_editor_commands::add_frame;
use semio_s_artifact_layout_layout_editor_commands::add_page;
use semio_s_artifact_layout_layout_editor_commands::canvas_drag_leave;
use semio_s_artifact_layout_layout_editor_commands::canvas_drag_over;
use semio_s_artifact_layout_layout_editor_commands::canvas_drop;
use semio_s_artifact_layout_layout_editor_commands::import_file;
use semio_s_artifact_layout_layout_editor_commands::clear_page_drawing;
use semio_s_artifact_layout_layout_editor_commands::create_page_drawing;
use semio_s_artifact_layout_layout_editor_commands::canvas_pointer_down;
use semio_s_artifact_layout_layout_editor_commands::canvas_pointer_move;
use semio_s_artifact_layout_layout_editor_commands::canvas_pointer_up;
use semio_s_artifact_layout_layout_editor_commands::delete_selection;
use semio_s_artifact_layout_layout_editor_commands::export_package;
use semio_s_artifact_layout_layout_editor_commands::export_pdf;
use semio_s_artifact_layout_layout_editor_commands::{export_step, export_idml, export_dxf, export_dwg};
use semio_s_artifact_layout_layout_editor_commands::export_png;
use semio_s_artifact_layout_layout_editor_commands::export_svg;
use semio_s_artifact_layout_layout_editor_panels::focus_preflight_issue;
use semio_s_artifact_layout_layout_editor_commands::patch_document;
use semio_s_artifact_layout_layout_editor_commands::patch_frame;
use semio_s_artifact_layout_layout_editor_commands::patch_page;
use semio_s_artifact_layout_layout_editor_commands::rotate_selection;
use semio_s_artifact_layout_layout_editor_commands::scale_selection;
use semio_s_artifact_layout_layout_editor_commands::set_active_page;
use semio_s_artifact_layout_layout_editor_commands::set_camera;
use semio_s_artifact_layout_layout_editor_commands::gumball;
use semio_s_artifact_layout_layout_editor_commands::set_window_option;
use semio_s_artifact_layout_layout_editor_commands::set_transform_handle;
use semio_s_artifact_layout_layout_editor_commands::zoom_to_page;
use semio_s_artifact_layout_layout_editor_commands::zoom_to_selection;

#[path = "../🔀️args-bridge/🦀️.rs"]
pub mod args_bridge;
