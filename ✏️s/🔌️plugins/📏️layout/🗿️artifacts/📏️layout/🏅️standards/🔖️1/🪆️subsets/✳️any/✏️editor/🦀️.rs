//! 🖥️ Layout play app — the `ArtifactEditor` impl (dispatch-only), the aggregated command enum and the
//! manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, window renders and window
//! configs in `🎭️modes/✏️edit/🪟️windows/*`, panel trees in `📌️panels/*`, labels in `🗣️terminology`, app config in
//! `🎚️config`, shared canvas helpers in `🖼️canvas`, headless compute in `⚙️engine`.
//! This file is a routing table: `handle` → `LayoutCommand::dispatch`, `render` → body-key → node, and a
//! `🔖️Manifest` region that calls one `definition()` per node.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
use semio_framework_job_publication::{RetainedJobPublication,JobPublicationKind};
use semio_s_artifact_layout_layout_model::{Frame, GridSettings, LayoutBounds, Page, PageOverride};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_framework_action_bus::RetainedToolWireInput;
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory, ToolJobFactoryError};
use semio_framework_job::{Generation, InteractiveStage, RevisionId};
use semio_framework_job_worker_authority::{BatchDriveConfig,BatchJobParams};
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, Operation, StepContext};
use semio_plugin::app::{ArtifactDownloadOutput, ArtifactMediaExportCompletion, ArtifactMediaExportCredit, ArtifactMediaExportResult, ArtifactOutputChunks, ArtifactReservedToolJob, ArtifactSnapshotCloseLease, ArtifactToolCompletion};
use semio_plugin::{ArtifactReservedJob, ArtifactToolPublicationContract, ArtifactToolPublicationLane, EditorApp, EphemeralEmit, Fault, MediaClass, MediaForm, MediaType};
use semio_framework_value_derive::{FromValue, ToValue};
use std::sync::Arc;
use semio_s_artifact_layout_layout_engine_export::LayoutExportRequest;
use semio_s_artifact_layout_layout_engine_export::LayoutExportJob;
use semio_s_artifact_layout_layout_engine_export::LayoutExportKind;
use semio_s_artifact_layout_layout_engine_export::LayoutPublicationSlot;
use semio_s_artifact_layout_layout_engine_export::output_name;
use semio_s_artifact_layout_layout_engine_export::LayoutExportPublication;
use semio_s_artifact_layout_layout_engine_export::LayoutExportPublicationKind;
use semio_s_artifact_layout_layout_engine_export::LayoutExportTurn;
use semio_s_artifact_layout_layout_engine_export::sanitize_filename;
use semio_s_artifact_layout_layout_engine_export::bounded_id;
use semio_s_artifact_layout_layout_engine_export::LAYOUT_MEDIA_EXPORT_SCHEMA;
use semio_s_artifact_layout_layout_engine_export::LAYOUT_MEDIA_EXPORT_TOOL_ID;
use semio_s_artifact_layout_layout_engine_export::LAYOUT_MEDIA_EXPORT_PAYLOAD_SCHEMA;
use semio_s_artifact_layout_layout_engine_json::MAX_LAYOUT_EXPORT_DECODED_ITEMS;
use semio_s_artifact_layout_layout_engine_export::MAX_LAYOUT_EXPORT_OUTPUT_BYTES;
use semio_s_artifact_layout_layout_engine_export::MAX_LAYOUT_EXPORT_RAW_BYTES;
use semio_s_artifact_layout_layout_engine_export::LAYOUT_EXPORT_TOOL_IDS;
use semio_s_artifact_layout_layout_engine_export::LAYOUT_EXPORT_PAYLOAD_SCHEMA;
use semio_s_artifact_layout_layout_engine_export::MAX_LAYOUT_EXPORT_COMMAND_RAW_BYTES;
use semio_s_artifact_layout_layout_editor_commands::LAYOUT_GRANULARITY_ELEMENT;
use semio_s_artifact_layout_layout_editor_commands::LAYOUT_INTERACTION_ELEMENTS;
use semio_s_artifact_layout_layout_editor_commands::LAYOUT_PLAY_APP_ID;
use semio_s_artifact_layout_layout_editor_commands::LayoutInteractionSnapshot;
use semio_s_artifact_layout_layout_editor_commands::layout_select_action_args;
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;

