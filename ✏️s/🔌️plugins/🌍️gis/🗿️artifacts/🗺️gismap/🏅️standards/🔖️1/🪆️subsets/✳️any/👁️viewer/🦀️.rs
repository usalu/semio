//! 👁️ GIS map viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `GisMapViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<GisMapViewer>` (framework SDK)
//! is the sole runtime adapter, so this file can never structurally emit an artifact or draft
//! mutation. MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

use crate::standards::v1::subsets::any::io::text::snapshot::default_document;
use crate::viewer::gismap::modes::view;
use crate::viewer::gismap::modes::view::windows::map;
use crate::{GisMapSnapshot, GISMAP_DIALECT, GIS_MAP_SCHEMA};
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use {semio_plugin::AppOperationContext,semio_plugin::ArtifactOwnedToolJobRequest,semio_plugin::ArtifactToolFactoryRegistry,semio_plugin::ArtifactToolPublicationContract,semio_plugin::ArtifactToolPublicationLane,semio_plugin::ArtifactView,semio_plugin::ArtifactViewer,semio_plugin::ConfigView,semio_framework_artifact_reference::Dialect,semio_plugin::Emit,semio_plugin::Fault,semio_plugin::FaultCode,semio_plugin::FaultOrigin,semio_plugin::HistoryView,semio_plugin::InteractiveJobClassification,semio_plugin::NoConfig,semio_plugin::NoConfigMutation,semio_plugin::NoDraftMutation,semio_plugin::NoPresence,semio_plugin::NoPresenceMutation,semio_plugin::NoTransient,semio_plugin::NoTransientMutation,semio_plugin::ToolExecutionContract,semio_plugin::ToolFactoryKey,semio_plugin::ToolJobFactoryError,semio_plugin::ViewEmit,semio_plugin::Viewer,semio_plugin::ViewerApp};
use semio_plugin::{DomainTopology, GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, InteractionRef, InteractionTopology, MergeMode, SelectionMethod, SelectionMode, SelectionSpec, TopologyNode};
use semio_framework_2d_compute::EngineHandles;
use semio_framework_value::DslValue;
use std::collections::{BTreeMap, HashMap};

#[path = "📌️panels/🗿️artifact/🦀️.rs"]
pub mod document_panel;
#[path = "📌️panels/🔍️inspection/🦀️.rs"]
pub mod inspection_panel;

//#region 🏷️ActionIds
/// 🏷️ Every dispatchable verb of this VIEWER, exactly once. All of them write ONE window instance's own retained view and nothing else:
/// a viewer's publication contracts may never name `ArtifactToolPublicationLane::Artifact`.
pub const GIS_MAP_VIEW_TOOL_IDS: &[&str] = &[map::SET_CAMERA_ACTION_ID, map::FIT_WORLD_ACTION_ID, map::FOCUS_FEATURE_ACTION_ID, map::TOGGLE_LAYER_VISIBILITY_ACTION_ID, map::SET_RENDER_MODE_ACTION_ID, map::SET_VECTOR_STYLE_ACTION_ID, map::SET_LOD_MODE_ACTION_ID, map::MOVE_LAYER_ACTION_ID];
const GIS_MAP_VIEW_PAYLOAD_SCHEMA: &str = "gis.map.view-command.v1";
/// 🎒️ Bound of one viewer gesture's wire payload: a camera or one id.
const GIS_MAP_VIEW_RAW_BYTES: usize = 8_192;
/// 🧮️ One window-config write per gesture.
const GIS_MAP_VIEW_WORK_ITEMS: usize = 1;
//#endregion 🏷️ActionIds

//#region 🔖️Command
/// 👁️ The viewer's typed command channel.
///
/// 🔒️ Row order is the binary variant ordinal: appending is safe, reordering is a wire break.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum GisMapViewCommand {
    /// 🧭️ The camera as the canonical `{x,y,zoom}` JSON the host sends.
    #[dsl(key = "setCamera")]
    SetCamera { camera: String },
    #[dsl(key = "fitWorld")]
    FitWorld,
    #[dsl(key = "focusFeature")]
    FocusFeature { feature_id: String },
    #[dsl(key = "toggleLayerVisibility")]
    ToggleLayerVisibility { layer_id: String },
    #[dsl(key = "setRenderMode")]
    SetRenderMode { value: String },
    #[dsl(key = "setVectorStyle")]
    SetVectorStyle { value: String },
    #[dsl(key = "setLodMode")]
    SetLodMode { value: String },
    #[dsl(key = "moveLayer")]
    MoveLayer { layer_id: String, direction: String },
}

