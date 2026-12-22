//! 🧵️ Retained command routes: tool ids, publication contracts, the bounded extent and reducer, and the job factory.

use super::*;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_s_artifact_raster_raster_editor_commands::RasterCommand;
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::RASTER_DOCUMENT_SCHEMA;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError};
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoDraftMutation;

//#region 🧵️RetainedCommands
/// 🧵️ Document and session command routes; PNG download has a separate resumable host-only factory.
pub const RASTER_RETAINED_TOOL_IDS: &[&str] = &[
    "addLayer",
    "dropLayerKind",
    "setLayerVisible",
    "toggleLayerVisible",
    "deleteLayer",
    "duplicateLayer",
    "patchLayer",
    "patchLayers",
    "moveLayer",
    "setBrushSize",
    "setBrushOpacity",
    "setCompositeViewport",
    "setCamera",
    "setCameraZoom",
    "setActiveExample",
    "setBrushColor",
    "setBrushHardness",
    "setPaintTarget",
    "setMaskValue",
    "setFillTolerance",
    "setFilterKind",
    "setFilterAmount",
    "setImageGrid",
    "setSelectionMerge",
    "setSelectionRadius",
    "recenterComposite",
    "importPng",
    "deleteSelection",
    "duplicateSelection",
    "selectAllPixels",
    "deselectPixels",
    "invertPixelSelection",
    "increaseBrushSize",
    "decreaseBrushSize",
    "swapColors",
    "setSecondaryColor",
];

pub const RASTER_PIXEL_EDIT_TOOL_IDS:&[&str]=&["paintStroke","fillRegion","applyFilter","transformImage","fillSelection"];
const PIXEL_POINTS:usize=semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RASTER_STROKE_MAXIMUM_POINTS;
const PIXEL_LEAF_POINTS:usize=semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RASTER_STROKE_MAXIMUM_LEAF_POINTS;
const PIXEL_FIELD:usize=semio_s_artifact_raster_raster_model::RASTER_OWNED_FIELD_BYTES;
pub const RASTER_PIXEL_EDIT_RAW_BYTES:usize=2*PIXEL_POINTS*25+2*PIXEL_FIELD*6+(16+16+64)*6+512;
pub const RASTER_PIXEL_EDIT_DECODED_ITEMS:usize=2*PIXEL_POINTS+64;
pub const RASTER_PIXEL_EDIT_OUTPUT_BYTES:usize=16_777_216*52+2+PIXEL_LEAF_POINTS*60+2+4*PIXEL_FIELD*6+2*64*6+8192;
pub fn raster_pixel_edit_contract()->ToolExecutionContract{ToolExecutionContract::resumable(RASTER_PIXEL_EDIT_RAW_BYTES,RASTER_PIXEL_EDIT_DECODED_ITEMS,1024,RASTER_PIXEL_EDIT_OUTPUT_BYTES,7500,64,1)}

pub(super) const RASTER_RETAINED_PAYLOAD_SCHEMA: &str = "raster.tool-command.v1";

pub(super) const RASTER_RETAINED_RAW_BYTES: usize = 65_536;
pub const RASTER_SELECT_PIXELS_RAW_BYTES:usize=2*1_048_576+3*4096*6+65_536;
pub const RASTER_SELECT_PIXELS_OUTPUT_BYTES:usize=16_777_216*64+8192;
pub fn raster_select_pixels_contract()->ToolExecutionContract{ToolExecutionContract::resumable(RASTER_SELECT_PIXELS_RAW_BYTES,4096,1024,RASTER_SELECT_PIXELS_OUTPUT_BYTES,7500,64,1)}
pub const RASTER_MASK_SELECTION_RAW_BYTES:usize=3*semio_s_artifact_raster_raster_model::RASTER_OWNED_FIELD_BYTES*6+65_536;
pub const RASTER_MASK_SELECTION_OUTPUT_BYTES:usize=16_777_216*4*4+4*semio_s_artifact_raster_raster_model::RASTER_OWNED_FIELD_BYTES*6+8192;
pub fn raster_mask_selection_contract()->ToolExecutionContract{
    let work=1+semio_s_artifact_raster_raster_model::RasterImagePayload::owned_birth_work();
    ToolExecutionContract::resumable(RASTER_MASK_SELECTION_RAW_BYTES,4096,work,RASTER_MASK_SELECTION_OUTPUT_BYTES,7500,64,1)
}
pub const RASTER_LAYER_BAKE_TOOL_IDS:&[&str]=&["flattenLayers","mergeDown"];
pub const RASTER_LAYER_BAKE_OUTPUT_BYTES:usize=16_777_216*4*4+4096*(4096*6+512)+64*(4096*6+128)+65_536;
pub fn raster_layer_bake_contract()->ToolExecutionContract{ToolExecutionContract::resumable(RASTER_RETAINED_RAW_BYTES,4096,1024,RASTER_LAYER_BAKE_OUTPUT_BYTES,7500,64,1)}