use semio_s_artifact_layout_layout_editor_commands::modes::edit;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::{blueprint, preview};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::LayoutWindowConfig;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::transient::LayoutWindowTransient;
use semio_s_artifact_layout_layout_editor_panels::{catalogue as catalogue_panel, document as document_panel, find as find_panel, inspection as inspection_panel, preflight as preflight_panel, activity as activity_panel};
use semio_s_artifact_layout_layout_editor_panels::preflight::{preflight_rows, run_layout_preflight, PreflightIssue};
use semio_s_artifact_layout_layout_editor_commands::cards;
use semio_s_artifact_layout_layout_editor_panels::terminology::{card_name, card_text, frame_word, layout_labels};
use semio_s_artifact_layout_layout_editor_panels::terminology::LayoutLabels;
use semio_s_artifact_layout_layout_mutations_content::change_data_fields::ChangeDataFields;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_framework::kernel::Effect;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::app::InteractionView;
use semio_plugin::app::{ArtifactMediaExportJobRequest, ArtifactOwnedToolJobRequest, ArtifactReservedToolInput, ArtifactReservedToolJobRequest, ArtifactToolFactoryRegistry};
#[cfg(test)]
use semio_plugin::App;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionDescriptor;
use semio_plugin::ActionKind;
use semio_plugin::AppActionRegistry;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactKindSpec;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::ContextMenuItemSpec;
use semio_plugin::ContextMenuRequest;
use semio_plugin::ContextMenuSurfaceTarget;
use semio_plugin::DraftView;
use semio_plugin::DslValue;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::InteractionRef;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Media;
use semio_plugin::MediaError;
use semio_plugin::MediaPayload;
use semio_plugin::MergeMode;
use semio_s_artifact_layout_layout_editor_commands::config::LayoutConfig;
use semio_s_artifact_layout_layout_editor_commands::config::LayoutConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::OsMediaCapability;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowEngagementStatus;
use semio_plugin::CLEAR_SELECTION_ACTION_ID;
use semio_plugin::INTERACTION_HOVER_ACTION_ID;
use semio_plugin::INTERACTION_SELECT_ACTION_ID;
use semio_plugin::{AppOperationContext};
#[cfg(test)] use serde_json::{json, Value};
use std::collections::HashMap;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Constants
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_BODY_BLUEPRINT;
#[cfg(test)] use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_SURFACE_BLUEPRINT;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_WINDOW_BLUEPRINT;
use semio_s_artifact_layout_layout_editor_panels::catalogue::LAYOUT_PLAY_BODY_CATALOGUE;
use semio_s_artifact_layout_layout_editor_panels::find::LAYOUT_PLAY_BODY_FIND;
use semio_s_artifact_layout_layout_editor_panels::document::LAYOUT_PLAY_BODY_ARTIFACT;
use semio_s_artifact_layout_layout_editor_panels::inspection::LAYOUT_PLAY_BODY_INSPECTION;
use semio_s_artifact_layout_layout_editor_panels::preflight::LAYOUT_PLAY_BODY_PREFLIGHT;
use semio_s_artifact_layout_layout_editor_panels::activity::LAYOUT_PLAY_BODY_ACTIVITY;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::LAYOUT_PLAY_BODY_PREVIEW;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::LAYOUT_PLAY_SURFACE_PREVIEW;
#[cfg(test)] use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::LAYOUT_PLAY_WINDOW_PREVIEW;

#[path = "📋️ui-values-and-context-menus/🦀️.rs"]
mod ui_values_and_context_menus;
pub use ui_values_and_context_menus::{ui_value_bool, ui_value_list, ui_value_number};
use ui_values_and_context_menus::layout_context_menu_items;