impl Default for GisMapViewCommand {
    /// 🌱️ An empty camera, which `view_emit` refuses explicitly.
    fn default() -> Self {
        Self::SetCamera { camera: String::new() }
    }
}

impl GisMapViewCommand {
    /// 🪪️ The manifest action id this command stands for.
    pub fn action_id(&self) -> &'static str {
        match self {
            Self::SetCamera { .. } => map::SET_CAMERA_ACTION_ID,
            Self::FitWorld => map::FIT_WORLD_ACTION_ID,
            Self::FocusFeature { .. } => map::FOCUS_FEATURE_ACTION_ID,
            Self::ToggleLayerVisibility { .. } => map::TOGGLE_LAYER_VISIBILITY_ACTION_ID,
            Self::SetRenderMode { .. } => map::SET_RENDER_MODE_ACTION_ID,
            Self::SetVectorStyle { .. } => map::SET_VECTOR_STYLE_ACTION_ID,
            Self::SetLodMode { .. } => map::SET_LOD_MODE_ACTION_ID,
            Self::MoveLayer { .. } => map::MOVE_LAYER_ACTION_ID,
        }
    }
}

impl protocol::OpBinary for GisMapViewCommand {
    /// 🧵️ The exact manifest ids this typed command schema owns — the left-hand side of
    /// `validate_tool_job_rows`' set equality against the `bounded_first_step_tool_proofs!` rows.
    const TOOL_JOB_IDS: &'static [&'static str] = GIS_MAP_VIEW_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}
//#endregion 🔖️Command

//#region 🧭️View
fn refusal(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message.into())
}

fn invalid(message: impl Into<String>) -> Fault {
    refusal("app.command.invalid-payload", message)
}

fn parsed_camera(camera: &str) -> Result<map::config::GisMapViewerCamera, Fault> {
    let value = semio_framework_pack_json::from_json_str::<DslValue>(camera, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| invalid(format!("the camera is not a value: {error}")))?;
    let camera = <map::config::GisMapViewerCamera as semio_framework_value::FromValue>::from_value(value).map_err(|error| invalid(format!("the camera is malformed: {error}")))?;
    camera.is_valid().then_some(camera).ok_or_else(|| invalid("the camera is not finite, or its zoom is not positive"))
}

fn known<'a>(value: &'a str, mut allowed: impl Iterator<Item = String>) -> Result<&'a str, Fault> {
    allowed.any(|candidate| candidate == value).then_some(value).ok_or_else(|| invalid(format!("unknown value '{value}'")))
}

/// 🎥️ Turns one view command into the write of the addressed window's view, or into an explicit refusal. This is the WHOLE behavior of
/// the viewer's command channel: it emits a window-config mutation and nothing else — no artifact mutation, no config mutation, no
/// effect — the runtime half of the read-only guarantee whose compile-time half is `ViewEmit`.
pub fn view_emit(command: &GisMapViewCommand, document: &GisMapSnapshot, window: &map::config::GisMapViewerWindowConfig, selected: &[String], view_state: Option<&semio_plugin::ViewModel>) -> Result<Emit<crate::standards::v1::subsets::any::schema::mutations::GisMapMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    use map::config::GisMapViewerWindowConfigMutation as Mutation;
    let view = view_state.ok_or_else(|| refusal("gis.map.viewer.window-required", "a view change requires a concrete map window"))?;
    let camera = |camera| Mutation::SetCamera(map::config::SetCamera { camera });
    let mutation = match command {
        GisMapViewCommand::SetCamera { camera: json } => camera(parsed_camera(json)?),
        GisMapViewCommand::FitWorld => camera(map::world_camera()),
        GisMapViewCommand::FocusFeature { feature_id } => {
            let id = Some(feature_id).filter(|id| !id.is_empty()).or_else(|| selected.first()).ok_or_else(|| refusal("gis.map.viewer.nothing-selected", "no feature is selected"))?;
            camera(map::focus_camera(document, window.camera, id).ok_or_else(|| refusal("gis.map.viewer.feature-unframed", format!("the map cannot frame '{id}'")))?)
        }
        GisMapViewCommand::ToggleLayerVisibility { layer_id } => {
            let layer_id = known(layer_id, crate::tile_coordinates::gis_policy::GIS_MAP_LAYER_KEYS.iter().map(|key| (*key).to_string()))?;
            Mutation::SetLayerVisibility(map::config::SetLayerVisibility { layer_id: layer_id.to_string(), visible: window.hidden_layers.iter().any(|hidden| hidden == layer_id) })
        }
        GisMapViewCommand::SetRenderMode { value } => Mutation::SetRenderMode(map::config::SetRenderMode { value: known(value, map::RENDER_MODES.iter().map(|row| row.0.to_string()))?.to_string() }),
        GisMapViewCommand::SetVectorStyle { value } => Mutation::SetVectorStyle(map::config::SetVectorStyle { value: known(value, map::VECTOR_STYLES.iter().map(|row| row.0.to_string()))?.to_string() }),
        GisMapViewCommand::SetLodMode { value } => Mutation::SetLodMode(map::config::SetLodMode { value: known(value, map::lod_modes(semio_ui_locale::Locale::En).into_iter().map(|row| row.0))?.to_string() }),
        GisMapViewCommand::MoveLayer { layer_id, direction } => {
            let layer_id = known(layer_id, crate::tile_coordinates::gis_policy::gis_map_layer_order(&[]).into_iter())?;
            let direction = known(direction, ["up", "down"].into_iter().map(str::to_string))?;
            let order = crate::tile_coordinates::gis_policy::gis_map_moved_layer_order(&window.layer_order, layer_id, direction, |id| {
                let features = match id {
                    "positions" => &document.positions,
                    "routes" => &document.routes,
                    _ => &document.regions,
                };
                !features.is_empty() && !window.hidden_layers.iter().any(|hidden| hidden == id)
            });
            Mutation::SetLayerOrder(map::config::SetLayerOrder { order: order.unwrap_or_else(|| window.layer_order.clone()) })
        }
    };
    let measures = matches!(command, GisMapViewCommand::ToggleLayerVisibility { .. } | GisMapViewCommand::SetRenderMode { .. } | GisMapViewCommand::SetVectorStyle { .. } | GisMapViewCommand::SetLodMode { .. });
    let window_bodies = if matches!(command, GisMapViewCommand::SetCamera { .. }) { Vec::new() } else { vec![map::BODY_KEY.to_string()] };
    Ok(Emit {
        window_config_mutations: vec![map::config::addressed(view, mutation)?],
        ui_scope: UiDirtyScope::Partial { window_bodies, panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures, labels: false },
        ..Default::default()
    })
}