pub(super) const RASTER_RETAINED_WORK_ITEMS: usize = 4_096;

/// 🛣️ Publication lanes per route, read off each handler's own `Emit` in `🎮️commands/*/🦀️.rs` — the
/// document verbs build `Emit { artifact_mutations, .. }`/`Emit::mutations(..)` over
/// `RasterMutation` and never touch the config, while the session verbs build `Emit::config(..)`
/// over `RasterConfigMutation` and never touch the document. `paintStroke` alone also writes the window-transient lane:
/// a streamed stroke's tool state lives in the Composite window between its dispatches. No raster handler emits the
/// document and the config lane together, a draft or a presence.
///
/// 🎬️ `setActiveExample` is a document verb, not a session one: raster has no whole-document replace
/// mutation, so `🎮️commands/🎬️set-active-example` spells loading an example as an ordered batch of
/// real `RasterMutation`s (delete every root layer, re-point the asset pool, plant the example forest)
/// — the Artifact lane, exactly like every other layer verb.
///
/// `ActionKind::View` declarations in `🔖️Manifest` (ticket 26/07/31 — camera is runtime state, never a
/// document field, and there is no `RasterOperation::SetCamera`); `Config` is precisely the lane that
/// says "this route publishes into the config store, not into artifact history".
pub(super) const RASTER_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "addLayer", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "dropLayerKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setLayerVisible", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "toggleLayerVisible", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "deleteLayer", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "duplicateLayer", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchLayer", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchLayers", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "moveLayer", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setBrushSize", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setBrushOpacity", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setBrushColor", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setBrushHardness", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract {tool_id:"setPaintTarget",lanes:&[ArtifactToolPublicationLane::Config]},
    ArtifactToolPublicationContract {tool_id:"setMaskValue",lanes:&[ArtifactToolPublicationLane::Config]},
    ArtifactToolPublicationContract { tool_id: "setFillTolerance", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setFilterKind", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setFilterAmount", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setImageGrid", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setSelectionRadius", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setSelectionMerge", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "recenterComposite", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setCompositeViewport", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setCameraZoom", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "importPng", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "deleteSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "duplicateSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "selectAllPixels", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "deselectPixels", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "invertPixelSelection", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "increaseBrushSize", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "decreaseBrushSize", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "swapColors", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setSecondaryColor", lanes: &[ArtifactToolPublicationLane::Config] },
];

pub fn raster_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(RASTER_RETAINED_RAW_BYTES, 4_096, 1, 262_144, 7_500)
}

pub(super) fn raster_retained_accepts(tool:&str)->bool{RASTER_RETAINED_TOOL_IDS.contains(&tool)||RASTER_LAYER_BAKE_TOOL_IDS.contains(&tool)||RASTER_PIXEL_EDIT_TOOL_IDS.contains(&tool)}

