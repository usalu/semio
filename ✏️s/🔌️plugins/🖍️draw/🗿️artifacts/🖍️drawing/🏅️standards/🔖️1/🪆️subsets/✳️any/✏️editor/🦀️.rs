//! 🖥️ Drawing editor surface — the `ArtifactEditor` impl (dispatch-only), the aggregated command enum
//! and the manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, the window
//! render in `🎭️modes/✏️edit/🪟️windows/🖼️canvas`, panel trees in `📌️panels/*`, labels in
//! `🦀️terminology.rs`, view state in `🦀️config.rs`.
//! This file is a routing table: `handle` → `DrawingCommand::dispatch`, `render` → body-key → node, and a
//! `🔖️Manifest` region that calls one `definition()` per node.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
use semio_s_artifact_draw_drawing_editor_interaction::DRAWING_DEFAULT_UTILITY;
use semio_s_artifact_draw_drawing_editor_interaction::DRAWING_INTERACTION_DOMAIN;
use semio_s_artifact_draw_drawing_editor_interaction::DRAWING_INTERACTION_GRANULARITY;
use semio_s_artifact_draw_drawing_editor_interaction::DRAWING_POINT_DOMAIN;
use semio_s_artifact_draw_drawing_editor_interaction::drawing_manifest_action;
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;

use semio_s_artifact_draw_drawing_editor_commands::artboard::{fit_artboard_to_drawing, set_artboard_size};
use semio_s_artifact_draw_drawing_editor_commands::{flatten_boolean, erase_paths, offset_path, simplify_paths, outline_stroke, preview_path_operation};
use semio_s_artifact_draw_drawing_editor_commands::{copy_style, paste_style};
use semio_s_artifact_draw_drawing_editor_commands::toggle_layer_locked;
use semio_s_artifact_draw_drawing_editor_commands::{new_drawing, new_drawing_answer};
use semio_s_artifact_draw_drawing_editor_commands::{edit_text, text_edit_cancel, text_edit_commit, text_edit_input};
use semio_s_artifact_draw_drawing_editor_commands::view_window::{zoom_in, zoom_out, zoom_actual, fit_artboard, fit_drawing, fit_selection, set_grid_visible, set_rulers_visible, set_grid_spacing};
use semio_s_artifact_draw_drawing_editor_commands::cycle_selection::{gesture_next, gesture_previous};
use semio_s_artifact_draw_drawing_editor_commands::nudge_selection::{nudge_selection_left, nudge_selection_left_fast, nudge_selection_right, nudge_selection_right_fast, nudge_selection_up, nudge_selection_up_fast, nudge_selection_down, nudge_selection_down_fast};
use semio_s_artifact_draw_drawing_editor_tool::{DrawingGesturePreview, DrawingPeerGesture, DrawingSession};
use semio_s_artifact_draw_drawing_editor_commands::{canvas_viewport, set_keep_tool_active, import_image, import_document, add_layer, combine_boolean, commit_document, delete_layer, delete_selection, drop_layer_kind, drop_on_layer_tree, duplicate_layer, engagement_input, engagement_submit, export_document, edit_selection, edit_path, edit_fill, edit_stroke_paint, move_layer, patch_layer, patch_layers, set_active_example, set_camera, set_camera_zoom, load_document_json, set_selected_opacity, replace_document, toggle_layer_visible, set_snap_grid, set_snap_objects, set_tool_option};
use semio_s_artifact_draw_drawing_editor_tool::{canvas_commit_draft, canvas_double_click, canvas_draft_backspace, canvas_escape, canvas_pointer_move, canvas_pointer_up};
use semio_s_artifact_draw_drawing_editor_tool as canvas_pointer_down;
use semio_s_artifact_draw_drawing_editor_tool::modes::edit;
use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas as canvas_window;
use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::config::DrawingCanvasWindowConfig;
use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::transient::DrawingCanvasWindowTransient;
use semio_s_artifact_draw_drawing_editor_interaction::panels::{catalogue as catalogue_panel, layers as layers_panel, properties as properties_panel};
use semio_s_artifact_draw_drawing_editor_interaction::presence::{DrawingPresence, DrawingPresenceMutation};
use semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_scene::identity::SceneIdentity;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA;
use semio_framework_job_registry::{FixedOperationOwner};
use semio_plugin::app::InteractionView;
use semio_plugin::ActionDescriptor;
use semio_plugin::ActionKind;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::FaultCode;
use semio_plugin::FaultOrigin;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::InteractionRef;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::MergeMode;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::UtilityCategory;
use semio_plugin::UtilityDefinition;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowEngagementInput;
use semio_plugin::WindowEngagementStatus;
use semio_os_kernel::os_pack::snapshot::ArtifactPack;
use semio_framework_2d_compute::EngineHandles;
use std::collections::HashMap;