/// 🪪️ The bridge from a dispatched action's args to the typed command. A missing or malformed argument becomes an empty one, which
/// [`view_emit`] refuses.
pub fn command_from_action(action: &str, args: Option<&DslValue>) -> Result<GisMapViewCommand, Fault> {
    let text = |name: &str| args.and_then(|args| args.get(name)).and_then(DslValue::as_str).unwrap_or_default().to_string();
    Ok(match action {
        map::SET_CAMERA_ACTION_ID => {
            let camera = args
                .and_then(|args| args.get("camera"))
                .and_then(|value| match value {
                    DslValue::String(text) => parsed_camera(text).ok(),
                    other => <map::config::GisMapViewerCamera as semio_framework_value::FromValue>::from_value(other.clone()).ok().filter(map::config::GisMapViewerCamera::is_valid),
                })
                .map(|camera| camera.scene_camera_json())
                .unwrap_or_default();
            GisMapViewCommand::SetCamera { camera }
        }
        map::FIT_WORLD_ACTION_ID => GisMapViewCommand::FitWorld,
        map::FOCUS_FEATURE_ACTION_ID => GisMapViewCommand::FocusFeature { feature_id: text("featureId") },
        map::TOGGLE_LAYER_VISIBILITY_ACTION_ID => GisMapViewCommand::ToggleLayerVisibility { layer_id: text("layerId") },
        map::SET_RENDER_MODE_ACTION_ID => GisMapViewCommand::SetRenderMode { value: text("value") },
        map::SET_VECTOR_STYLE_ACTION_ID => GisMapViewCommand::SetVectorStyle { value: text("value") },
        map::SET_LOD_MODE_ACTION_ID => GisMapViewCommand::SetLodMode { value: text("value") },
        map::MOVE_LAYER_ACTION_ID => GisMapViewCommand::MoveLayer { layer_id: text("layerId"), direction: text("direction") },
        _ => return Err(refusal("app.command.unsupported", format!("the gis map viewer has no command for action '{action}'"))),
    })
}
//#endregion 🧭️View

//#region 🧵️RetainedCommands
fn gis_map_view_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GIS_MAP_VIEW_RAW_BYTES, GIS_MAP_VIEW_WORK_ITEMS, 1, 16_384, 7_500)
}

#[expect(clippy::unnecessary_wraps, reason = "The retained work contract takes an optional extent callback, and one camera is always one work item.")]
fn gis_map_view_extent(_command: &GisMapViewCommand, _snapshot: &GisMapSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    Some(1)
}