#[path = "🧵️retained-command-factories/🦀️.rs"]
mod retained_command_factories;
use retained_command_factories::{LayoutFileJobFactory, LAYOUT_DOCUMENT_FILE_TOOL, LAYOUT_FILE_RAW_BYTES, LAYOUT_FILE_TOOL, LAYOUT_RETAINED_RAW_BYTES, LAYOUT_RETAINED_TOOL_IDS, LAYOUT_RETAINED_WORK_ITEMS, layout_bounded_first_step_tool_proofs, LayoutRetainedCommandJobFactory, LayoutWindowWork};

#[path = "📂️image-picker/🦀️.rs"]
mod image_picker;

#[path = "🎞️reserved-import-job/🦀️.rs"]
mod reserved_import_job;
use reserved_import_job::{LAYOUT_IMPORT_TOOL_ID, LayoutImportJob};

#[path = "🪧️window-engagement-and-labels/🦀️.rs"]
mod window_engagement_and_labels;
pub use window_engagement_and_labels::layout_entity_label;
use window_engagement_and_labels::layout_window_engagement;

#[path = "🕹️layout-play-app/🦀️.rs"]
mod layout_play_app;
pub use layout_play_app::LayoutPlayApp;

use semio_s_artifact_layout_layout_clipboard as clipboard;

pub use semio_s_artifact_layout_layout_editor_manifest::create_layout_app;

#[path = "📤️export-tool-job/🦀️.rs"]
mod export_tool_job;
pub use export_tool_job::LayoutExportJobFactory;
use export_tool_job::{LayoutExportToolJob, LayoutExportToolPayload};

#[path = "🎥️media-export-job-and-factories/🦀️.rs"]
mod media_export_job_and_factories;
pub use media_export_job_and_factories::{LayoutMediaExportJob, LayoutMediaExportJobFactory};

//#region 🔖️Interaction

//#endregion 🔖️Interaction

//#endregion 🔖️Constants