use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::DRAWING_PLAY_BODY_COMPOSITE;
use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::DRAWING_PLAY_WINDOW_CANVAS;
use semio_s_artifact_draw_drawing_editor_interaction::panels::catalogue::DRAWING_PLAY_BODY_CATALOGUE;
use semio_s_artifact_draw_drawing_editor_interaction::panels::layers::DRAWING_PLAY_BODY_LAYERS;
use semio_s_artifact_draw_drawing_editor_interaction::panels::properties::DRAWING_PLAY_BODY_PROPERTIES;

pub use semio_s_artifact_draw_drawing_editor_interaction::{drawing_active_utility, ui_value_bool};

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ `DrawingPlayApp::Command` — the SOLE dispatch surface for drawing's own behavior, covering every
    /// action `create_drawing_app` declares. Field shapes mirror each action's real `args` object.
    /// **Row order is the binary variant ordinal: appending is safe, reordering is a wire-format break.**
    pub enum DrawingCommand for DrawingSnapshot, DrawingMutation, NoConfig, NoConfigMutation, ctx = DrawingSession {
        "replaceDocument" as "replace-document" => replace_document::ReplaceDocument,
        "commitDocument" as "commit-document" => commit_document::CommitDocument,
        "loadDocumentJson" as "document-json" => load_document_json::LoadDocumentJson,
        "setActiveExample" as "active-example" => set_active_example::SetActiveExample,
        "setSelectedOpacity" as "selected-opacity" => set_selected_opacity::SetSelectedOpacity,
        "engagementSubmit" as "engagement-submit" => engagement_submit::EngagementSubmit,
        "addLayer" as "add-layer" => add_layer::AddLayer,
        "dropLayerKind" as "drop-layer-kind" => drop_layer_kind::DropLayerKind,
        "moveLayer" as "move-layer" => move_layer::MoveLayer,
        "deleteLayer" as "delete-layer" => delete_layer::DeleteLayer,
        "duplicateLayer" as "duplicate-layer" => duplicate_layer::DuplicateLayer,
        "toggleLayerVisible" as "toggle-layer-visible" => toggle_layer_visible::ToggleLayerVisible,
        "combineBoolean" as "combine-boolean" => combine_boolean::CombineBoolean,
        "patchLayer" as "patch-layer" => patch_layer::PatchLayer,
        "patchLayers" as "patch-layers" => patch_layers::PatchLayers,
        "setCamera" as "camera" => set_camera::SetCamera,
        "setCameraZoom" as "camera-zoom" => set_camera_zoom::SetCameraZoom,
        "engagementInput" as "engagement-input" => engagement_input::EngagementInput,
        "canvasPointerDown" as "canvas-pointer-down" => canvas_pointer_down::CanvasPointerDown,
        "canvasPointerMove" as "canvas-pointer-move" => canvas_pointer_move::CanvasPointerMove,
        "canvasPointerUp" as "canvas-pointer-up" => canvas_pointer_up::CanvasPointerUp,
        "canvasDoubleClick" as "canvas-double-click" => canvas_double_click::CanvasDoubleClick,
        "canvasCommitDraft" as "canvas-commit-draft" => canvas_commit_draft::CanvasCommitDraft,
        "canvasDraftBackspace" as "canvas-draft-backspace" => canvas_draft_backspace::CanvasDraftBackspace,
        "canvasEscape" as "canvas-escape" => canvas_escape::CanvasEscape,
        "exportDocument" as "export-document" => export_document::ExportDocument,
        "editSelection" as "edit-selection" => edit_selection::EditSelection,
        "editPath" as "edit-path" => edit_path::EditPath,
        "editFill" as "edit-fill" => edit_fill::EditFill,
        "deleteSelection" as "delete-selection" => delete_selection::DeleteSelection,
        "nudgeSelectionLeft" as "nudge-selection-left" => nudge_selection_left::NudgeSelectionLeft,
        "nudgeSelectionLeftFast" as "nudge-selection-left-fast" => nudge_selection_left_fast::NudgeSelectionLeftFast,
        "nudgeSelectionRight" as "nudge-selection-right" => nudge_selection_right::NudgeSelectionRight,
        "nudgeSelectionRightFast" as "nudge-selection-right-fast" => nudge_selection_right_fast::NudgeSelectionRightFast,
        "nudgeSelectionUp" as "nudge-selection-up" => nudge_selection_up::NudgeSelectionUp,
        "nudgeSelectionUpFast" as "nudge-selection-up-fast" => nudge_selection_up_fast::NudgeSelectionUpFast,
        "nudgeSelectionDown" as "nudge-selection-down" => nudge_selection_down::NudgeSelectionDown,
        "nudgeSelectionDownFast" as "nudge-selection-down-fast" => nudge_selection_down_fast::NudgeSelectionDownFast,
        "gestureNext" as "gesture-next" => gesture_next::GestureNext,
        "gesturePrevious" as "gesture-previous" => gesture_previous::GesturePrevious,
        "importImage" as "import-image" => import_image::ImportImage,
        "importDocument" as "import-document" => import_document::ImportDocument,
        "dropOnLayerTree" as "drop-on-layer-tree" => drop_on_layer_tree::DropOnLayerTree,
        "setSnapObjects" as "snap-objects" => set_snap_objects::SetSnapObjects,
        "setSnapGrid" as "snap-grid" => set_snap_grid::SetSnapGrid,
        "setToolOption" as "set-tool-option" => set_tool_option::SetToolOption,
        "setKeepToolActive" as "keep-tool-active" => set_keep_tool_active::SetKeepToolActive,
        "zoomIn" as "zoom-in" => zoom_in::ZoomIn,
        "zoomOut" as "zoom-out" => zoom_out::ZoomOut,
        "zoomActual" as "zoom-actual" => zoom_actual::ZoomActual,
        "fitArtboard" as "fit-artboard" => fit_artboard::FitArtboard,
        "fitDrawing" as "fit-drawing" => fit_drawing::FitDrawing,
        "fitSelection" as "fit-selection" => fit_selection::FitSelection,
        "setGridVisible" as "grid-visible" => set_grid_visible::SetGridVisible,
        "setRulersVisible" as "rulers-visible" => set_rulers_visible::SetRulersVisible,
        "setGridSpacing" as "grid-spacing" => set_grid_spacing::SetGridSpacing,
        "setArtboardSize" as "artboard-size" => set_artboard_size::SetArtboardSize,
        "fitArtboardToDrawing" as "fit-artboard-to-drawing" => fit_artboard_to_drawing::FitArtboardToDrawing,
        "outlineStroke" as "outline-stroke" => outline_stroke::OutlineStroke,
        "copyStyle" as "copy-style" => copy_style::CopyStyle,
        "pasteStyle" as "paste-style" => paste_style::PasteStyle,
        "flattenBoolean" as "flatten-boolean" => flatten_boolean::FlattenBoolean,
        "offsetPath" as "offset-path" => offset_path::OffsetPath,
        "previewPathOperation" as "preview-path-operation" => preview_path_operation::PreviewPathOperation,
        "erasePaths" as "erase-paths" => erase_paths::ErasePaths,
        "simplifyPaths" as "simplify-paths" => simplify_paths::SimplifyPaths,
        "editText" as "edit-text" => edit_text::EditText,
        "textEditInput" as "text-edit-input" => text_edit_input::TextEditInput,
        "textEditCommit" as "text-edit-commit" => text_edit_commit::TextEditCommit,
        "textEditCancel" as "text-edit-cancel" => text_edit_cancel::TextEditCancel,
        "newDrawing" as "new-drawing" => new_drawing::NewDrawing,
        "newDrawingAnswer" as "new-drawing-answer" => new_drawing_answer::NewDrawingAnswer,
        "toggleLayerLocked" as "toggle-layer-locked" => toggle_layer_locked::ToggleLayerLocked,
        "canvasViewport" as "canvas-viewport" => canvas_viewport::CanvasViewport,
        "editStrokePaint" as "edit-stroke-paint" => edit_stroke_paint::EditStrokePaint,
    }
}