/// 📏️ One bounded first step per retained route, admitted only while the WHOLE layer tree (groups and
/// their nested children, via `flatten_raster_layers`) plus the asset pool plus this edit fit inside
/// `RASTER_RETAINED_WORK_ITEMS`. `layers.len()` alone would understate a grouped document, so the
/// recursive walk is used rather than the top-level count.
pub(super) fn raster_retained_extent(command: &RasterCommand, snapshot: &RasterSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    if !raster_retained_accepts(command.command_id()) {
        return None;
    }
    let items = semio_s_artifact_raster_raster_model::flatten_raster_layers(&snapshot.layers).len().checked_add(snapshot.assets.len())?.checked_add(1)?;
    (items <= RASTER_RETAINED_WORK_ITEMS).then_some(1)
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

#[expect(clippy::too_many_arguments, reason = "Implements the framework ArtifactCommandReducer callback signature.")]
pub(super) fn raster_retained_reduce(
    command: &RasterCommand,
    snapshot: &RasterSnapshot,
    config: &RasterConfig,
    history: &semio_plugin::HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<RasterPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<RasterMutation, RasterConfigMutation, NoDraftMutation>, Fault> {
    use crate::modes::edit::windows::composite::{self, config::{self as window_config, RasterCompositeWindowConfigSet}};

    if let RasterCommand::RecenterComposite(payload) = command {
        let patch = semio_s_artifact_raster_raster_editor_commands::commands::recenter_composite::recenter_patch(payload.x, payload.y)?;
        let context = context.ok_or_else(|| Fault::from("raster-composite-window-required"))?;
        let view = context.view_state.as_deref().ok_or_else(|| Fault::from("raster-composite-window-required"))?;
        context.window_config.as_ref().filter(|window| {
            window.window_id() == payload.target_window_id.as_str()
                && window.window_kind_id() == composite::RASTER_PLAY_WINDOW_COMPOSITE
        }).ok_or_else(|| Fault::from("raster-composite-window-stale"))?;
        let target_view = view.scope_window_instance(&payload.target_window_id).ok_or_else(|| Fault::from("raster-composite-window-stale"))?;
        let mut emit = Emit::default();
        emit.window_config_mutations.push(window_config::addressed(&target_view, patch)?);
        return Ok(emit);
    }

    if let RasterCommand::DeleteSelection(_) | RasterCommand::DuplicateSelection(_) | RasterCommand::SelectAllPixels(_) | RasterCommand::DeselectPixels(_) | RasterCommand::InvertPixelSelection(_) = command {
        use semio_s_artifact_raster_raster_editor_commands::commands::{delete_selection, deselect_pixels, duplicate_selection, invert_pixel_selection, select_all_pixels};
        let layer = match interaction.selection.get(crate::RASTER_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice()) {
            Some([layer]) => layer.as_str(),
            _ => return Err(Fault::from("raster.selection.one-layer-required")),
        };
        let document = ArtifactView::with_operation(snapshot, history, operation.clone());
        let session = ConfigView { snapshot: config, window: None };
        return match command {
            RasterCommand::DeleteSelection(_) => delete_selection::on_layer(layer, &document, &session),
            RasterCommand::DuplicateSelection(_) => duplicate_selection::on_layer(layer, &document, &session),
            RasterCommand::SelectAllPixels(_) => select_all_pixels::on_layer(layer, &session),
            RasterCommand::DeselectPixels(_) => deselect_pixels::on_layer(layer, &session),
            _ => invert_pixel_selection::on_layer(layer, &session),
        };
    }

    let patch = match command {
        RasterCommand::SetSelectionMerge(payload) => {
            if !semio_s_artifact_raster_raster_editor_commands::commands::set_selection_merge::valid(&payload.value) {
                return Err(Fault::from("raster.selection-merge-invalid"));
            }
            RasterCompositeWindowConfigSet { selection_merge: Some(payload.value.clone()), ..Default::default() }
        }
        RasterCommand::SetCamera(payload) => RasterCompositeWindowConfigSet {
            x: Some(payload.camera.x), y: Some(payload.camera.y), zoom: Some(payload.camera.zoom),
            camera_initialized: Some(true), ..Default::default()
        },
        RasterCommand::SetCameraZoom(payload) => RasterCompositeWindowConfigSet {
            zoom: Some(payload.zoom), camera_initialized: Some(true), ..Default::default()
        },
        RasterCommand::SetCompositeViewport(payload) => {
            if !payload.width.is_finite() || !payload.height.is_finite() || payload.width < 0.0 || payload.height < 0.0 {
                return Err(Fault::from("raster-viewport-invalid"));
            }
            RasterCompositeWindowConfigSet {
                viewport_width: Some(payload.width), viewport_height: Some(payload.height), ..Default::default()
            }
        }
        _ => return command.dispatch(&ArtifactView::with_operation(snapshot, history, operation.clone()), &ConfigView { snapshot: config, window: None }),
    };
    if !patch.camera_is_valid() {
        return Err(Fault::from("raster-camera-invalid"));
    }
    let view = context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::from("raster-window-required"))?;
    let mutation = match command {
        RasterCommand::SetSelectionMerge(_) | RasterCommand::SetCompositeViewport(_) => window_config::addressed(view, patch)?,
        _ => window_config::addressed_for_window(view, patch)?,
    };
    let mut emit = Emit::default();
    emit.window_config_mutations.push(mutation);
    Ok(emit)
}

/// 🏭️ The app-owned retained command job factory — `factory_type:` in the proof block below binds this
/// exact Rust type to `EditorApp<RasterPlayApp>`, which is what turns a bare (and therefore
/// `interactive-job.missing-owned-reducer`) proof into an exact-owner proof.
pub struct RasterRetainedCommandJobFactory {
    pub(super) keys: Vec<ToolFactoryKey>,
}

impl RasterRetainedCommandJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: RASTER_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for RasterRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<RasterPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<RasterPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        RASTER_RETAINED_PAYLOAD_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        raster_retained_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: RASTER_RETAINED_RAW_BYTES, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for RasterRetainedCommandJobFactory {
    type Owner = EditorApp<RasterPlayApp>;
    const TOOL_IDS: &'static [&'static str] = RASTER_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = RASTER_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = RASTER_PUBLICATION_CONTRACTS;
}