fn local_transform_without_window<T>(_: &T, _: &ArtifactView<'_, LayoutSnapshot>, _: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> { Err(semio_s_artifact_layout_layout_editor_commands::faults::WINDOW_REQUIRED.fault()) }
mod stream_translate { pub type StreamTranslateSelection = super::gumball::TranslateSelection; pub(super) use super::local_transform_without_window as handle; }
mod stream_rotate { pub type StreamRotateSelection = super::gumball::RotateSelection; pub(super) use super::local_transform_without_window as handle; }
mod stream_scale { pub type StreamScaleSelection = super::gumball::ScaleSelection; pub(super) use super::local_transform_without_window as handle; }
mod abort_transform { pub type AbortTransform = super::gumball::TranslateSelection; pub(super) use super::local_transform_without_window as handle; }
mod canvas_double_click { pub type CanvasDoubleClick = super::text_edit::CanvasDoubleClick; pub(super) use super::local_transform_without_window as handle; }
mod edit_text { pub type EditText = super::text_edit::EditText; pub(super) use super::local_transform_without_window as handle; }
mod text_edit_input { pub type TextEditInput = super::text_edit::TextEditInput; pub(super) use super::local_transform_without_window as handle; }
mod text_edit_commit { pub type TextEditCommit = super::text_edit::TextEditCommit; pub(super) use super::local_transform_without_window as handle; }
mod text_edit_cancel { pub type TextEditCancel = super::text_edit::TextEditCancel; pub(super) use super::local_transform_without_window as handle; }
mod style_text_selection { pub type StyleTextSelection = super::text_edit::StyleTextSelection; pub(super) use super::local_transform_without_window as handle; }
mod toggle_bold { pub type ToggleBold = super::text_edit::ToggleBold; pub(super) use super::local_transform_without_window as handle; }
mod toggle_italic { pub type ToggleItalic = super::text_edit::ToggleItalic; pub(super) use super::local_transform_without_window as handle; }
mod insert_page_number { pub type InsertPageNumber = super::text_edit::InsertPageNumber; pub(super) use super::local_transform_without_window as handle; }
mod insert_page_count { pub type InsertPageCount = super::text_edit::InsertPageCount; pub(super) use super::local_transform_without_window as handle; }

mod set_page_format { pub use semio_s_artifact_layout_layout_editor_commands::patch_page::page_format::{set_format as handle, SetPageFormat}; }
mod set_page_orientation { pub use semio_s_artifact_layout_layout_editor_commands::patch_page::page_format::{set_orientation as handle, SetPageOrientation}; }

mod find_next { pub use semio_s_artifact_layout_layout_editor_commands::find_text::{find_next as handle, FindNext}; }
mod find_previous { pub use semio_s_artifact_layout_layout_editor_commands::find_text::{find_previous as handle, FindPrevious}; }
mod replace_text { pub use semio_s_artifact_layout_layout_editor_commands::find_text::{replace_text as handle, ReplaceText}; }
mod replace_all_text { pub use semio_s_artifact_layout_layout_editor_commands::find_text::{replace_all_text as handle, ReplaceAllText}; }
mod set_find { pub use semio_s_artifact_layout_layout_editor_commands::find_text::{set_find as handle, SetFind}; }

mod group_selection { pub use semio_s_artifact_layout_layout_editor_commands::group_selection::{handle, GroupSelection}; }
mod ungroup_selection { pub use semio_s_artifact_layout_layout_editor_commands::group_selection::{handle, UngroupSelection}; }
mod leave_group { pub use semio_s_artifact_layout_layout_editor_commands::group_selection::{handle, LeaveGroup}; }
mod rename_page_group { pub use semio_s_artifact_layout_layout_editor_commands::group_selection::{handle_rename as handle, RenamePageGroup}; }

use semio_s_artifact_layout_layout_editor_commands::pick_image;
use semio_s_artifact_layout_layout_editor_commands::text_edit;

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
        "nudgeSelection" as "nudge-selection" => nudge_selection::NudgeSelection,
        "duplicateSelection" as "duplicate-selection" => duplicate_selection::DuplicateSelection,
        "alignSelection" as "align-selection" => align_selection::AlignSelection,
        "distributeSelection" as "distribute-selection" => distribute_selection::DistributeSelection,
        "orderSelection" as "order-selection" => order_selection::OrderSelection,
        "flagSelection" as "flag-selection" => flag_selection::FlagSelection,
        "arrangePage" as "arrange-page" => arrange_page::ArrangePage,
        "zoomIn" as "zoom-in" => zoom_in::ZoomIn,
        "zoomOut" as "zoom-out" => zoom_out::ZoomOut,
        "zoomActual" as "zoom-actual" => zoom_actual::ZoomActual,
        "pickImportFile" as "pick-import-file" => pick_import_file::PickImportFile,
        "selectNextFrame" as "select-next-frame" => select_next_frame::SelectNextFrame,
        "selectPreviousFrame" as "select-previous-frame" => select_previous_frame::SelectPreviousFrame,
        "canvasDoubleClick" as "canvas-double-click" => canvas_double_click::CanvasDoubleClick,
        "editText" as "edit-text" => edit_text::EditText,
        "textEditInput" as "text-edit-input" => text_edit_input::TextEditInput,
        "textEditCommit" as "text-edit-commit" => text_edit_commit::TextEditCommit,
        "textEditCancel" as "text-edit-cancel" => text_edit_cancel::TextEditCancel,
        "styleTextSelection" as "style-text-selection" => style_text_selection::StyleTextSelection,
        "importDocument" as "import-document" => import_document::ImportDocument,
        "importDocumentRequest" as "import-document-request" => import_document_request::ImportDocumentRequest,
        "exportJson" as "export-json" => export_json::ExportJson,
        "toggleBold" as "toggle-bold" => toggle_bold::ToggleBold,
        "toggleItalic" as "toggle-italic" => toggle_italic::ToggleItalic,
        "setPageFormat" as "set-page-format" => set_page_format::SetPageFormat,
        "setPageOrientation" as "set-page-orientation" => set_page_orientation::SetPageOrientation,
        "findNext" as "find-next" => find_next::FindNext,
        "findPrevious" as "find-previous" => find_previous::FindPrevious,
        "replaceText" as "replace-text" => replace_text::ReplaceText,
        "replaceAllText" as "replace-all-text" => replace_all_text::ReplaceAllText,
        "setFind" as "set-find" => set_find::SetFind,
        "groupSelection" as "group-selection" => group_selection::GroupSelection,
        "ungroupSelection" as "ungroup-selection" => ungroup_selection::UngroupSelection,
        "leaveGroup" as "leave-group" => leave_group::LeaveGroup,
        "renamePageGroup" as "rename-page-group" => rename_page_group::RenamePageGroup,
        "insertPageNumber" as "insert-page-number" => insert_page_number::InsertPageNumber,
        "insertPageCount" as "insert-page-count" => insert_page_count::InsertPageCount,
    }
}