// 🧷️ `app_commands!` addresses each payload module by a single identifier, so every `🎮️commands/*`
// payload module is imported here under its own flat name.

//#endregion 🔖️Commands

#[path = "🌉️args-bridge/🦀️.rs"]
pub mod args_bridge;

#[path = "🖱️context-menu/🦀️.rs"]
pub mod context_menu;

//#region 🧵️GestureOperationJobs

#[path = "🖐️gesture-owners/🦀️.rs"]
mod gesture_owners;
pub use gesture_owners::*;

#[path = "⚙️gesture-jobs/🦀️.rs"]
mod gesture_jobs;
pub use gesture_jobs::*;

//#endregion 🧵️GestureOperationJobs

//#region 🧵️BoundedCommands

#[path = "🧾️bounded-commands/🦀️.rs"]
mod bounded_commands;
pub use bounded_commands::*;

/// 🚪️ The export job lives in the IO commands crate; this module pins it to the editor's app and command enum.
pub mod export_job {
    use super::{DrawingCommand, DrawingPlayApp};
    use semio_s_artifact_draw_drawing_editor_io_commands::export as io;
    pub use io::{EXECUTION_CONTRACT, Work};
    pub type App = semio_plugin::EditorApp<DrawingPlayApp>;
    pub type DrawingExportCommandJobFactory = io::DrawingExportCommandJobFactory<App>;
    fn extract(command: &dyn std::any::Any) -> Option<&semio_s_artifact_draw_drawing_editor_commands::export_document::ExportDocument> {
        match command.downcast_ref::<DrawingCommand>()? { DrawingCommand::ExportDocument(payload) => Some(payload), _ => None }
    }
    pub fn build(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<App>>, output: &mut Option<semio_plugin::ErasedToolJob>, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        io::build::<App>(request, output, cx, DrawingCommand::command_id, extract)
    }
    #[cfg(feature = "testkit")]
    pub mod testkit {
        pub use super::io::testkit::*;
        pub fn handoff(work: &mut super::Work, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<super::App>, semio_framework_job::OriginalTurnFailure> {
            super::io::testkit::handoff::<super::App>(work, cx)
        }
    }
}
use export_job::DrawingExportCommandJobFactory;
#[path="🎮️commands/📥️import-image/🧵️admission/🦀️.rs"]
pub mod image_job;
use image_job::DrawingImageCommandJobFactory;
/// 🚪️ The document import job lives in the IO commands crate; this module pins it to the editor's app and command enum.
pub mod import_job {
    use super::{DrawingCommand, DrawingPlayApp};
    use semio_s_artifact_draw_drawing_editor_io_commands::import as io;
    pub use io::{CONTRACT, Work};
    pub type App = semio_plugin::EditorApp<DrawingPlayApp>;
    pub type DrawingImportCommandJobFactory = io::DrawingImportCommandJobFactory<App>;
    fn extract(command: &dyn std::any::Any) -> Option<&semio_s_artifact_draw_drawing_editor_commands::import_document::ImportDocument> {
        match command.downcast_ref::<DrawingCommand>()? { DrawingCommand::ImportDocument(payload) => Some(payload), _ => None }
    }
    pub fn build(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<App>>, output: &mut Option<semio_plugin::ErasedToolJob>, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        io::build::<App>(request, output, cx, DrawingCommand::command_id, extract)
    }
}
use import_job::DrawingImportCommandJobFactory;
/// 🧵️ The path-operation jobs live in the region jobs crate; this module pins them to the editor's app and command enum.
pub mod region_job {
    use semio_s_artifact_draw_drawing_editor_region_jobs as jobs;
    pub use jobs::{build, CONTRACT, FIT_TOLERANCE, FLATTEN_TOLERANCE};
    pub type App = semio_plugin::EditorApp<super::DrawingPlayApp>;
    pub type Work = jobs::Work<App>;
    pub type DrawingRegionCommandJobFactory = jobs::DrawingRegionCommandJobFactory<App>;
}
use region_job::DrawingRegionCommandJobFactory;
pub use semio_s_artifact_draw_drawing_editor_region_jobs::glyph_outline;
impl semio_s_artifact_draw_drawing_editor_region_jobs::RegionCommandSource for DrawingCommand {
    fn region_command(&self) -> Option<semio_s_artifact_draw_drawing_editor_region_jobs::DrawingCommand<'_>> {
        use semio_s_artifact_draw_drawing_editor_region_jobs::DrawingCommand as Region;
        match self {
            Self::EditSelection(payload) => Some(Region::EditSelection(payload)),
            Self::FitArtboardToDrawing(payload) => Some(Region::FitArtboardToDrawing(payload)),
            Self::SetArtboardSize(payload) => Some(Region::SetArtboardSize(payload)),
            Self::OutlineStroke(payload) => Some(Region::OutlineStroke(payload)),
            Self::OffsetPath(payload) => Some(Region::OffsetPath(payload)),
            Self::FlattenBoolean(payload) => Some(Region::FlattenBoolean(payload)),
            Self::ErasePaths(payload) => Some(Region::ErasePaths(payload)),
            Self::SimplifyPaths(payload) => Some(Region::SimplifyPaths(payload)),
            Self::PreviewPathOperation(payload) => Some(Region::PreviewPathOperation(payload)),
            _ => None,
        }
    }
    fn region_command_id(&self) -> &'static str { self.command_id() }
}