pub struct RasterPixelEditJobFactory{keys:Vec<ToolFactoryKey>}
impl RasterPixelEditJobFactory{pub fn new(controller_id:&str)->Self{Self{keys:RASTER_PIXEL_EDIT_TOOL_IDS.iter().map(|id|ToolFactoryKey::new(controller_id,*id)).collect()}}}
impl semio_framework::ToolJobFactory for RasterPixelEditJobFactory{
 type Payload=ArtifactRetainedCommandPayload<EditorApp<RasterPlayApp>>;
 type Job=ArtifactRetainedCommandJob<EditorApp<RasterPlayApp>>;
 fn keys(&self)->&[ToolFactoryKey]{&self.keys}
 fn payload_schema_id(&self)->&str{RASTER_RETAINED_PAYLOAD_SCHEMA}
 fn classification(&self)->InteractiveJobClassification{InteractiveJobClassification::Migrated}
 fn execution_contract(&self)->ToolExecutionContract{raster_pixel_edit_contract()}
 semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:RASTER_PIXEL_EDIT_RAW_BYTES,checkpoint_resume:false);
}
impl ArtifactOwnedToolJobFactory for RasterPixelEditJobFactory{
 type Owner=EditorApp<RasterPlayApp>;
 const TOOL_IDS:&'static[&'static str]=RASTER_PIXEL_EDIT_TOOL_IDS;
 const DOCUMENT_SCHEMA:&'static str=RASTER_DOCUMENT_SCHEMA;
 const PUBLICATION_CONTRACTS:&'static[ArtifactToolPublicationContract]=&[
  ArtifactToolPublicationContract{tool_id:"paintStroke",lanes:&[ArtifactToolPublicationLane::Artifact,ArtifactToolPublicationLane::WindowTransient]},
  ArtifactToolPublicationContract{tool_id:"fillRegion",lanes:&[ArtifactToolPublicationLane::Artifact]},
  ArtifactToolPublicationContract{tool_id:"applyFilter",lanes:&[ArtifactToolPublicationLane::Artifact]},
  ArtifactToolPublicationContract{tool_id:"transformImage",lanes:&[ArtifactToolPublicationLane::Artifact]},
  ArtifactToolPublicationContract{tool_id:"fillSelection",lanes:&[ArtifactToolPublicationLane::Artifact]},
 ];
}