// 🧷️ `app_commands!` addresses each payload module by a single identifier, so every `🎮️commands/*`
// payload module is imported here under its own flat name.
use semio_s_artifact_layout_layout_editor_commands::add_frame;
use semio_s_artifact_layout_layout_editor_commands::add_page;
use semio_s_artifact_layout_layout_editor_commands::canvas;
use semio_s_artifact_layout_layout_editor_commands::canvas_drag_leave;
use semio_s_artifact_layout_layout_editor_commands::canvas_drag_over;
use semio_s_artifact_layout_layout_editor_commands::canvas_drop;
use semio_s_artifact_layout_layout_editor_commands::{export_json, import_document, import_document_request, import_file};
use semio_s_artifact_layout_layout_editor_commands::pick_import_file;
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
use semio_s_artifact_layout_layout_editor_commands::{align_selection, arrange_page, duplicate_selection, flag_selection, nudge_selection, order_selection};
use semio_s_artifact_layout_layout_editor_commands::align_selection as distribute_selection;
use semio_s_artifact_layout_layout_editor_commands::zoom_view;
use semio_s_artifact_layout_layout_editor_commands::select_frame;
use semio_s_artifact_layout_layout_editor_commands::select_frame as select_next_frame;
use semio_s_artifact_layout_layout_editor_commands::select_frame as select_previous_frame;
use semio_s_artifact_layout_layout_editor_commands::zoom_view as zoom_in;
use semio_s_artifact_layout_layout_editor_commands::zoom_view as zoom_out;
use semio_s_artifact_layout_layout_editor_commands::zoom_view as zoom_actual;
//#endregion 🔖️Commands

//#region 🔖️ActionBridge
#[path = "🔀️args-bridge/🦀️.rs"]
mod args_bridge;
//#endregion 🔖️ActionBridge

//#region 🔖️LayoutPlayApp
/// 📦️ The built-in text fonts the layout package declares as package assets, for the plugin assembly's `PluginBuilder::asset`.
pub use semio_s_artifact_layout_layout_engine::scene::text_fonts::text_font_asset_declarations;

//#endregion 🔖️LayoutPlayApp

//#region 🧪️UnitTests
/// 🧪️ Shared test scaffolding for every taxonomy node's own `🧪️Tests` region — a component file must be
/// able to drive the whole app without re-deriving the harness.
#[cfg(all(feature = "testkit", not(test)))]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub mod unit_tests;
//#endregion 🧪️UnitTests

//#region 🪢️TaxonomyMounts
//#endregion 🪢️TaxonomyMounts

//#region 🪢️TaxonomyMounts
#[path = "🌉️wasm/🦀️.rs"]
pub mod wasm;
//#endregion 🪢️TaxonomyMounts