//#endregion 🧵️BoundedCommands

//#region 📬️StorePreparation

use semio_s_artifact_draw_drawing_editor_store_preparation::{drawing_document_store_owners, drawing_document_store_owners_source_demands, DrawingArtifactStorePreparationFactory};

//#endregion 📬️StorePreparation

//#region 🧾️ProofCatalogs

#[path = "🔏️proof-catalogs/🦀️.rs"]
mod proof_catalogs;
use proof_catalogs::drawing_bounded_proofs;

//#endregion 🧾️ProofCatalogs

//#region 🔖️DrawingPlayApp

#[path = "🖥️play-app/🦀️.rs"]
mod play_app;
pub use play_app::*;

//#endregion 🔖️DrawingPlayApp

//#region 🔖️Io

/// 🔌️ Relocated verbatim from the `⚙️engine` directory (ticket
/// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES, rule 4: anything returning `AppIo` or
/// referencing an app type lives in `🎛️apps/<app>/`). This app's typed media I/O surface
/// (`AppDefinition.io`) — mirrors the `2d.drawing` `ArtifactKindSpec` literal `create_drawing_app`
/// already declares via `.artifact_kind(...)` (schema/media type/export+import formats copied
/// verbatim), plus the app-specific `vector:out` port (see `drawing_vector_out_port` below).
pub fn drawing_io() -> semio_framework::AppIo {
    semio_framework::AppIo {
        artifact_schema: DRAWING_DOCUMENT_SCHEMA.into(),
        artifact_media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector },
        ports: vec![drawing_vector_out_port()],
        export_formats: Vec::new(),
        import_formats: Vec::new(),
        artifact: semio_framework::ArtifactPresentation { id: "2d.drawing".into(), name: "2D Drawing".into(), dimension: "2d".into(), component_kind: "drawing".into() },
    }
}

