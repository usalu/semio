//! 👁️ Remodeling viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `RemodelingViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<RemodelingViewer>` (framework
//! SDK) is the sole runtime adapter, so this file can never structurally emit an artifact or draft
//! mutation. MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).
//!
//! 🎥️ Gestures change the view configuration of the addressed window: layers, display mode, selected
//! recovered camera and whether the window looks through it. Every verb is a retained bounded job whose publication
//! contract names the publication lane. Prepared photos are held by the Viewer instance's local cache.

use crate::viewer::remodeling::modes::view;
use crate::viewer::remodeling::modes::view::windows::model;
use crate::viewer::remodeling::modes::view::windows::model::config::{self, RemodelingViewerShow};
use crate::viewer::remodeling::modes::view::windows::model::{NEXT_CAMERA, PREVIOUS_CAMERA, SET_DISPLAY_MODE, SET_INSPECTION, SET_LAYER_VISIBILITY, VIEW_CAMERA, WORLD_PICK};
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey};
use semio_framework_value::DslValue;
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::{ActionDefinition, ActionKind, AppOperationContext, ArtifactOwnedToolJobRequest, ArtifactToolFactoryRegistry, ArtifactToolPublicationContract, ArtifactToolPublicationLane, CapabilityAudience, Emit, FaultCode, FaultOrigin, HistoryView, NoDraftMutation, ViewerApp, WindowMeasure};
use semio_ui_locale::LocalizedLabel;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{remodeling_picked_camera, remodeling_step_camera, RemodelingDisplay};
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use std::collections::HashMap;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::REMODELING_DIALECT;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::REMODELING_DOCUMENT_SCHEMA;
use semio_plugin::app::InteractionView;
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ComponentTree;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use semio_plugin::UiAssemblyResult;
use semio_plugin::ViewEmit;
use semio_plugin::Viewer;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
/// 🏷️ Every dispatchable verb of this viewer, in binary ordinal order.
pub const REMODELING_VIEW_TOOL_IDS: &[&str] = &[SET_DISPLAY_MODE, SET_LAYER_VISIBILITY, WORLD_PICK, PREVIOUS_CAMERA, NEXT_CAMERA, VIEW_CAMERA, SET_INSPECTION, PREPARE_PHOTO_PREVIEW];
const CONFIG_TOOL_IDS: &[&str] = REMODELING_VIEW_TOOL_IDS.split_at(REMODELING_VIEW_TOOL_IDS.len() - 1).0;
const REMODELING_VIEW_PAYLOAD_SCHEMA: &str = "remodeling.scene.view-command.v1";
const REMODELING_VIEW_RAW_BYTES: usize = 8_192;
pub const PREPARE_PHOTO_PREVIEW: &str = "preparePhotoPreview";

#[path = "🖼️photo-preview.rs"]
mod photo_preview;
#[path = "🗓️photo-preview-schedule.rs"]
mod photo_preview_schedule;

/// 👁️ The viewer's typed command channel. Row order is the binary ordinal: appending is safe, reordering is a wire
/// break.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum RemodelingViewCommand {
    /// 🎨️ Shows the result solid, as wireframe, textured or by its normals.
    SetDisplayMode { display: String },
    /// 👁️ Shows or hides one layer.
    SetLayerVisibility { layer: String, visible: bool },
    /// 🖱️ Selects the picked recovered camera; anything else clears the selection.
    PickCamera { instance: String },
    /// ⬅️ Selects the recovered camera before the selected one.
    PreviousCamera,
    /// ➡️ Selects the recovered camera after the selected one.
    NextCamera,
    /// 🎥️ Looks through the selected recovered camera or returns to the free view.
    ViewCamera,
    /// 🔎️ Chooses what is inspected: point colouring, depth, confidence or matches, and which of them.
    SetInspection { field: String, value: String },
    /// 📸️ Prepares one photo for a specific Model window.
    PreparePhotoPreview { window_id: String, asset_id: String },
}

impl RemodelingViewCommand {
    /// 🪪️ The manifest action id this command stands for.
    pub fn action_id(&self) -> &'static str {
        match self {
            Self::SetDisplayMode { .. } => SET_DISPLAY_MODE,
            Self::SetLayerVisibility { .. } => SET_LAYER_VISIBILITY,
            Self::PickCamera { .. } => WORLD_PICK,
            Self::PreviousCamera => PREVIOUS_CAMERA,
            Self::NextCamera => NEXT_CAMERA,
            Self::ViewCamera => VIEW_CAMERA,
            Self::SetInspection { .. } => SET_INSPECTION,
            Self::PreparePhotoPreview { .. } => PREPARE_PHOTO_PREVIEW,
        }
    }
}