/// 👁️ The one reducer the viewer's tools run. A `Migrated` verb without an exact app-owned
/// reducer is refused with `interactive-job.missing-owned-reducer`, so this function existing is
/// precisely what makes the read-only window's pan survive.
#[expect(clippy::too_many_arguments, reason = "The retained command reducer implements the framework's eight-argument callback contract.")]
fn gis_map_view_reduce(
    command: &GisMapViewCommand,
    snapshot: &GisMapSnapshot,
    _config: &NoConfig,
    _history: &HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<ViewerApp<GisMapViewer>>>,
    _operation: &AppOperationContext,
) -> Result<Emit<crate::standards::v1::subsets::any::schema::mutations::GisMapMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    let window = context.and_then(|context| context.window_config.as_ref()).and_then(|window| window.get::<map::config::GisMapViewerWindowConfigOwner>()).cloned().unwrap_or_default();
    let selected = interaction.selection.get(map::FEATURE_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice());
    view_emit(command, snapshot, &window, selected, context.and_then(|context| context.view_state.as_deref()))
}

pub struct GisMapViewCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl GisMapViewCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: GIS_MAP_VIEW_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_plugin::ToolJobFactory for GisMapViewCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<ViewerApp<GisMapViewer>>;
    type Job = ArtifactRetainedCommandJob<ViewerApp<GisMapViewer>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        GIS_MAP_VIEW_PAYLOAD_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        gis_map_view_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GIS_MAP_VIEW_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for GisMapViewCommandJobFactory {
    type Owner = ViewerApp<GisMapViewer>;
    const TOOL_IDS: &'static [&'static str] = GIS_MAP_VIEW_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = GIS_MAP_SCHEMA;
    /// 🔒️ WINDOW-CONFIG ONLY: naming `ArtifactToolPublicationLane::Artifact` here would be rejected
    /// against a viewer's own emit.
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: map::SET_CAMERA_ACTION_ID, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: map::FIT_WORLD_ACTION_ID, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: map::FOCUS_FEATURE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: map::TOGGLE_LAYER_VISIBILITY_ACTION_ID, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: map::SET_RENDER_MODE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: map::SET_VECTOR_STYLE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: map::SET_LOD_MODE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: map::MOVE_LAYER_ACTION_ID, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ];
}
//#endregion 🧵️RetainedCommands

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct GisMapViewer;

impl ArtifactViewer for GisMapViewer {
    /// 🧩️ Composes `s.stdio.semio@v1/*` children, so every bundle of this surface opens them through the same roster.
    type Members = crate::standards::v1::subsets::any::map_composition::GisMapMembers;
    type Snapshot = GisMapSnapshot;
    type Mutation = crate::standards::v1::subsets::any::schema::mutations::GisMapMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = GisMapViewCommand;