/// 🔌️ `vector:out` — the drawing document's current vector content, exported as SVG (workflow port
/// surface; WORKFLOWS-END-TO-END-TYPED-PORTS Wave 2 port recipe). Reuses the existing `2d.drawing`
/// kind (already declared by `create_drawing_app`'s `.artifact_kind(...)`) rather than minting a
/// duplicate — `kind_id` just pins this port to that same catalog entry. `Many`/optional: a
/// consumer (e.g. raster's Vector→Raster-converted `image:in`) may connect before the canvas has
/// any content, or fan out to several consumers at once.
pub fn drawing_vector_out_port() -> semio_framework::MediaPortSpec {
    semio_framework::MediaPortSpec {
        id: "vector:out".into(),
        label: LocalizedLabel::native("Vector", "Vektor"),
        direction: semio_framework::MediaPortDirection::Out,
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector },
        kind_id: Some("2d.drawing".into()),
        required: false,
        multiplicity: semio_framework::PortMultiplicity::Many,
    }
}

/// 🖼️ Exports the mounted completed scene as an SVG `Media` payload for the `vector:out` port: the plan comes from the
/// retained geometry owner and the bytes from the one job-driven SVG writer, so there is exactly one SVG renderer.
pub fn drawing_vector_media(plan: Option<&semio_s_artifact_draw_drawing_scene::preparation::DocumentScenePlan>, document: &DrawingSnapshot) -> Result<Media, MediaError> {
    use std::borrow::Cow;

    let fail = |message: String| MediaError::Payload("vector:out".into(), message);
    let plan = match plan {
        Some(plan) if plan.assets.iter().all(|asset| asset.picture.as_ref().is_some_and(|picture| picture.file.is_some())) => Cow::Borrowed(plan),
        _ => Cow::Owned(prepare_vector_plan(document).map_err(fail)?),
    };
    let nodes = semio_s_artifact_draw_drawing_scene::view::nodes(&plan, None).map_err(|error| fail(error.to_string()))?;
    let [x1, y1, x2, y2] = semio_s_artifact_draw_drawing_scene::view::bounds(document.artboard.as_ref(), &nodes);
    let limits = SvgWriteLimits { view_box: [x1, y1, (x2 - x1).max(1.0), (y2 - y1).max(1.0)], max_output_bytes: 25_165_824, max_work: 1_000_000_000 };
    let svg = svg_from_plan(plan.into_owned(), limits).map_err(fail)?;
    Ok(Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector }, payload: MediaPayload::Structured { schema: "2d.drawing".into(), json: svg } })
}