impl protocol::OpBinary for RemodelingViewCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = REMODELING_VIEW_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        let joined;
        let (ordinal, flag, text) = match self {
            Self::SetDisplayMode { display } => (0, false, display.as_str()),
            Self::SetLayerVisibility { layer, visible } => (1, *visible, layer.as_str()),
            Self::PickCamera { instance } => (2, false, instance.as_str()),
            Self::PreviousCamera => (3, false, ""),
            Self::NextCamera => (4, false, ""),
            Self::ViewCamera => (5, false, ""),
            Self::SetInspection { field, value } => {
                joined = format!("{field}\n{value}");
                (6, false, joined.as_str())
            }
            Self::PreparePhotoPreview { window_id, asset_id } => {
                if !valid_preview_address(window_id) || !valid_preview_address(asset_id) {
                    return Err(protocol::ProtocolError::Malformed { what: "photo preview address", offset: 2, detail: "invalid window or asset address".into() });
                }
                joined = format!("{window_id}\n{asset_id}");
                (7, false, joined.as_str())
            }
        };
        Ok([ordinal, u8::from(flag)].into_iter().chain(text.bytes()).collect())
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let malformed = |detail: &str| protocol::ProtocolError::Malformed { what: "view command", offset: 0, detail: detail.to_string() };
        let [ordinal, flag, rest @ ..] = bytes else { return Err(malformed("truncated")) };
        let text = String::from_utf8(rest.to_vec()).map_err(|_| malformed("not text"))?;
        Ok(match ordinal {
            0 => Self::SetDisplayMode { display: text },
            1 => Self::SetLayerVisibility { layer: text, visible: *flag != 0 },
            2 => Self::PickCamera { instance: text },
            3 => Self::PreviousCamera,
            4 => Self::NextCamera,
            5 => Self::ViewCamera,
            6 => text.split_once('\n').map(|(field, value)| Self::SetInspection { field: field.into(), value: value.into() }).ok_or_else(|| malformed("no value"))?,
            7 if *flag == 0 => {
                let (window_id, asset_id) = text.split_once('\n').ok_or_else(|| malformed("missing preview address"))?;
                if !valid_preview_address(window_id) || !valid_preview_address(asset_id) { return Err(malformed("invalid preview address")); }
                Self::PreparePhotoPreview { window_id: window_id.into(), asset_id: asset_id.into() }
            }
            _ => return Err(malformed("unknown ordinal or flag")),
        })
    }
}

fn valid_preview_address(id: &str) -> bool {
    !id.is_empty() && id.len() <= 256 && !id.chars().any(char::is_control)
}

fn model_window_target<'a>(view: &semio_plugin::ViewModel, id: &'a str) -> Option<(&'a str, &'static str)> {
    view.window_instances.iter().any(|window| window.id == id && window.window_kind_id == model::WINDOW_KIND_ID)
        .then_some((id, model::WINDOW_KIND_ID))
}

fn refusal(code: &'static str, message: &str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message.to_string())
}

/// 🔢️ A whole non-negative number as text; number fields arrive as floats.
fn whole_number(value: &DslValue) -> Option<String> {
    value.as_f64().filter(|number| *number >= 0.0 && number.fract() == 0.0).map(|number| number.to_string())
}

/// 🌉️ The bridge from a dispatched action's args to the typed command.
pub fn command_from_action(action: &str, args: Option<&DslValue>) -> Result<RemodelingViewCommand, Fault> {
    let text = |name: &str| args.and_then(|args| args.get(name)).and_then(DslValue::as_str).map(str::to_string);
    Ok(match action {
        SET_DISPLAY_MODE => RemodelingViewCommand::SetDisplayMode { display: text("display").or_else(|| text("value")).unwrap_or_default() },
        SET_LAYER_VISIBILITY => RemodelingViewCommand::SetLayerVisibility { layer: text("layer").unwrap_or_default(), visible: args.and_then(|args| args.get("visible")).and_then(DslValue::as_bool).unwrap_or(true) },
        WORLD_PICK => RemodelingViewCommand::PickCamera { instance: text("id").unwrap_or_default() },
        PREVIOUS_CAMERA => RemodelingViewCommand::PreviousCamera,
        NEXT_CAMERA => RemodelingViewCommand::NextCamera,
        VIEW_CAMERA => RemodelingViewCommand::ViewCamera,
        SET_INSPECTION => RemodelingViewCommand::SetInspection { field: text("field").unwrap_or_default(), value: text("value").or_else(|| args.and_then(|args| args.get("value")).and_then(whole_number)).unwrap_or_default() },
        PREPARE_PHOTO_PREVIEW => {
            let missing = || refusal("remodeling.preview.address-required", "a photo preview requires a window and an asset");
            let window_id = text("windowId").filter(|id| valid_preview_address(id)).ok_or_else(missing)?;
            let asset_id = text("assetId").filter(|id| valid_preview_address(id)).ok_or_else(missing)?;
            RemodelingViewCommand::PreparePhotoPreview { window_id, asset_id }
        }
        other => return Err(refusal("app.command.unsupported", &format!("the remodeling viewer has no command for action '{other}'"))),
    })
}