pub struct RasterSelectPixelsJobFactory {keys:Vec<ToolFactoryKey>}
impl RasterSelectPixelsJobFactory {pub fn new(controller_id:&str)->Self{Self {keys:vec![ToolFactoryKey::new(controller_id,"selectPixels")]}}}
impl semio_framework::ToolJobFactory for RasterSelectPixelsJobFactory {
    type Payload=ArtifactRetainedCommandPayload<EditorApp<RasterPlayApp>>;
    type Job=ArtifactRetainedCommandJob<EditorApp<RasterPlayApp>>;
    fn keys(&self)->&[ToolFactoryKey]{&self.keys}
    fn payload_schema_id(&self)->&str{RASTER_RETAINED_PAYLOAD_SCHEMA}
    fn classification(&self)->InteractiveJobClassification{InteractiveJobClassification::Migrated}
    fn execution_contract(&self)->ToolExecutionContract{raster_select_pixels_contract()}
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:RASTER_SELECT_PIXELS_RAW_BYTES,checkpoint_resume:false);
}
impl ArtifactOwnedToolJobFactory for RasterSelectPixelsJobFactory {
    type Owner=EditorApp<RasterPlayApp>;
    const TOOL_IDS:&'static[&'static str]=&["selectPixels"];
    const DOCUMENT_SCHEMA:&'static str=RASTER_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS:&'static[ArtifactToolPublicationContract]=&[ArtifactToolPublicationContract {tool_id:"selectPixels",lanes:&[ArtifactToolPublicationLane::Config]}];
}

pub struct RasterMaskSelectionJobFactory {keys:Vec<ToolFactoryKey>}
impl RasterMaskSelectionJobFactory {pub fn new(controller_id:&str)->Self{Self {keys:vec![ToolFactoryKey::new(controller_id,"maskFromSelection")]}}}
impl semio_framework::ToolJobFactory for RasterMaskSelectionJobFactory {
    type Payload=ArtifactRetainedCommandPayload<EditorApp<RasterPlayApp>>;
    type Job=ArtifactRetainedCommandJob<EditorApp<RasterPlayApp>>;
    fn keys(&self)->&[ToolFactoryKey]{&self.keys}
    fn payload_schema_id(&self)->&str{RASTER_RETAINED_PAYLOAD_SCHEMA}
    fn classification(&self)->InteractiveJobClassification{InteractiveJobClassification::Migrated}
    fn execution_contract(&self)->ToolExecutionContract{raster_mask_selection_contract()}
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:RASTER_MASK_SELECTION_RAW_BYTES,checkpoint_resume:false);
}
impl ArtifactOwnedToolJobFactory for RasterMaskSelectionJobFactory {
    type Owner=EditorApp<RasterPlayApp>;
    const TOOL_IDS:&'static[&'static str]=&["maskFromSelection"];
    const DOCUMENT_SCHEMA:&'static str=RASTER_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS:&'static[ArtifactToolPublicationContract]=&[ArtifactToolPublicationContract {tool_id:"maskFromSelection",lanes:&[ArtifactToolPublicationLane::Artifact]}];
}
/// 🥞️ Raw image baking declares both image bytes and bounded mutation metadata.
pub struct RasterLayerBakeJobFactory {keys:Vec<ToolFactoryKey>}
impl RasterLayerBakeJobFactory {pub fn new(controller_id:&str)->Self{Self{keys:RASTER_LAYER_BAKE_TOOL_IDS.iter().map(|id|ToolFactoryKey::new(controller_id,*id)).collect()}}}
impl semio_framework::ToolJobFactory for RasterLayerBakeJobFactory {
    type Payload=ArtifactRetainedCommandPayload<EditorApp<RasterPlayApp>>;
    type Job=ArtifactRetainedCommandJob<EditorApp<RasterPlayApp>>;
    fn keys(&self)->&[ToolFactoryKey]{&self.keys}
    fn payload_schema_id(&self)->&str{RASTER_RETAINED_PAYLOAD_SCHEMA}
    fn classification(&self)->InteractiveJobClassification{InteractiveJobClassification::Migrated}
    fn execution_contract(&self)->ToolExecutionContract{raster_layer_bake_contract()}
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:RASTER_RETAINED_RAW_BYTES,checkpoint_resume:false);
}
impl ArtifactOwnedToolJobFactory for RasterLayerBakeJobFactory {
    type Owner=EditorApp<RasterPlayApp>;
    const TOOL_IDS:&'static[&'static str]=RASTER_LAYER_BAKE_TOOL_IDS;
    const DOCUMENT_SCHEMA:&'static str=RASTER_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS:&'static[ArtifactToolPublicationContract]=&[
        ArtifactToolPublicationContract{tool_id:"flattenLayers",lanes:&[ArtifactToolPublicationLane::Artifact]},
        ArtifactToolPublicationContract{tool_id:"mergeDown",lanes:&[ArtifactToolPublicationLane::Artifact]},
    ];
}