/// 🧱️ Prepares the exact-file vector plan in finite turns and retires the job's owners.
fn prepare_vector_plan(document: &DrawingSnapshot) -> Result<semio_s_artifact_draw_drawing_scene::preparation::DocumentScenePlan, String> {
    use semio_framework_pixels::{BlockingTurns, EffectTurns};
    use semio_framework_value::RetainedCloneGrant;
    use semio_framework_value_persistent::work::RetainedWorkLedger;
    use semio_s_artifact_draw_drawing_scene::{picture::PicturePixels, preparation::{DocumentSceneLimits, DocumentVectorJob}};
    let authority = RetainedCloneGrant { maximum_items: 1 << 16, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 25, maximum_release_bytes: 1 << 26, maximum_depth: 256 };
    let mut job = DocumentVectorJob::new(document, DocumentSceneLimits { pictures: PicturePixels::SvgFiles, ..Default::default() }, Default::default()).map_err(|error| error.to_string())?;
    let preparation = (|| {
        for _ in 0..1_000_000 {
            let progress = BlockingTurns::new(1 << 24)
                .turn(authority, |effect| job.advance(4096, &mut RetainedWorkLedger::new(authority), effect))
                .map_err(|error| error.to_string())?
                .map_err(|error| error.to_string())?;
            if progress.done {
                return Ok(());
            }
        }
        Err("the drawing scene did not finish preparing".to_string())
    })();
    if preparation.is_err() {
        job.cancel();
    }
    let (mut closing, plan) = job.into_retirement();
    for _ in 0..2_000_000 {
        if closing.terminal_is_empty() {
            break;
        }
        let body = authority.maximum_copy_bytes;
        let demand = closing.next_demand(body).map_err(|error| error.to_string())?;
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let progressed = BlockingTurns::new(1 << 24)
            .turn(grant, |effect| match closing.close_step(body, effect) {
                semio_framework_value::RetainedWorkPoll::Complete(turn) => {
                    let work = turn.work;
                    turn.result.map(|step| work > 0 || step.progress() != Default::default()).map_err(|error| error.to_string())
                }
                semio_framework_value::RetainedWorkPoll::Pending { work } => Ok(work > 0),
            })
            .map_err(|error| error.to_string())??;
        if !progressed && !closing.terminal_is_empty() {
            return Err("drawing scene retirement made no progress".into());
        }
    }
    if !closing.terminal_is_empty() {
        return Err("the drawing scene did not retire".into());
    }
    preparation?;
    plan.ok_or_else(|| "the drawing scene did not publish its prepared plan".to_string())
}