/// 🎛️ What `command` makes of the window's shown content: the next settings, or a refusal. The whole behaviour of
/// this viewer's command channel.
pub fn shown_after(command: &RemodelingViewCommand, scene: &RemodelingSnapshot, mut show: RemodelingViewerShow) -> Result<RemodelingViewerShow, Fault> {
    let selected = |show: &RemodelingViewerShow, forward| remodeling_step_camera(scene, &show.selected_camera, forward).map_or_else(|| show.selected_camera.clone(), str::to_string);
    match command {
        RemodelingViewCommand::SetDisplayMode { display } => {
            if let Some(representation) = display.strip_prefix("geometry:").filter(|value| matches!(*value, "components" | "reconstruction")) {
                show.representation = representation.into();
            } else {
                show.display = RemodelingDisplay::from_word(display).ok_or_else(|| refusal("remodeling.view.unknown-display", &format!("no display mode \"{display}\"")))?.word().into();
            }
        }
        RemodelingViewCommand::SetLayerVisibility { layer, visible } => *show.layer(layer).ok_or_else(|| refusal("remodeling.view.unknown-layer", &format!("no model layer \"{layer}\"")))? = *visible,
        RemodelingViewCommand::PickCamera { instance } => {
            if let Some(id) = scene.component_assembly.as_ref().and_then(|assembly| assembly.picked_occurrence(instance)) {
                show.selected_occurrence = id.into();
            } else {
                show.selected_occurrence.clear();
                show.selected_camera = remodeling_picked_camera(scene, instance).unwrap_or_default().into();
            }
        },
        RemodelingViewCommand::PreviousCamera => show.selected_camera = selected(&show, false),
        RemodelingViewCommand::NextCamera => show.selected_camera = selected(&show, true),
        RemodelingViewCommand::ViewCamera => {
            let through = !(show.viewing && !show.selected_camera.is_empty());
            if show.selected_camera.is_empty() {
                show.selected_camera = selected(&show, true);
            }
            show.viewing = through && !show.selected_camera.is_empty();
        }
        RemodelingViewCommand::SetInspection { field, value } => {
            let mut choice = show.inspection();
            if !choice.choose(field, value) {
                return Err(refusal("remodeling.view.unknown-inspection", &format!("inspection \"{field}\" cannot take \"{value}\"")));
            }
            show.set_inspection(choice);
        }
        RemodelingViewCommand::PreparePhotoPreview { .. } => return Err(refusal("remodeling.preview.requires-job", "photo previews require their retained job")),
    }
    Ok(show)
}
//#endregion 🔖️Command

//#region 🧵️RetainedCommands
fn remodeling_view_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(REMODELING_VIEW_RAW_BYTES, 1, 1, 16_384, 7_500)
}

#[expect(clippy::unnecessary_wraps, reason = "The retained work contract takes an optional extent callback, and one window configuration write is always one work item.")]
fn remodeling_view_extent(_command: &RemodelingViewCommand, _snapshot: &RemodelingSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    Some(1)
}

#[expect(clippy::too_many_arguments, reason = "The retained command reducer implements the framework's eight-argument callback contract.")]
#[allow(clippy::needless_pass_by_value)]
fn remodeling_view_reduce(
    command: &RemodelingViewCommand,
    snapshot: &RemodelingSnapshot,
    _config: &NoConfig,
    _history: &HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<ViewerApp<RemodelingViewer>>>,
    _operation: &AppOperationContext,
) -> Result<Emit<RemodelingMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    let view_state = context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| refusal("remodeling.viewer.window-required", "a view change requires a concrete window"))?;
    let show = config::from_snapshot(context.and_then(|context| context.window_config.as_ref())).show;
    let mutation = config::addressed(view_state, shown_after(command, snapshot, show)?)?;
    Ok(Emit { window_config_mutations: vec![mutation], ..Default::default() })
}

