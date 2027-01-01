//! 🖥️ The raster editor app: the unit app struct, its artifact-editor implementation, the body render and the proof carriers.

use super::*;
#[path="🌱️ephemeral/🦀️.rs"]
pub mod original_ephemeral;
use pack::snapshot::ArtifactPack;
use semio_plugin::ArtifactEditor;
use semio_s_artifact_raster_raster_editor_commands::RasterCommand;
use semio_s_artifact_raster_raster_editor_panels::panels;
use crate::config::{RasterConfig, RasterConfigMutation};
use crate::modes::edit::{self, windows::{composite, navigator}};
use crate::presence::{RasterPresence, RasterPresenceMutation};
use crate::terminology::raster_play_labels;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::RASTER_DOCUMENT_SCHEMA;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_framework::ToolExecutionContract;
use semio_plugin::app::InteractionView;
use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use semio_plugin::retained_command::{ArtifactCommandWork, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactReservedToolInput;
use semio_plugin::ArtifactReservedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_framework_artifact_reference::Dialect;
use semio_plugin::DraftView;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::WindowMeasure;
use std::collections::HashMap;
use semio_framework_2d_compute::EngineHandles;
use semio_s_artifact_raster_raster_editor_commands::commands::flatten_layers;
use crate::commands::mask_from_selection;

pub(super) struct RasterCommandProofs;

impl RasterCommandProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<RasterPlayApp>,
        owner_file: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.raster.raster@1/*#editor",
        artifact_schema: "raster.document",
        factory: "RasterRetainedCommandJobFactory",
        factory_type: RasterRetainedCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(65_536, 4_096, 1, 262_144, 7_500),
        tools: [
            "addLayer", "dropLayerKind", "setLayerVisible", "toggleLayerVisible", "deleteLayer", "duplicateLayer", "patchLayer", "patchLayers", "moveLayer",
            "setBrushSize", "setBrushOpacity", "setCompositeViewport", "setCamera", "setCameraZoom", "setActiveExample", "setBrushColor", "setBrushHardness", "nextBrushPreset", "previousBrushPreset", "setPaintTarget", "setMaskValue", "setFillTolerance", "setFilterKind", "setFilterParameter", "paintGradient", "retouchStroke", "setPaintTool", "setImageGrid", "setSelectionMerge", "setSelectionRadius", "recenterComposite", "importPng", "importCube", "importCubeFile", "deleteSelection", "duplicateSelection", "selectAllPixels", "deselectPixels", "invertPixelSelection", "increaseBrushSize", "decreaseBrushSize", "swapColors", "setSecondaryColor", "increaseBrushHardness", "decreaseBrushHardness", "resetColors", "zoomIn", "zoomOut", "zoomToActualSize", "zoomToFit",
            "groupLayers", "ungroupLayers", "raiseLayers", "lowerLayers", "layersToTop", "layersToBottom", "selectLayerAbove", "selectLayerBelow", "extendLayersAbove", "extendLayersBelow",
            "setViewAid", "addGuide", "moveGuide", "removeGuide", "clearGuides", "setSizeOption", "setShapeKind", "beginTextEdit", "cancelTextEdit",
            "editLayerStyle", "toggleDropShadow", "toggleOutline", "pasteLayerStyle", "clearLayerStyle", "copyLayerStyle", "selectOpaquePixels"
        ]
    }

}

pub(super) struct RasterDownloadProofs;
pub(super) struct RasterGeometryProofs;
impl RasterGeometryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner:EditorApp<RasterPlayApp>,
        owner_file:"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller:"s.raster.raster@1/*#editor",
        artifact_schema:"raster.document",
        factory:"RasterGeometryJobFactory",
        factory_type:RasterGeometryJobFactory,
        tools:{"transformLayer"=>raster_geometry_contract(),"transformSelection"=>raster_geometry_contract(),"nudgeLayer"=>raster_geometry_contract(),"resizeImage"=>raster_geometry_contract(),"changeCanvasSize"=>raster_geometry_contract(),"cropCanvas"=>raster_geometry_contract(),"transformCanvas"=>raster_geometry_contract()}
    }
}

pub(super) struct RasterSelectionProofs;
pub(super) struct RasterMaskSelectionProofs;
pub(super) struct RasterStrokeProofs;
impl RasterStrokeProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner:EditorApp<RasterPlayApp>,
        owner_file:"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller:"s.raster.raster@1/*#editor",
        artifact_schema:"raster.document",
        factory:"RasterStrokeJobFactory",
        factory_type:RasterStrokeJobFactory,
        tools:{"strokeSelection"=>raster_stroke_contract()}
    }
}
pub(super) struct RasterLayerBakeProofs;
pub(super) struct RasterPixelEditProofs;
impl RasterPixelEditProofs{
 semio_plugin::bounded_first_step_tool_proofs!{
  owner:EditorApp<RasterPlayApp>,
  owner_file:"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
  controller:"s.raster.raster@1/*#editor",
  artifact_schema:"raster.document",
  factory:"RasterPixelEditJobFactory",
  factory_type:RasterPixelEditJobFactory,
  tools:{
   "paintStroke"=>ToolExecutionContract::resumable(RASTER_PIXEL_EDIT_RAW_BYTES,RASTER_PIXEL_EDIT_DECODED_ITEMS,1024,RASTER_PIXEL_EDIT_OUTPUT_BYTES,7500,64,1),
   "fillRegion"=>ToolExecutionContract::resumable(RASTER_PIXEL_EDIT_RAW_BYTES,RASTER_PIXEL_EDIT_DECODED_ITEMS,1024,RASTER_PIXEL_EDIT_OUTPUT_BYTES,7500,64,1),
   "applyFilter"=>ToolExecutionContract::resumable(RASTER_PIXEL_EDIT_RAW_BYTES,RASTER_PIXEL_EDIT_DECODED_ITEMS,1024,RASTER_PIXEL_EDIT_OUTPUT_BYTES,7500,64,1),
   "transformImage"=>ToolExecutionContract::resumable(RASTER_PIXEL_EDIT_RAW_BYTES,RASTER_PIXEL_EDIT_DECODED_ITEMS,1024,RASTER_PIXEL_EDIT_OUTPUT_BYTES,7500,64,1),
   "magicErase"=>ToolExecutionContract::resumable(RASTER_PIXEL_EDIT_RAW_BYTES,RASTER_PIXEL_EDIT_DECODED_ITEMS,1024,RASTER_PIXEL_EDIT_OUTPUT_BYTES,7500,64,1),
   "fillSelection"=>ToolExecutionContract::resumable(RASTER_PIXEL_EDIT_RAW_BYTES,RASTER_PIXEL_EDIT_DECODED_ITEMS,1024,RASTER_PIXEL_EDIT_OUTPUT_BYTES,7500,64,1)
  }
 }
}
impl RasterLayerBakeProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner:EditorApp<RasterPlayApp>,
        owner_file:"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller:"s.raster.raster@1/*#editor",
        artifact_schema:"raster.document",
        factory:"RasterLayerBakeJobFactory",
        factory_type:RasterLayerBakeJobFactory,
        tools:{"flattenLayers"=>crate::retained_commands::raster_layer_bake_contract(),"mergeDown"=>crate::retained_commands::raster_layer_bake_contract(),"mergeLayers"=>crate::retained_commands::raster_layer_bake_contract(),"addTextLayer"=>crate::retained_commands::raster_layer_bake_contract(),"addShapeLayer"=>crate::retained_commands::raster_layer_bake_contract(),"editLayerContent"=>crate::retained_commands::raster_layer_bake_contract(),"rasterizeLayer"=>crate::retained_commands::raster_layer_bake_contract(),"commitTextEdit"=>crate::retained_commands::raster_layer_bake_contract(),"strokeShape"=>crate::retained_commands::raster_layer_bake_contract()}
    }
}
impl RasterMaskSelectionProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner:EditorApp<RasterPlayApp>,
        owner_file:"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller:"s.raster.raster@1/*#editor",
        artifact_schema:"raster.document",
        factory:"RasterMaskSelectionJobFactory",
        factory_type:RasterMaskSelectionJobFactory,
        tools:{"maskFromSelection"=>crate::retained_commands::raster_mask_selection_contract()}
    }
}
impl RasterSelectionProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner:EditorApp<RasterPlayApp>,
        owner_file:"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller:"s.raster.raster@1/*#editor",
        artifact_schema:"raster.document",
        factory:"RasterSelectPixelsJobFactory",
        factory_type:RasterSelectPixelsJobFactory,
        tools:{"selectPixels"=>crate::retained_commands::raster_select_pixels_contract()}
    }
}

impl RasterDownloadProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<RasterPlayApp>,
        owner_file: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.raster.raster@1/*#editor",
        artifact_schema: "raster.document",
        factory: "RasterDownloadJobFactory",
        factory_type: media_export::RasterDownloadJobFactory,
        tools: {"exportPng" => media_export::RASTER_IMAGE_EXPORT_CONTRACT, "exportJpeg" => media_export::RASTER_IMAGE_EXPORT_CONTRACT, "exportBmp" => media_export::RASTER_IMAGE_EXPORT_CONTRACT, "exportTiff" => media_export::RASTER_IMAGE_EXPORT_CONTRACT, "exportGif" => media_export::RASTER_IMAGE_EXPORT_CONTRACT, "exportWebp" => media_export::RASTER_IMAGE_EXPORT_CONTRACT, "exportSvg" => media_export::RASTER_IMAGE_EXPORT_CONTRACT, "exportPdf" => media_export::RASTER_IMAGE_EXPORT_CONTRACT, "exportJson" => media_export::RASTER_IMAGE_EXPORT_CONTRACT, "exportPsd" => media_export::RASTER_IMAGE_EXPORT_CONTRACT}
    }
}

//#region 🔖️RasterPlayApp
/// 🧪️ B1: unit struct — every former `RasterConfig` field now lives in
/// `crate::editor::raster::config::RasterConfig`, written through `RasterConfigMutation`s.
#[derive(Default)]
pub struct RasterPlayApp;

#[cfg(test)]
#[path="🧪️host-event/🦀️.rs"]
mod host_event_birth_tests;

use semio_s_artifact_raster_raster_editor_layer_preview as layer_preview;

impl ArtifactEditor for RasterPlayApp {
    fn mounted_artifact_commit_enabled() -> bool { true }
    fn mounted_artifact_commit(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, _instance_id: u32, operation: u64, generation: u64, revision: &[u8; 32], incarnation: Option<u64>, stale: bool, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        semio_s_artifact_raster_raster_editor_panels::thumbnail_work::producer::settle(owner, operation, generation, revision, incarnation, stale, cx)
    }
    /// 🔏️ Mounts the retained canonical operation comparator for Raster mutations.
    fn parent_replay_probe_factory() -> Option<semio_os_kernel::ParentReplayProbeFactory<Self::Snapshot, Self::Mutation>> {
        Some(semio_os_kernel::ParentReplayProbeFactory::native())
    }

    /// 📢️ The localized notices of the raster refusals (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        semio_s_artifact_raster_raster_fault_notices::raster_refusal_fault_notices()
    }

    /// 🪞️ The pixel selection these edits move, turn, drop or clear comes back with undo.
    fn config_follows_document_edit(verb: &str) -> bool {
        matches!(verb, "transformImage" | "transformSelection" | "nudgeLayer" | "deleteSelection")
    }

    /// 🪶️ The session settings whose value comes from the command and the session alone. A selection, a fit zoom or a size
    /// option reads the picture and is run again instead.
    fn command_ignores_document(verb: &str) -> bool {
        matches!(verb, "setBrushSize" | "setBrushOpacity" | "setBrushColor" | "setSecondaryColor" | "setBrushHardness" | "swapColors" | "resetColors" | "increaseBrushSize" | "decreaseBrushSize" | "increaseBrushHardness" | "decreaseBrushHardness" | "setFillTolerance" | "setSelectionRadius" | "setSelectionMerge" | "setPaintTool" | "setShapeKind" | "setFilterKind" | "setFilterParameter" | "setViewAid" | "setImageGrid" | "setMaskValue" | "setPaintTarget" | "setCamera" | "setCameraZoom" | "setCompositeViewport")
    }

    /// ⏳️ The layers panel renders the live operations with their Cancel controls; nothing else shows them.
    fn operation_progress_scope() -> semio_framework::kernel::UiDirtyScope {
        semio_framework::kernel::UiDirtyScope::Partial { window_bodies: vec![composite::RASTER_PLAY_BODY_COMPOSITE.to_string()], panel_bodies: vec![crate::panels::document::RASTER_PLAY_BODY_LAYERS.to_string(), crate::panels::inspection::RASTER_PLAY_BODY_PROPERTIES.to_string(), crate::panels::inspection::RASTER_PLAY_BODY_ARRANGE.to_string(), crate::panels::inspection::RASTER_PLAY_BODY_SELECTION.to_string(), crate::panels::inspection::RASTER_PLAY_BODY_FILTER.to_string(), crate::panels::inspection::RASTER_PLAY_BODY_COLORS.to_string(), crate::panels::style::RASTER_PLAY_BODY_LAYER_STYLE.to_string(), crate::panels::inspection::RASTER_PLAY_BODY_IMAGE.to_string()], utilities: false, tools: false, engagements: false, measures: false, labels: false }
    }

    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        debug_assert_eq!(semio_s_artifact_raster_raster_examples::check_carriers(), Ok(()));
        vec![semio_s_artifact_raster_raster_examples::art_raster_sunset::source(), semio_s_artifact_raster_raster_examples::art_raster_demo::source(), semio_s_artifact_raster_raster_examples::art_raster_emblem_study::source()]
    }
    type Snapshot = RasterSnapshot;
    type Mutation = RasterMutation;
    type Config = RasterConfig;
    type ConfigMutation = RasterConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = RasterPresence;
    type PresenceMutation = RasterPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;
    type RenderWork = layer_preview::LayersPreviewWork;

    type Command = RasterCommand;

    const DIALECT: Dialect = semio_s_artifact_raster_raster_model::RASTER_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = RASTER_DOCUMENT_SCHEMA;

    /// 🧬️ The loaded-parent child projection, read off the snapshot's own derived composition fields.
    /// Without it every live envelope load faults with `editor did not declare a loaded-parent child
    /// projection` before the decoded document can replace the store. `assets` declares no child slot
    /// (see `🧬️schema/📸️snapshot`), so the projection is honestly empty.
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("raster.child-projection"), error.to_string()))
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(RasterStorePreparationFactory))
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(store::snapshot_clone_preparation::config_apply_preparation_factory::<RasterConfig, RasterConfigMutation>())
    }

    fn bounded_first_step_tool_proofs()->Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        RasterCommandProofs::bounded_first_step_tool_proofs().into_iter().chain(RasterPixelEditProofs::bounded_first_step_tool_proofs()).chain(RasterDownloadProofs::bounded_first_step_tool_proofs()).chain(RasterSelectionProofs::bounded_first_step_tool_proofs()).chain(RasterStrokeProofs::bounded_first_step_tool_proofs()).chain(RasterMaskSelectionProofs::bounded_first_step_tool_proofs()).chain(RasterLayerBakeProofs::bounded_first_step_tool_proofs()).chain(RasterGeometryProofs::bounded_first_step_tool_proofs()).chain(file_import::proofs()).collect()
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller_id = registry.controller_id().to_string();
        registry.register(RasterRetainedCommandJobFactory::new(&controller_id))?;
        registry.register(file_import::RasterPngFileJobFactory::new(&controller_id))?;
        registry.register(RasterPixelEditJobFactory::new(&controller_id))?;
        registry.register(RasterSelectPixelsJobFactory::new(&controller_id))?;
        registry.register(RasterMaskSelectionJobFactory::new(&controller_id))?;
        registry.register(RasterLayerBakeJobFactory::new(&controller_id))?;
        registry.register(RasterGeometryJobFactory::new(&controller_id))?;
        registry.register(RasterStrokeJobFactory::new(&controller_id))?;
        registry.register(media_export::RasterMediaExportJobFactory::new(&controller_id))?;
        registry.register(media_export::RasterDownloadJobFactory::new(&controller_id))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if media_export::RASTER_DOWNLOAD_TOOL_IDS.iter().any(|tool|original.tool_id==*tool) {return media_export::build_download_job(request, output, construction, cx);}
        if original.tool_id == "importPngFile" { return file_import::build(request, output, cx); }
        if original.tool_id=="selectPixels"{
            if !matches!(&*original.command,RasterCommand::SelectPixels(_)){return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated,"selection command does not match its registered tool").into());}
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request,output,cx,RasterCommand::command_id,RASTER_SELECT_PIXELS_RAW_BYTES,RASTER_RETAINED_WORK_ITEMS,false,|_|semio_s_artifact_raster_raster_editor_commands::commands::select_pixels::SelectPixelsWork::default());
        }
        if original.tool_id=="maskFromSelection"{
            if !matches!(&*original.command,RasterCommand::MaskFromSelection(_)){return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated,"mask command does not match its registered tool").into());}
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request,output,cx,RasterCommand::command_id,RASTER_RETAINED_RAW_BYTES,RASTER_RETAINED_WORK_ITEMS,false,|_|mask_from_selection::MaskFromSelectionWork::default());
        }
        if RASTER_PIXEL_EDIT_TOOL_IDS.contains(&original.tool_id.as_str()){
            if original.command.command_id()!=original.tool_id{return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated,"pixel command does not match its registered tool").into())}
            let tool=original.command.command_id();
            if tool=="paintStroke"{
                return semio_plugin::retained_command::producer::admit_retained_tool_producer(request,output,cx,RasterCommand::command_id,RASTER_PIXEL_EDIT_RAW_BYTES,RASTER_RETAINED_WORK_ITEMS,false,|_|PressedWork::new(semio_s_artifact_raster_raster_editor_commands::commands::paint_stroke::PaintStrokeWork::default()));
            }
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request,output,cx,RasterCommand::command_id,RASTER_PIXEL_EDIT_RAW_BYTES,RASTER_RETAINED_WORK_ITEMS,false,|_|PressedWork::new(semio_s_artifact_raster_raster_editor_commands::commands::pixel_edit::PixelLeafWork::new(tool)));
        }
        if !raster_retained_accepts(&original.tool_id) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Raster command does not match its exact registered tool").into());
        }
        if raster_retained_extent(&original.command, &original.snapshot, &original.interaction_state) != Some(1) {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "the raster document exceeds the retained command's work bound").into());
        }
        let tool_id = original.command.command_id();
        if RASTER_GEOMETRY_TOOL_IDS.contains(&tool_id) {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RasterCommand::command_id, RASTER_RETAINED_RAW_BYTES, RASTER_RETAINED_WORK_ITEMS, false, |_| semio_s_artifact_raster_raster_editor_geometry_work::GeometryWork::new(tool_id));
        }
        if RASTER_STROKE_TOOL_IDS.contains(&tool_id) {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RasterCommand::command_id, RASTER_RETAINED_RAW_BYTES, RASTER_RETAINED_WORK_ITEMS, false, |_| semio_s_artifact_raster_raster_editor_stroke_work::StrokeSelectionWork::default());
        }
        if tool_id == "flattenLayers" {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RasterCommand::command_id, RASTER_RETAINED_RAW_BYTES, RASTER_RETAINED_WORK_ITEMS, false, |_| flatten_layers::LayerBakeWork::<false>::default());
        }
        if tool_id == "mergeDown" {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RasterCommand::command_id, RASTER_RETAINED_RAW_BYTES, RASTER_RETAINED_WORK_ITEMS, false, |_| flatten_layers::LayerBakeWork::<true>::default());
        }
        if tool_id == "mergeLayers" {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RasterCommand::command_id, RASTER_RETAINED_RAW_BYTES, RASTER_RETAINED_WORK_ITEMS, false, |_| semio_s_artifact_raster_raster_editor_merge::MergeLayersWork::default());
        }
        if let Some(tool) = RASTER_LAYER_BAKE_TOOL_IDS.iter().copied().find(|tool| *tool == tool_id) {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RasterCommand::command_id, RASTER_RETAINED_RAW_BYTES, RASTER_RETAINED_WORK_ITEMS, false, |_| semio_s_artifact_raster_raster_editor_content_work::LayerContentWork::new(tool));
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RasterCommand::command_id, RASTER_RETAINED_RAW_BYTES, RASTER_RETAINED_WORK_ITEMS, false, |_| PressedWork::new(BoundedArtifactCommandWork::new(tool_id, raster_retained_reduce, raster_retained_extent)))
    }

    fn build_envelope_decode_owner_bundle() -> Option<store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<Self::Snapshot, Self::Mutation>> {
        Some(semio_s_artifact_raster_raster_host::raster_envelope_decode_owner_bundle())
    }

    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_s_artifact_raster_raster_host::raster_document_store_owners_source_demands()
    }

    fn build_document_store_owners(grant: RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_s_artifact_raster_raster_host::raster_document_store_owners_admission(grant))
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(Box::new(semio_plugin::ArtifactDocumentStoreDisposer::<Self::Snapshot, Self::Mutation>::new()))
    }

    /// 🧹️ The config and draft lanes' owner catalogs are the framework's bounded defaults; their
    /// disposers close through the matching bounded store disposers (forms precedent) — without them
    /// a closing instance faults `interactive-job.close-owned-disposer-missing … config-store`.
    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    /// 👥️ Presence/transient lanes: raster's `RasterPresence` is plain inline data (its own
    /// one-turn retirement in `👥️presence/🦀️.rs`), the transient lane is `NoTransient` — the same
    /// rows forms/process3d declare.
    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(crate::presence::raster_presence_store_disposer())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    /// 🎫️ Names the press of a paint command from its admission on.
    fn command_admitted(command: &RasterCommand, instance: u32, window: Option<&str>, operation: Option<u64>) -> bool {
        crate::retained_commands::admit_press(command, instance, window, operation)
    }

    /// 🎯️ Captures the addressed origin or the Composite named by a Navigator gesture.
    fn retained_typed_window_config_target<'a>(_verb: &str, command: &'a RasterCommand, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        if !matches!(command, RasterCommand::RecenterComposite(_) | RasterCommand::SetCompositeViewport(_) | RasterCommand::SetSelectionMerge(_) | RasterCommand::SetCamera(_) | RasterCommand::SetCameraZoom(_) | RasterCommand::ZoomIn(_) | RasterCommand::ZoomOut(_) | RasterCommand::ZoomToActualSize(_) | RasterCommand::ZoomToFit(_)) { return Ok(None); }
        let view = view.ok_or_else(|| Fault::from("raster-window-view-required"))?;
        let origin = view.window_id.as_deref().and_then(|id| view.window_instances.iter().find(|window| window.id == id)).ok_or_else(|| Fault::from("raster-window-origin-required"))?;
        if let RasterCommand::RecenterComposite(payload) = command {
            if origin.window_kind_id != navigator::RASTER_PLAY_WINDOW_NAVIGATOR { return Err(Fault::from("raster-navigator-window-required")); }
            return Ok(Some((payload.target_window_id.as_str(), composite::RASTER_PLAY_WINDOW_COMPOSITE)));
        }
        let kind = match origin.window_kind_id.as_str() {
            composite::RASTER_PLAY_WINDOW_COMPOSITE => composite::RASTER_PLAY_WINDOW_COMPOSITE,
            navigator::RASTER_PLAY_WINDOW_NAVIGATOR if matches!(command, RasterCommand::SetCamera(_) | RasterCommand::SetCameraZoom(_) | RasterCommand::ZoomIn(_) | RasterCommand::ZoomOut(_) | RasterCommand::ZoomToActualSize(_)) => navigator::RASTER_PLAY_WINDOW_NAVIGATOR,
            _ => return Err(Fault::from("raster-window-kind-invalid")),
        };
        Ok(Some((origin.id.as_str(), kind)))
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        composite::config::register(registry)
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        composite::transient::register(registry)
    }

    /// 📨️ Every host event ends the window's open stroke with zero trace under the reason the tool records: a blur
    /// `blur`, a lost pointer capture `captureLost`, a utility switch or a closing window `retired`, an opened history
    /// edit `frozen`. A remote edit (`BaseMoved`) keeps the stroke: its leaf names points and brush and repaints on any
    /// base. A window with no stroke in flight takes no write.
    fn host_event_demands(event: &semio_plugin::HostEvent) -> Option<semio_framework_value::RetirementDemand> {
        let bytes=match event{semio_plugin::HostEvent::WindowBlurred{..}=>9,semio_plugin::HostEvent::PointerCaptureLost{..}=>16,semio_plugin::HostEvent::UtilityChanged{..}|semio_plugin::HostEvent::ToolChanged{..}|semio_plugin::HostEvent::Retiring{..}=>12,semio_plugin::HostEvent::TimeTravelFrozen{..}=>11,semio_plugin::HostEvent::BaseMoved{..}=>16};
        let header=std::mem::size_of::<RasterCommand>();Some(semio_framework_value::RetirementDemand{copy_bytes:header.saturating_mul(2).saturating_add(bytes),capacity_bytes:header.saturating_add(bytes),depth:1,..Default::default()})
    }

    fn host_event(event: &semio_plugin::HostEvent) -> Option<RasterCommand> {
        use semio_plugin::HostEvent;
        use semio_framework_tool_machine::ToolAbortReason;
        let reason = match event {
            HostEvent::WindowBlurred { .. } => ToolAbortReason::Blur,
            HostEvent::PointerCaptureLost { .. } => ToolAbortReason::CaptureLost,
            HostEvent::UtilityChanged { .. } | HostEvent::ToolChanged { .. } | HostEvent::Retiring { .. } => ToolAbortReason::Retired,
            HostEvent::TimeTravelFrozen { .. } => ToolAbortReason::Frozen,
            HostEvent::BaseMoved { .. } => return Some(RasterCommand::PaintStroke(semio_s_artifact_raster_raster_editor_commands::commands::paint_stroke::PaintStroke{phase:Some("refresh".into()),reason:Some("baseMoved".into()),..Default::default()})),
        };
        Some(RasterCommand::PaintStroke(semio_s_artifact_raster_raster_editor_commands::commands::paint_stroke::PaintStroke { ps: None, layer_id: String::new(), tool: String::new(), xs: Vec::new(), ys: Vec::new(), phase: Some("abort".to_string()), reason: Some(reason.as_str().to_string()), press: None }))
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(crate::config::schema::app_schema_descriptor())
    }

    /// 📄️ Boots on the constant EMPTY shell `empty_raster_snapshot()` (zero layers, zero assets) —
    /// NOT the `📚️examples/🎬️demo` carrier and not even `empty_raster_document()`'s one Background
    /// layer. The document is event-sourced: the initial snapshot is the constant every replica
    /// agrees on, and the shell replays `setActiveExample demo` on every boot so the demo lands
    /// through the bounded `set-active-example` mutations (the same document flow block2d/forms
    /// use). Found at the first react boots of ticket 26/09/05/RASTER-PLUGIN-END-TO-END
    /// (2026-09-16).
    fn reference_birth()->Option<fn()->Result<RasterSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot())
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(raster_io())
    }

    const PAGED_NATURAL_SOURCE_MAXIMUM_BYTES: u32 = semio_s_artifact_raster_raster_import_ingress::MAXIMUM_ENCODED_BYTES as u32;

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(crate::RASTER_PSD_CODEC)
    }

    fn encode_natural_file(snapshot: &RasterSnapshot) -> Result<Vec<u8>, MediaError> {
        semio_s_artifact_raster_raster_io_formats::encode_raster_psd(snapshot)
            .map_err(|error| MediaError::Payload(semio_plugin::NATURAL_FILE_PORT.into(), format!("{error:?}")))
    }

    /// 📂️ Receives the complete original Photoshop file for controlled document loading.
    fn admit_natural_file_decode_owner(
        bytes: &mut Option<Vec<u8>>, _: semio_framework::ToolExecutionContract,
        receiving: &mut Option<semio_plugin::NaturalFileDecodeOwner<RasterSnapshot>>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        semio_s_artifact_raster_raster_editor_psd_ingress::PsdNaturalFileWork::admit_bytes(bytes, receiving, cx)
    }

    /// 🧳️ Receives a picker-owned Photoshop page tree without losing its original authority.
    fn admit_paged_natural_file_decode_owner(
        source: &mut Option<semio_plugin::NaturalFilePagedSource>, _: semio_framework::ToolExecutionContract,
        receiving: &mut Option<semio_plugin::NaturalFileDecodeOwner<RasterSnapshot>>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        semio_s_artifact_raster_raster_editor_psd_ingress::PsdNaturalFileWork::admit_paged(source, receiving, cx)
    }

    /// 📤️ Captures image output in a retained operation with framework-owned cancellation and disposal.
    fn build_media_export_job(request:&mut Option<semio_plugin::ArtifactMediaExportJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_plugin::MediaConstruction,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let accepts = |port: &str, tool: &str| (port == "image:out" && tool == media_export::TOOL_ID)
            || (port == semio_plugin::NATURAL_FILE_PORT && tool == media_export::PSD_MEDIA_TOOL_ID);
        if request.as_ref().is_some_and(|request| !accepts(&request.port, &request.tool_id)) {
            return Err(semio_framework_value::ValueError::invariant("raster media producer requires its exact registered output port").into());
        }
        media_export::RasterImageExportJob::admit_original(request,body,construction,cx)
    }

    fn interaction_topology(doc:&ArtifactView<'_,RasterSnapshot>,_cfg:&ConfigView<'_,RasterConfig>)->Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        Ok(semio_plugin::InteractionTopology {domains:std::collections::BTreeMap::from([(RASTER_INTERACTION_DOMAIN.into(),layer_selection::layer_topology(&doc.snapshot.layers))])})
    }

    fn document_open_selection() -> Option<fn(&RasterSnapshot) -> Option<semio_plugin::InteractionWrite>> {
        Some(|snapshot| {
            let id = layer_selection::initial_paint_layer(&snapshot.layers)?;
            Some(semio_plugin::InteractionWrite::replace(
                RASTER_INTERACTION_DOMAIN,
                crate::RASTER_INTERACTION_GRANULARITY,
                [id.to_owned()],
            ))
        })
    }

    /// 📦️ Batch serializers for structured image media and editable artifact packs.
    fn export_media(port: &str, doc: &ArtifactView<'_, RasterSnapshot>) -> Result<Media, MediaError> {
        match port {
            "image:out" => raster_composite_media(doc.snapshot),
            "artifact:out" => {
                let media_type = Self::io().map_or(MediaType { class: MediaClass::Data, form: MediaForm::Value }, |io| io.artifact_media_type);
                let bytes = doc.snapshot.encode_pack();
                Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🖼️ The original workflow text wire contains one raw PNG Base64 payload.
    fn accepts_original_structured_media(port:&str,schema:&str,media_type:&MediaType)->bool{port=="image:in"&&schema=="2d.image"&&media_type.class==MediaClass::TwoD&&media_type.form==MediaForm::Raster}

    /// 🎞️ Media admission belongs to the reserved retained importer.
    fn import_media(_port:&str,_media:&Media,_doc:&ArtifactView<'_,RasterSnapshot>)->Result<Emit<RasterMutation,RasterConfigMutation,Self::DraftMutation>,MediaError>{Err(MediaError::NotImplemented)}

    /// 🎞️ The ONE reserved route raster owns: `import-media`. Every inbound media delivery goes
    /// through `dispatch_import_media` → `build_artifact_reserved_media_job`, which fails closed
    /// unless this builder hands back a concrete resumable importer — see [`RasterImportJob`].
    fn build_reserved_tool_job(request:&mut Option<ArtifactReservedToolJobRequest<EditorApp<Self>>>,output:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if let Some(admitted)=semio_s_artifact_raster_raster_editor_clipboard::admit::<EditorApp<Self>,{crate::raster_mounted_owner_policy().turn_release_share()}>(request,output,construction,cx)?{return Ok(admitted)}
        if output.is_some(){return semio_plugin::app::admit_reserved_work::<EditorApp<Self>,RasterImportJob>(request,output,construction,cx)}
        let original=request.as_ref().ok_or_else(||semio_framework_value::ValueError::invariant("Raster original reserved request is absent"))?;
        if original.tool_id.as_str()!=RASTER_IMPORT_TOOL_ID{return Ok(false)}
        if !original.raw_wire.is_empty(){return Err(semio_framework_value::ValueError::invariant("Raster reserved import requires decoded media").into())}
        if !matches!(original.input.as_ref(),Some(ArtifactReservedToolInput::Media{..})){return Err(semio_framework_value::ValueError::invariant("Raster reserved import media is absent").into())}
        semio_plugin::app::admit_reserved_work::<EditorApp<Self>,RasterImportJob>(request,output,construction,cx)
    }

    fn clipboard_media_type() -> Option<MediaType> {
        Some(MediaType { class: MediaClass::TwoD, form: MediaForm::Raster })
    }

    fn command_id(command: &RasterCommand) -> &'static str {
        command.command_id()
    }

    /// 📏️ The picked data URL is staged up to exactly what the import command accepts.
    fn import_maximum_bytes(action: &str) -> usize {
        if action == "importPngFile" { crate::commands::import_png::MAX_PAYLOAD_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<RasterCommand>> {
        static PROVIDER: semio_plugin::OriginalActionCommandBridge<RasterCommand> = semio_plugin::OriginalActionCommandBridge(
            <RasterPlayApp as ArtifactEditor>::command_from_action,
            |command| match command {
                RasterCommand::ImportPngFile(_) => file_import::RAW_BYTES,
                _ => semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM,
            },
        );
        Some(&PROVIDER)
    }

    /// 🎯️ See `args_bridge` — without this override the trait default refuses every shell action.
    fn admit_rebased_publication(snapshot: &RasterSnapshot, mutations: &[RasterMutation], locale: &str) -> Result<bool, Fault> {
        let appends = !mutations.is_empty() && mutations.iter().all(|mutation| match mutation {
            RasterMutation::AddLayerAsset(_) => true,
            RasterMutation::CreateLayer(created) => created.parent_id.is_none() && created.index == u32::MAX as usize,
            _ => false,
        });
        if !appends || !mutations.iter().any(|mutation| matches!(mutation, RasterMutation::CreateLayer(_))) {
            return Ok(false);
        }
        semio_s_artifact_raster_raster_import_ingress::image_storage::admit_mutations(snapshot, mutations, locale).map(|_| true)
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        if action == "importPngFile" {
            return crate::commands::import_png::file::ImportPngFile::receive(args).map(RasterCommand::ImportPngFile);
        }
        if action=="selectPixels"{
            use semio_s_artifact_raster_raster_editor_commands::commands::select_pixels::SelectPixels;
            return SelectPixels::from_original_action_value(args).map(RasterCommand::SelectPixels).map_err(semio_framework::FaultFrom::into_fault);
        }
        if action=="maskFromSelection"{
            use semio_s_artifact_raster_raster_editor_commands::commands::mask_from_selection::MaskFromSelection;
            return MaskFromSelection::from_original_action_value(args).map(RasterCommand::MaskFromSelection).map_err(semio_framework::FaultFrom::into_fault);
        }
        let args = args.as_ref();
        args_bridge::command_from_action(action, args)
    }

    fn handle(
        command: &RasterCommand,
        doc: &ArtifactView<'_, RasterSnapshot>,
        cfg: &ConfigView<'_, RasterConfig>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<RasterMutation, RasterConfigMutation, Self::DraftMutation>, Fault> {
        command.dispatch(doc, cfg)
    }

    fn tool_measures(_doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let labels = raster_play_labels(view_state);
        edit::RASTER_TOOLS.into_iter().filter_map(|tool| {
            let options = edit::tools::measures(tool, cfg.snapshot, labels);
            (!options.is_empty()).then(|| (tool.to_owned(), options))
        }).collect()
    }

    fn window_measures(_doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let Some(window_id) = view_state.window_id.as_deref() else { return HashMap::new() };
        let unconfigured = composite::config::RasterCompositeWindowConfig::default();
        let window = composite::config::current_for_window(cfg).unwrap_or(&unconfigured);
        let labels = raster_play_labels(view_state);
        let mut measures = match view_state.active_window_kind_id.as_deref() {
            Some(composite::RASTER_PLAY_WINDOW_COMPOSITE) => composite::window_measures(&window.selection_merge, labels),
            Some(navigator::RASTER_PLAY_WINDOW_NAVIGATOR) => Vec::new(),
            _ => return HashMap::new(),
        };
        if window.camera_initialized || view_state.active_window_kind_id.as_deref() == Some(composite::RASTER_PLAY_WINDOW_COMPOSITE) {
            measures.push(edit::windows::zoom::measure(window.viewport.zoom, labels));
        }
        HashMap::from([(window_id.to_owned(), measures)])
    }

    fn linked_render_window<'a>(body_key: &str, view_state: &'a semio_plugin::ViewModel) -> Option<&'a str> {
        if body_key != navigator::RASTER_PLAY_BODY_NAVIGATOR { return None; }
        navigator::linked_composite(view_state)
    }

    fn mounted_job_prepare_snapshot_read_with_owner(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, operation: semio_plugin::AppRenderOperationContext, snapshot: &RasterSnapshot, _windows: &semio_plugin::WindowConfigOwnerRegistry, _window_transients: &semio_plugin::WindowTransientOwnerRegistry, view: Option<&semio_plugin::ViewModel>, incarnation: u64, _grant: semio_framework_value::RetainedCloneGrant, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        if view.is_none() { return Ok(false); }
        layer_preview::recipient::prepare(owner, operation, snapshot, incarnation, cx)
    }

    fn pending_effects(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &semio_plugin::ArtifactPendingView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>, _view: Option<&semio_plugin::ViewModel>) -> Vec<semio_plugin::plugin_app_close_prelude::Effect> {
        layer_preview::recipient::reconcile(owner, doc)
    }

    fn take_mounted_pending_effects_retry(instance: u32) -> bool { layer_preview::recipient::take_retry(instance) }

    fn mounted_deferred_retirement_pending(instance: u32) -> bool { layer_preview::recipient::maintenance_pending(instance) }

    fn mounted_job_maintenance_phase(instance: u32) -> Option<semio_plugin::MountedOwnerPhaseV1> {
        layer_preview::recipient::maintenance_pending(instance).then_some(semio_plugin::MountedOwnerPhaseV1::Maintenance)
    }

    fn mounted_job_maintenance_demands(instance: u32, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        layer_preview::recipient::retirement_demand(instance, body, false)
    }

    fn mounted_job_maintenance_step(instance: u32, cx: &mut semio_plugin::StepContext<'_>, _grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        layer_preview::recipient::retire(instance, cx, false)
    }

    fn mounted_job_close_demands(instance: u32, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        layer_preview::recipient::retirement_demand(instance, body, true)
    }

    fn mounted_job_close_step(instance: u32, cx: &mut semio_plugin::StepContext<'_>, _grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        layer_preview::recipient::retire(instance, cx, true)
    }

    fn mounted_jobs_terminal_is_empty(instance: u32) -> bool { layer_preview::recipient::terminal_is_empty(instance) }

    fn build_instance_operation_owner() -> Box<dyn semio_plugin::ArtifactInstanceOperationOwner> {
        layer_preview::recipient::job::initialize();
        Box::new(semio_s_artifact_raster_raster_editor_layer_preview::candidate::RasterInstanceOwner::default())
    }

    fn mounted_ui_refresh_panel(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, instance: u32) -> Option<&'static str> {
        owner.inspect_original(|slot: &layer_preview::candidate::RasterInstanceOwner| slot.refresh_pending(instance)).ok().flatten().filter(|pending| *pending).map(|_| crate::panels::document::RASTER_PLAY_BODY_LAYERS)
    }
    fn take_mounted_ui_refresh_panel(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, instance: u32, panel: &'static str) -> bool {
        if panel != crate::panels::document::RASTER_PLAY_BODY_LAYERS { return false; }
        owner.with_original_mut(|slot: &mut layer_preview::candidate::RasterInstanceOwner| Ok(slot.take_refresh(instance))).ok().flatten().unwrap_or(false)
    }

    fn uses_render_work(body_key: &str) -> bool { body_key == crate::panels::document::RASTER_PLAY_BODY_LAYERS }

    fn allows_direct_render_override(body_key: &str) -> bool { Self::uses_render_work(body_key) }

    fn begin_render_work(body_key: &str, cx: &mut semio_plugin::StepContext<'_>) -> Result<Option<Self::RenderWork>, semio_plugin::__job::OriginalTurnFailure> {
        let demand = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::RenderWork>(), depth: 1, ..Default::default() };
        if !Self::uses_render_work(body_key) || cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(None); }
        let work = Self::RenderWork::default();
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(Some(work))
    }

    fn render_work_demand(work: &Self::RenderWork, _maximum_body_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Ok(work.demand()) }

    fn render_with_work_context(
        work: &mut Self::RenderWork,
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        _source: &std::sync::Arc<RasterSnapshot>,
        doc: &ArtifactView<'_, RasterSnapshot>,
        cfg: &ConfigView<'_, RasterConfig>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        if cx.is_cancelled() || cx.should_yield() || !work.step(owner, doc, cx)? { return Ok(None); }
        let selection = interaction.selection(RASTER_INTERACTION_DOMAIN);
        let hover = interaction.hover(RASTER_INTERACTION_DOMAIN, "pointer");
        let selected = &selection.ids;
        let hovered = hover.ids.first().map(String::as_str);
        let row_pointer = work.row_pointer();
        let text = if row_pointer.is_some() {
            let demand = work.demand();
            if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(None); }
            let Some((text, _)) = work.take_text(cx.retained_grant()) else { return Ok(None) };
            cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            Some(text)
        } else { None };
        let text = std::cell::RefCell::new(text);
        let retained = row_pointer.map(|row_pointer| crate::panels::document::RetainedThumbnail { row_pointer, text: &text });
        let mut render = || {
            let identity = doc.committed_render_operation().zip(doc.committed_document_incarnation());
            let Some((operation, incarnation)) = identity else {
                return render_raster_body_with_thumbnail(body_key, doc, None, cfg, view_state, selected, hovered, None, retained.as_ref(), None, false).map_err(Into::into);
            };
            let snapshot = std::ptr::from_ref(doc.snapshot) as usize;
            let source = owner.inspect_original(|instance: &layer_preview::candidate::RasterInstanceOwner| {
                let cache = instance.cache();
                let rows = cache.map_or(0, layer_preview::cache::ThumbnailCache::len);
                let demand = semio_framework_value::RetirementDemand {
                    copy_bytes: std::mem::size_of::<crate::panels::document::RowCandidateCapture<'_>>()
                        + std::mem::size_of::<[Option<(usize, usize, &semio_plugin::UiText)>; layer_preview::cache::ROWS]>()
                        + rows * std::mem::size_of::<semio_plugin::UiText>(),
                    depth: 1, ..Default::default()
                };
                let (collect_work, row_work) = (1 + rows as u64 * 5, 5 + rows.checked_ilog2().unwrap_or(0) as u64);
                let probes = ((cx.fuel_remaining().saturating_sub(43 + collect_work) / row_work) as usize).min(crate::panels::document::RowCandidateCapture::PROBES);
                if probes == 0 || !cx.retained_work_can_enter(demand) { return Ok(None); }
                cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                cx.consume_fuel(collect_work + row_work * probes as u64);
                let (cached, count) = cache.map_or_else(|| ([None; layer_preview::cache::ROWS], 0), |cache| cache.current_rows(snapshot, operation.generation.0, operation.canonical_base_revision, incarnation));
                let capture = crate::panels::document::RowCandidateCapture::new(&cached[..count], probes);
                let result = render_raster_body_with_thumbnail(body_key, doc, None, cfg, view_state, selected, hovered, None, retained.as_ref(), Some(&capture), false);
                Ok::<_, semio_plugin::__job::OriginalTurnFailure>(Some((result, capture.row(), capture.visible())))
            })?.transpose()?.flatten();
            let Some((result, row, visible)) = source else {
                return render_raster_body_with_thumbnail(body_key, doc, None, cfg, view_state, selected, hovered, None, retained.as_ref(), None, false).map_err(Into::into);
            };
            let result = result?;
            owner.with_original_mut(|instance: &mut layer_preview::candidate::RasterInstanceOwner| {
                instance.record_visible(visible, cx)?;
                if row != 0 {
                    let request = layer_preview::candidate::VisibleCandidate { snapshot, row, generation: operation.generation.0, revision: operation.canonical_base_revision, incarnation };
                    if instance.offer(request, cx)? { layer_preview::recipient::note_candidate(operation.app_instance_id); }
                }
                Ok(())
            })?;
            Ok(result)
        };
        let result = render();
        if let Some(unused) = text.into_inner() { work.restore_text(unused); }
        result.map(Some)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        render_raster_body(body_key, doc, None, cfg, view_state, &[], None)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, RasterSnapshot>,
        cfg: &ConfigView<'_, RasterConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        _cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        if body_key == crate::panels::document::RASTER_PLAY_BODY_LAYERS {
            if let (Some(operation), Some(incarnation)) = (doc.committed_render_operation(), doc.committed_document_incarnation()) {
                let access = _owner.with_published_inference(semio_s_artifact_raster_raster_editor_panels::thumbnail_work::producer::SLOT, semio_s_artifact_raster_raster_editor_panels::thumbnail_work::producer::NAME, false, _cx, |session: &mut semio_s_artifact_raster_raster_editor_panels::thumbnail_work::session::RasterThumbnailSession, cx| {
                    let Some(key) = session.committed_key() else { return Ok(None) };
                    let lookup_work = (key.len() as u64 + 1) * (u64::from(semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY.ilog2()) + 1);
                    let work = semio_s_artifact_raster_raster_editor_panels::thumbnail_work::session::RasterThumbnailSession::projection_work();
                    if cx.fuel_remaining() < lookup_work.saturating_add(work) { return Ok(Some(None)); }
                    cx.consume_fuel(lookup_work);
                    let Some(asset) = doc.snapshot.assets.get(key) else { return Ok(None) };
                    let Some(image) = semio_s_artifact_raster_raster_model::raster_asset_image_ref(asset) else { return Ok(None) };
                    let turn = session.project(key, operation.generation.0, &operation.canonical_base_revision, incarnation, image, cx.retained_grant());
                    match turn.result {
                        Ok(Some((projection, progress))) => { cx.consume_retained(progress)?; cx.consume_work(turn.work); Ok(Some(Some(projection))) }
                        Ok(None) => Ok(None),
                        Err(()) => Ok(Some(None)),
                    }
                })?;
                match access {
                    semio_plugin::plugin_app_close_prelude::PublishedAccess::Applied(Some(Some(projection))) => return render_raster_body_with_thumbnail(body_key, doc, None, cfg, view_state, &interaction.selection(RASTER_INTERACTION_DOMAIN).ids, interaction.hover(RASTER_INTERACTION_DOMAIN, "pointer").ids.first().map(String::as_str), Some(&projection), None, None, true).map(Some).map_err(Into::into),
                    semio_plugin::plugin_app_close_prelude::PublishedAccess::Applied(Some(None)) | semio_plugin::plugin_app_close_prelude::PublishedAccess::Busy => return render_raster_body_with_thumbnail(body_key, doc, None, cfg, view_state, &interaction.selection(RASTER_INTERACTION_DOMAIN).ids, interaction.hover(RASTER_INTERACTION_DOMAIN, "pointer").ids.first().map(String::as_str), None, None, None, false).map(Some).map_err(Into::into),
                    _ => {}
                }
            }
            return render_raster_body_with_thumbnail(body_key, doc, None, cfg, view_state, &interaction.selection(RASTER_INTERACTION_DOMAIN).ids, interaction.hover(RASTER_INTERACTION_DOMAIN, "pointer").ids.first().map(String::as_str), None, None, None, false).map(Some).map_err(Into::into);
        }
        let stroke=if body_key==composite::RASTER_PLAY_BODY_COMPOSITE{doc.render_operation_ref().and_then(|operation|transient.window::<composite::transient::RasterCompositeWindowTransientOwner>().and_then(|window|composite::transient::cached_stroke_preview(window,&operation.canonical_base_revision)))}else{None};
        let draft=if body_key==composite::RASTER_PLAY_BODY_COMPOSITE&&stroke.is_none(){semio_s_artifact_raster_raster_editor_draft_preview::draft_preview(&interaction.selection(RASTER_INTERACTION_DOMAIN).ids,doc.snapshot,cfg.snapshot)}else{None};
        let preview=stroke.or(draft.as_ref());
        let tree=render_raster_body(body_key,doc,preview,cfg,view_state,&interaction.selection(RASTER_INTERACTION_DOMAIN).ids,interaction.hover(RASTER_INTERACTION_DOMAIN,"pointer").ids.first().map(String::as_str));
        if let Some(draft)=draft{semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(draft);}
        tree.map(Some).map_err(Into::into)
        }
}

/// 🖼️ Projects live selection into both paint windows without a second selection store; the Composite window paints
/// `preview` (the committed document with its stroke in flight) when it holds one.
pub(super) fn render_raster_body(body_key: &str, doc: &ArtifactView<'_, RasterSnapshot>, preview: Option<&RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>, view_state: &semio_plugin::ViewModel, selected_ids: &[String], hovered_id: Option<&str>) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    render_raster_body_with_thumbnail(body_key, doc, preview, cfg, view_state, selected_ids, hovered_id, None, None, None, true)
}

fn render_raster_body_with_thumbnail(body_key: &str, doc: &ArtifactView<'_, RasterSnapshot>, preview: Option<&RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>, view_state: &semio_plugin::ViewModel, selected_ids: &[String], hovered_id: Option<&str>, thumbnail: Option<&crate::panels::document::ThumbnailProjection>, retained: Option<&crate::panels::document::RetainedThumbnail<'_>>, capture: Option<&crate::panels::document::RowCandidateCapture<'_>>, scan: bool) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let document = preview.unwrap_or(doc.snapshot);
        let config = cfg.snapshot;
        let active_utility = view_state.window_input().unwrap_or("selectLayers");
        let labels = raster_play_labels(view_state);
        let windows = semio_plugin::TreeWindows::for_body(view_state, body_key);
        let requests = semio_plugin::WindowResourceRequests::scene(view_state, body_key);
        let node = match body_key {
            composite::RASTER_PLAY_BODY_COMPOSITE => {
                 let merge = composite::config::current_for_window(cfg).map_or("replace", |window| window.selection_merge.as_str());
                 let press_window = doc.render_operation_ref().map(|operation| operation.app_instance_id).zip(view_state.window_id.as_deref());
                 composite::render_with_presses(document, config, composite::config::current_for_window(cfg), active_utility, merge, selected_ids, hovered_id, selection_cancellation(doc.operations(),view_state.window_id.as_deref()), view_state.locale, requests.as_ref(), press_window, doc.history)?
             },
            navigator::RASTER_PLAY_BODY_NAVIGATOR => navigator::render(document, config, composite::config::current_for_window(cfg), doc.linked_window_config(), active_utility, selected_ids, hovered_id, view_state.locale, requests.as_ref())?,
            crate::panels::document::RASTER_PLAY_BODY_LAYERS => if let Some(capture) = capture { crate::panels::document::render_with_candidate(document, config, labels, &windows, retained, capture)? } else if let Some(retained) = retained { crate::panels::document::render_with_retained_uri(document, config, labels, &windows, retained)? } else { crate::panels::document::render_with_thumbnail(document, config, labels, &windows, thumbnail, scan)? },
            crate::panels::masks::RASTER_PLAY_BODY_MASKS => crate::panels::masks::render(document, config, labels, &windows)?,
            crate::panels::catalogue::RASTER_PLAY_BODY_CATALOGUE => crate::panels::catalogue::render(labels, &windows)?,
            crate::panels::inspection::RASTER_PLAY_BODY_PROPERTIES => crate::panels::inspection::render(document, config, selected_ids, labels)?,
            crate::panels::inspection::RASTER_PLAY_BODY_ARRANGE => crate::panels::inspection::render_arrange(document, config, selected_ids, labels)?,
            crate::panels::inspection::RASTER_PLAY_BODY_SELECTION => crate::panels::inspection::render_selection(document, config, selected_ids, labels)?,
            crate::panels::inspection::RASTER_PLAY_BODY_FILTER => crate::panels::inspection::render_filter(document, config, selected_ids, labels)?,
            crate::panels::inspection::RASTER_PLAY_BODY_COLORS => crate::panels::inspection::render_colors(config, selected_ids, labels)?,
            crate::panels::style::RASTER_PLAY_BODY_LAYER_STYLE => crate::panels::style::render(document, config, selected_ids, labels)?,
            crate::panels::inspection::RASTER_PLAY_BODY_IMAGE => crate::panels::inspection::render_image(document, config, labels)?,
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "raster unknown-body label admission failed"))?,
        };
        let node=if (body_key==crate::panels::document::RASTER_PLAY_BODY_LAYERS||body_key==crate::panels::inspection::RASTER_PLAY_BODY_PROPERTIES||body_key==crate::panels::inspection::RASTER_PLAY_BODY_ARRANGE||body_key==crate::panels::inspection::RASTER_PLAY_BODY_SELECTION||body_key==crate::panels::inspection::RASTER_PLAY_BODY_FILTER||body_key==crate::panels::inspection::RASTER_PLAY_BODY_COLORS||body_key==crate::panels::style::RASTER_PLAY_BODY_LAYER_STYLE||body_key==crate::panels::inspection::RASTER_PLAY_BODY_IMAGE)&&!doc.operations().is_empty() {
            use semio_plugin::{Buildable,HasBase,HasChildren};
            let progress=semio_plugin::app::operation_progress::operation_progress_controls(doc.operations(),RASTER_PLAY_CONTROLLER_ID,view_state.locale)?;
            semio_ui_contract::column().try_id("raster.layers.with-progress").map_err(|_|semio_plugin::PluginAssemblyError::new("ui.fixed-capacity","raster progress container"))?.try_children([progress,node]).map_err(|_|semio_plugin::PluginAssemblyError::new("ui.fixed-capacity","raster progress children"))?.try_build().map_err(|_|semio_plugin::PluginAssemblyError::new("ui.fixed-capacity","raster progress build"))?
        }else{node};
        Ok(semio_plugin::built_to_component_tree(node))
}

/// ⎋️ Only one exact admitted selection owner is offered to its original window; the host checks actor authority.
fn selection_cancellation(operations:&[semio_plugin::ArtifactOperationProgress],window:Option<&str>)->Option<semio_plugin::Paint2dSelectionCancellation>{
    let window=window?;
    let mut matching=operations.iter().filter(|operation|operation.tool_id=="selectPixels"&&!operation.cancelling&&operation.window_id.as_deref()==Some(window));
    let operation=matching.next()?;
    if matching.next().is_some(){return None;}
    Some(semio_plugin::Paint2dSelectionCancellation{actor:operation.actor.clone(),app_instance_id:operation.app_instance_id,window_id:window.into(),operation_id:format!("{:016x}",operation.operation_id),generation:format!("{:016x}",operation.generation)})
}

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this editor leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<super::RasterPlayApp>>(crate::editor::raster::create_raster_app).await;
    }
}