use semio_s_artifact_draw_drawing_write::serializers::artifacts::svg::v1_1::any::write::{SvgWriteJob, SvgWriteLimits};

/// 🧵️ Runs the work-granted SVG writer over a completed plan, then drains its physical page owners under exact grants.
fn svg_from_plan(plan: semio_s_artifact_draw_drawing_scene::preparation::DocumentScenePlan, limits: SvgWriteLimits) -> Result<String, String> {
    use semio_framework_job::OriginalRetirementPump;
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
    let mut job = SvgWriteJob::new(plan, limits);
    let output = (|| {
        let mut previous = None;
        loop {
            let progress = job.advance(4096)?;
            if progress.done {
                break;
            }
            if previous == Some((progress.work, progress.bytes)) {
                return Err("SVG writer made no progress".into());
            }
            previous = Some((progress.work, progress.bytes));
        }
        let pages = job.result().map_err(str::to_owned)?;
        let mut bytes = Vec::new();
        for page in pages.iter() {
            bytes.extend_from_slice(page);
        }
        String::from_utf8(bytes).map_err(|error| error.to_string())
    })();
    job.cancel();
    let (mut retired, _) = job.into_retirement();
    let pump = OriginalRetirementPump::new();
    let refused = || "SVG retirement refused its physical grant".to_string();
    while !retired.terminal_is_empty() {
        let copy = retired.next_copy_byte_demand().map_err(|_| refused())?;
        let release = retired.next_release_byte_demand().map_err(|_| refused())?;
        let body = copy.max(release);
        let demand = retired.next_demand(body).map_err(|_| refused())?;
        let grant = RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: demand.copy_bytes,
            maximum_capacity_bytes: demand.capacity_bytes,
            maximum_release_bytes: demand.release_bytes,
            maximum_depth: demand.depth,
        };
        let mut turn = pump.turn(1 << 24, u64::MAX, || Some(0), grant).map_err(|_| refused())?;
        let (poll, _) = turn.with_effect(|effect| retired.close_step(body, effect))
            .map_err(|_| refused())?.ok_or_else(refused)?;
        let progressed = match poll {
            RetainedWorkPoll::Complete(turn) => {
                let progress = turn.result.map_err(|_| refused())?.progress();
                turn.work > 0 || progress != Default::default()
            }
            RetainedWorkPoll::Pending { work } => work > 0,
        };
        if !progressed && !retired.terminal_is_empty() {
            return Err("SVG retirement made no progress".into());
        }
    }
    output
}
//#endregion 🔖️Io