struct RemodelingViewCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl RemodelingViewCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: CONFIG_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_plugin::ToolJobFactory for RemodelingViewCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<ViewerApp<RemodelingViewer>>;
    type Job = ArtifactRetainedCommandJob<ViewerApp<RemodelingViewer>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        REMODELING_VIEW_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        remodeling_view_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: REMODELING_VIEW_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for RemodelingViewCommandJobFactory {
    type Owner = ViewerApp<RemodelingViewer>;
    const TOOL_IDS: &'static [&'static str] = CONFIG_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = REMODELING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: SET_DISPLAY_MODE, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: SET_LAYER_VISIBILITY, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: WORLD_PICK, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: PREVIOUS_CAMERA, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: NEXT_CAMERA, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: VIEW_CAMERA, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: SET_INSPECTION, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ];
}
struct PhotoPreviewJobFactory {
    keys: [ToolFactoryKey; 1],
}

impl semio_plugin::ToolJobFactory for PhotoPreviewJobFactory {
    type Payload = ArtifactRetainedCommandPayload<ViewerApp<RemodelingViewer>>;
    type Job = ArtifactRetainedCommandJob<ViewerApp<RemodelingViewer>>;

    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { REMODELING_VIEW_PAYLOAD_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract {
        ToolExecutionContract::resumable(REMODELING_VIEW_RAW_BYTES, 1, 65_536, 65_536, 7_500, 1, 1)
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: REMODELING_VIEW_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for PhotoPreviewJobFactory {
    type Owner = ViewerApp<RemodelingViewer>;
    const TOOL_IDS: &'static [&'static str] = &[PREPARE_PHOTO_PREVIEW];
    const DOCUMENT_SCHEMA: &'static str = REMODELING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: PREPARE_PHOTO_PREVIEW, lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ];
}
//#endregion 🧵️RetainedCommands

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct RemodelingViewer;

impl ArtifactViewer for RemodelingViewer {
    type Snapshot = RemodelingSnapshot;
    type Mutation = RemodelingMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = RemodelingViewCommand;

    const DIALECT: Dialect = REMODELING_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = REMODELING_DOCUMENT_SCHEMA;

    /// 🚀️ Boots on the subset's committed `demo` example — the same document the editor boots on — so
    /// the two surfaces of one dialect open the same scene. A viewer has no `setActiveExample` action (its
    /// commands write window configuration only), so example text that no longer parses refuses the birth with a
    /// typed fault.
    fn reference_birth()->Option<fn()->Result<RemodelingSnapshot,semio_plugin::Fault>>{Some(||{
        semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::io::text::snapshot::parse_dsl(semio_s_artifact_remodel_remodeling_examples::examples::demo::PRIMARY_TEXT).map_err(|error|semio_plugin::reference_birth_fault("remodeling demo document",error))
    })}

    fn command_id(command: &Self::Command) -> &'static str {
        command.action_id()
    }

    fn command_from_action(action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() {
            return Err(fault);
        }
        command_from_action(action, args.as_ref())
    }

    /// 👁️ Structurally read-only. `ViewEmit` has no window-config lane, so every verb of this viewer travels the
    /// retained route; reaching this arm is a fault rather than a silently dropped gesture.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Err(refusal("remodeling.viewer.retained-route-required", "a viewer window configuration write must reach the retained reducer"))
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<config::RemodelingViewerWindowConfigOwner>()
    }