    const DIALECT: Dialect = GISMAP_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = GIS_MAP_SCHEMA;

    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Option<Result<(
        store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>,
        semio_framework_value::RetainedCloneProgress,
    ), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = owners.operation_wire.with_original_target(|operation| Some(operation)).with_original_receiving();
            (owners, progress)
        }))
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    fn reference_birth()->Option<fn()->Result<GisMapSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(default_document())
    })}

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::from(format!("gis map child projection failed: {error}")))
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::standards::v1::subsets::any::map_composition::genesis_gis_map_child_pack(snapshot, slot, child_id)
    
})())
}

    fn command_id(command: &Self::Command) -> &'static str {
        command.action_id()
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        command_from_action(action, args)
    }

    /// 👁️ Structurally read-only. `ViewEmit` has no window-config lane, so every verb travels the RETAINED route
    /// ([`gis_map_view_reduce`]); this arm makes that route's absence a loud refusal.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Err(Fault::new(FaultOrigin::App, FaultCode::new("gis.map.viewer.retained-route-required"), "a viewer view change is a window-config write, which ViewEmit cannot carry — it must reach the retained reducer"))
    }

    /// 🧭️ The map window's own retained camera — one bounded window-config store, keyed by window
    /// INSTANCE, so two open read-only panes never share a camera. Authored under `👁️viewer`, never
    /// imported from the editor's twin.
    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<map::config::GisMapViewerWindowConfigOwner>()
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, ViewerApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(GisMapViewCommandJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<ViewerApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !GIS_MAP_VIEW_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.action_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "the gis map view command does not match its exact registered tool").into());
        }
        let tool_id = original.command.action_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, GisMapViewCommand::action_id, GIS_MAP_VIEW_RAW_BYTES, GIS_MAP_VIEW_WORK_ITEMS, false, |request| BoundedArtifactCommandWork::new(tool_id, gis_map_view_reduce, gis_map_view_extent))
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: ViewerApp<GisMapViewer>,
        owner_file: "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
        controller: "s.gis.gismap@1/*#viewer",
        artifact_schema: "gis.map",
        factory: "GisMapViewCommandJobFactory",
        factory_type: GisMapViewCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(8_192, 1, 1, 16_384, 7_500),
        tools: ["setCamera", "fitWorld", "focusFeature", "toggleLayerVisibility", "setRenderMode", "setVectorStyle", "setLodMode", "moveLayer"]
    }

    /// 🕹️ Every feature is a pickable target of the `features` domain.
    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
        let snapshot = doc.snapshot;
        let ordered = snapshot.positions.iter().chain(&snapshot.routes).chain(&snapshot.regions).map(|feature| TopologyNode { id: feature.id.clone(), granularity: "feature".into(), parent: None }).collect();
        Ok(InteractionTopology { domains: BTreeMap::from([(map::FEATURE_DOMAIN.to_string(), DomainTopology { ordered })]) })
    }

    /// 🕹️ A changed selection redraws the map marks and both panels; hover keeps the framework's scope.
    fn interaction_scope(verb: semio_framework::InteractionVerb, _domains: &[&str]) -> Option<UiDirtyScope> {
        matches!(verb, semio_framework::InteractionVerb::Select | semio_framework::InteractionVerb::ClearSelection | semio_framework::InteractionVerb::SelectAll).then(|| UiDirtyScope::Partial {
            window_bodies: vec![map::BODY_KEY.to_string()],
            panel_bodies: vec![inspection_panel::BODY_KEY.to_string(), document_panel::BODY_KEY.to_string()],
            utilities: false,
            tools: false,
            engagements: false,
            measures: false,
            labels: false,
        })
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        render_body(body_key, doc.snapshot, map::config::current(cfg), &map::Marks::default(), view_state)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let marks = map::Marks { selected: interaction.selection(map::FEATURE_DOMAIN).ids.clone(), hovered: interaction.hover(map::FEATURE_DOMAIN, "pointer").ids.clone() };
        render_body(body_key, doc.snapshot, map::config::current(cfg), &marks, view_state).map(Some).map_err(Into::into)
    }

    fn window_measures(_doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<semio_plugin::WindowMeasure>> {
        let Some(id) = view_state.window_id.as_deref() else { return HashMap::new() };
        if view_state.window_instances.iter().any(|window| window.id == id && window.window_kind_id != map::WINDOW_KIND_ID) {
            return HashMap::new();
        }
        HashMap::from([(id.to_string(), map::measures(map::config::current(cfg), view_state.locale))])
    }
}

fn render_body(body_key: &str, snapshot: &GisMapSnapshot, window: Option<&map::config::GisMapViewerWindowConfig>, marks: &map::Marks, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    match body_key {
        map::BODY_KEY => map::render(snapshot, window, marks, view_state.locale).map(semio_plugin::built_to_component_tree),
        document_panel::BODY_KEY => document_panel::render(snapshot, &semio_plugin::TreeWindows::for_body(view_state, document_panel::BODY_KEY), view_state.locale).map(semio_plugin::built_to_component_tree),
        inspection_panel::BODY_KEY => inspection_panel::render(snapshot, marks, view_state.locale).map(semio_plugin::built_to_component_tree),
        _ => semio_plugin::built_text_to_component_tree(semio_ui_locale::Label::data(semio_ui_locale::LocalizedLabel::native(&format!("Unknown body: {body_key}"), &format!("Unbekannter Body: {body_key}")).resolve(view_state.terminology, view_state.locale))),
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_gismap_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(GISMAP_DIALECT)
        .document(["semio", "gis", "2d"])
        .icon_id("gis2d")
        .mode_def(view::definition())
        .default_mode_id(view::GIS_MAP_VIEW_MODE_VIEW)
        .window_kind_def(map::definition())
        .default_layout(view::layout())
        .panel_tab_def(document_panel::definition())
        .panel_tab_def(inspection_panel::definition())
        .interaction(InteractionDefinition {
            id: map::FEATURE_DOMAIN.into(),
            label: semio_ui_locale::LocalizedLabel::native("Features", "Objekte"),
            granularities: vec![GranularityDefinition { id: "feature".into(), label: semio_ui_locale::LocalizedLabel::native("Feature", "Objekt"), icon_id: "crosshair".into() }],
            hierarchy: HierarchyProvider::Flat,
            hover: HoverSpec::default(),
            selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle, SelectionMethod::Lasso], merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive], transitive: false, broadcast: true },
        })
        .window_kind_interactions(map::WINDOW_KIND_ID, vec![InteractionRef::new(map::FEATURE_DOMAIN)])
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