//#region 🧪️UnitTests
/// 🧪️ Shared test scaffolding for every taxonomy node's own `🧪️Tests` region.
/// 🚪️ Host document-archive door law for the example load (`setActiveExample` → `LoadDocument`).
/// 🌉️ The action bridge folds camelCase keys and JSON values into typed drawing commands.
//#endregion 🧪️UnitTests


/// 📬️ Completion custody lives in the clipboard jobs crate; this module pins its values to the editor's app.
pub mod completion {
    use semio_s_artifact_draw_drawing_editor_clipboard::completion as custody;
    pub use custody::{admit, demand, Cursor, RejectedCompletion};
    pub type App = semio_plugin::EditorApp<super::DrawingPlayApp>;
    pub type Value = custody::Value<App>;
    pub type DrawingCompletionPayload = custody::DrawingCompletionPayload<App>;
}
#[cfg(test)]
#[path="📬️completion/🎟️close/🧪️tests/🦀️.rs"]
mod completion_close_tests;

pub use semio_s_artifact_draw_drawing_model::drawing_fault_notices;

#[cfg(any(test, feature = "testkit"))]
#[path="🧪️tests/🪪️identity/🦀️.rs"]
pub mod identity_test;



//#region 🪢️TaxonomyMounts
pub mod clipboard_job {
    use semio_s_artifact_draw_drawing_editor_clipboard::clipboard_job as jobs;
    pub use jobs::{metadata, MAX_NATIVE_BYTES};
    pub type DrawingClipboardJob = jobs::DrawingClipboardJob<semio_plugin::EditorApp<super::DrawingPlayApp>>;
}
//#endregion 🪢️TaxonomyMounts

#[path="🪆️child/🦀️.rs"]
pub mod child_editor;

#[cfg(test)]
mod vector_media_laws {
    use super::*;

    /// 🖼️ LAW: a drawing no window has rendered still exports its vector media.
    #[test]
    fn a_drawing_without_a_rendered_window_exports_its_vector_media() {
        let document = semio_s_artifact_draw_drawing_model::default_drawing_document("empty", None);
        let media = drawing_vector_media(None, &document).expect("vector media");
        assert!(matches!(&media.payload, MediaPayload::Structured { json, .. } if json.contains("<svg")));
    }

    #[test]
    fn blocking_svg_retires_its_writer_after_a_work_limit() {
        let limits = SvgWriteLimits {
            view_box: [0.0, 0.0, 64.0, 64.0],
            max_output_bytes: 4096,
            max_work: 1,
        };
        let error = svg_from_plan(Default::default(), limits).unwrap_err();
        assert_eq!(error, "drawing.export.svg-work-limit-exceeded");
    }

    #[test]
    fn failed_vector_preparation_retires_already_admitted_picture_files() {
        use semio_s_artifact_draw_drawing_model::{create_drawing_image_layer, default_drawing_document, identity::DrawingIdentity, picture_pixels};

        let mut document = default_drawing_document("invalid-scene", None);
        document.assets.insert("photo", picture_pixels::picture_of(1, 1, vec![[9, 20, 32, 255]]).unwrap());
        document.layers = vec![create_drawing_image_layer(
            DrawingIdentity::admit("missing-image".to_owned().into()).unwrap(),
            "Missing image",
            "unknown-asset",
        )].into();
        assert!(prepare_vector_plan(&document).is_err());
    }
}