    fn retained_window_config_target<'a>(verb: &str, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        Ok(view.and_then(|view| {
            let id = view.window_id.as_deref()?;
            CONFIG_TOOL_IDS.contains(&verb).then_some(())?;
            model_window_target(view, id)
        }))
    }

    fn retained_typed_window_config_target<'a>(verb: &str, command: &'a Self::Command, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        match command {
            RemodelingViewCommand::PreparePhotoPreview { window_id, .. } => Ok(view.and_then(|view| model_window_target(view, window_id))),
            _ => Self::retained_window_config_target(verb, view),
        }
    }

    fn build_instance_operation_owner() -> Box<dyn semio_plugin::ArtifactInstanceOperationOwner> {
        Box::new(model::preview_cache::ModelPreviewCache::new())
    }

    fn pending_effects(
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        doc: &semio_plugin::ArtifactPendingView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view: Option<&semio_plugin::ViewModel>,
    ) -> Vec<semio_plugin::Effect> {
        photo_preview_schedule::pending_effects(owner, doc, cfg, view)
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, ViewerApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(RemodelingViewCommandJobFactory::new(&controller))?;
        registry.register(PhotoPreviewJobFactory { keys: [ToolFactoryKey::new(controller, PREPARE_PHOTO_PREVIEW)] })
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<ViewerApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction: &mut semio_plugin::__job::OriginalConstructionAdmission, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !REMODELING_VIEW_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.action_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "the remodeling view command does not match its exact registered tool").into());
        }
        let tool_id = original.command.action_id();
        if tool_id == PREPARE_PHOTO_PREVIEW {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RemodelingViewCommand::action_id, REMODELING_VIEW_RAW_BYTES, 1, false, |_| photo_preview::PhotoPreviewWork::new());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RemodelingViewCommand::action_id, REMODELING_VIEW_RAW_BYTES, 1, false, |_| BoundedArtifactCommandWork::new(tool_id, remodeling_view_reduce, remodeling_view_extent))
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: ViewerApp<RemodelingViewer>,
        owner_file: "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
        controller: "s.remodel.remodeling@1/*#viewer",
        artifact_schema: "remodeling.scene",
        factory: "RemodelingViewCommandJobFactory",
        factory_type: RemodelingViewCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(8_192, 1, 1, 16_384, 7_500),
        tools: ["setDisplayMode", "setLayerVisibility", "worldPick", "previousCamera", "nextCamera", "viewCamera", "setInspection"]
    }

    fn window_measures(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let kind = view_state.window_id.as_deref().and_then(|id| view_state.window_instances.iter().find(|window| window.id == id)).map(|window| window.window_kind_id.as_str());
        if kind != Some(model::WINDOW_KIND_ID) {
            return HashMap::new();
        }
        HashMap::from([(model::WINDOW_KIND_ID.to_string(), model::window_measures(&config::current(cfg).show, view_state.locale, doc.snapshot.component_assembly.is_some()))])
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> UiAssemblyResult<ComponentTree> {
        match body_key {
            model::BODY_KEY => model::render_with_resources(doc.snapshot, &config::current(cfg).show, view_state.locale, semio_plugin::WindowResourceRequests::scene(view_state, body_key).as_ref()).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }

    fn render_with_request_context(
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        _interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::__job::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<ComponentTree> {
        if body_key == model::BODY_KEY {
            if let Some(operation) = doc.render_operation() {
                let show = config::current(cfg).show;
                let requests = semio_plugin::WindowResourceRequests::scene(view_state, body_key);
                if let Some(rendered) = owner.inspect_original::<model::preview_cache::ModelPreviewCache, _>(|cache| {
                    model::render_with_prepared_photos(doc.snapshot, &show, view_state.locale, requests.as_ref(), |source| cache.lookup(operation.generation.0, source))
                        .map(semio_plugin::built_to_component_tree)
                })? {
                    return rendered.map(Some).map_err(Into::into);
                }
            }
        }
        Self::render(body_key, doc, cfg, view_state).map(Some).map_err(Into::into)
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_remodeling_viewer() -> semio_plugin::AppDefinition {
    let view_action = |id: &str, en: &str, de: &str| ActionDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), ActionKind::View);
    let mut builder = Viewer::builder(REMODELING_DIALECT)
        .document(["semio", "remodeling"])
        .icon_id("remodeling-app")
        .mode_def(view::definition())
        .default_mode_id(view::REMODELING_VIEW_MODE_VIEW)
        .window_kind_def(model::definition())
        .default_layout(view::layout())
        .action_with(view_action(SET_DISPLAY_MODE, "Set Display Mode", "Darstellung festlegen").in_palette(false))
        .action_with(view_action(SET_LAYER_VISIBILITY, "Set Layer Visibility", "Ebenensichtbarkeit festlegen").in_palette(false))
        .action_with(view_action(WORLD_PICK, "Pick in the Model View", "In der Modellansicht wählen").in_palette(false))
        .action_with(view_action(PREVIOUS_CAMERA, "Previous Camera", "Vorherige Kamera"))
        .action_with(view_action(NEXT_CAMERA, "Next Camera", "Nächste Kamera"))
        .action_with(view_action(VIEW_CAMERA, "View from Camera", "Aus der Kamera ansehen"))
        .action_with(view_action(SET_INSPECTION, "Choose What to Inspect", "Prüfansicht wählen").in_palette(false))
        .action_with(view_action(PREPARE_PHOTO_PREVIEW, "Prepare Photo Preview", "Fotovorschau vorbereiten").in_palette(false));
    for (keys, action) in [("[", PREVIOUS_CAMERA), ("]", NEXT_CAMERA), ("shift+c", VIEW_CAMERA)] {
        builder = builder.keybinding(keys, action);
    }
    for tool_id in REMODELING_VIEW_TOOL_IDS {
        builder = builder.action_audience(tool_id, CapabilityAudience::Chrome).action_interactive_job(tool_id, InteractiveJobClassification::Migrated);
    }
    builder.build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::RemodelingViewer>>(super::create_remodeling_viewer).await;
    }
}
