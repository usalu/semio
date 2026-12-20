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
use semio_framework_2d_compute::EngineHandles;

//#region 🏷️ActionIds
/// 🏷️ Every dispatchable verb of this VIEWER, exactly once: the map window's camera.
///
/// 🔒️ The whole list must stay config-only. A viewer's publication contracts may never name
/// `ArtifactToolPublicationLane::Artifact`, and `setCamera` names `WindowConfig` — the lane that writes
/// ONE window instance's own retained state and nothing else.
pub const GIS_MAP_VIEW_TOOL_IDS: &[&str] = &[map::SET_CAMERA_ACTION_ID];
const GIS_MAP_VIEW_PAYLOAD_SCHEMA: &str = "gis.map.view-command.v1";
/// 🎒️ Real bound for one viewer gesture's wire payload: a camera is three doubles, so 8 KiB is a real
/// ceiling rather than a rubber stamp.
const GIS_MAP_VIEW_RAW_BYTES: usize = 8_192;
/// 🧮️ One window-config write per gesture.
const GIS_MAP_VIEW_WORK_ITEMS: usize = 1;
//#endregion 🏷️ActionIds

//#region 🔖️Command
/// 👁️ The viewer's typed command channel. It has exactly one row: the react `TiledMapHost` dispatches
/// `setCamera` after every pan/zoom of ANY map window, read-only or not, and a window kind that does not
/// declare and reduce it drops every gesture (`dropped action "setCamera" … no window kind declares it`).
///
/// 🔒️ Row order is the binary variant ordinal: appending is safe, reordering is a wire break.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum GisMapViewCommand {
    /// 🧭️ The camera as the canonical `{x,y,zoom}` JSON the host sends. One text field because a
    /// `dsl::DslOps` variant binds scalars only — and because that string IS what
    /// `TiledMapScene::camera_json` consumes.
    #[dsl(key = "setCamera")]
    SetCamera { camera: String },
}

impl Default for GisMapViewCommand {
    /// 🌱️ An empty camera, which `camera_emit` refuses explicitly rather than applying — inventing a
    /// camera here would let a malformed dispatch write a camera nobody asked for.
    fn default() -> Self {
        Self::SetCamera { camera: String::new() }
    }
}

impl GisMapViewCommand {
    /// 🪪️ The manifest action id this command stands for.
    pub fn action_id(&self) -> &'static str {
        match self {
            Self::SetCamera { .. } => map::SET_CAMERA_ACTION_ID,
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

//#region 🧭️Camera
/// 🧭️ Turns one `setCamera` gesture into the addressed window-config write, or into an explicit
/// refusal. This is the WHOLE behavior of the viewer's command channel.
///
/// 🔒️ The emitted `Emit` carries `window_config_mutations` and NOTHING else — no artifact mutation, no
/// config mutation, no effect — the runtime half of the read-only guarantee whose compile-time half
/// is `ViewEmit`.
pub fn camera_emit(command: &GisMapViewCommand, view_state: Option<&semio_plugin::ViewModel>) -> Result<Emit<crate::standards::v1::subsets::any::schema::mutations::GisMapMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    let GisMapViewCommand::SetCamera { camera } = command;
    let view = view_state.ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("gis.map.viewer.window-required"), "a camera change requires a concrete map window"))?;
    if camera.is_empty() {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-payload"), "setCamera carries no {x,y,zoom} camera"));
    }
    let value = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(camera, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-payload"), format!("the camera is not a value: {error}")))?;
    let camera = <map::config::GisMapViewerCamera as semio_framework_value::FromValue>::from_value(value).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-payload"), format!("the camera is malformed: {error}")))?;
    if !camera.is_valid() {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-payload"), "the camera is not finite, or its zoom is not positive"));
    }
    let mutation = map::config::GisMapViewerWindowConfigMutation::SetCamera(map::config::SetCamera { camera });
    Ok(Emit {
        window_config_mutations: vec![map::config::addressed(view, mutation)?],
        ui_scope: UiDirtyScope::Partial { window_bodies: Vec::new(), panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false },
        ..Default::default()
    })
}

/// 🪪️ The bridge from a dispatched action's args to the typed command. The host's `camera` object is
/// validated and canonicalized to the exact JSON string `TiledMapScene::camera_json` consumes, so a
/// malformed gesture is refused at `camera_emit` rather than silently ignored.
pub fn command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<GisMapViewCommand, Fault> {
    if action != map::SET_CAMERA_ACTION_ID {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("app.command.unsupported"), format!("the gis map viewer has no command for action '{action}'")));
    }
    let camera = args
        .and_then(|args| args.get("camera"))
        .and_then(|value| {
            let value = match value {
                semio_framework_value::DslValue::String(text) => semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?,
                other => other.clone(),
            };
            let camera = <map::config::GisMapViewerCamera as semio_framework_value::FromValue>::from_value(value).ok()?;
            camera.is_valid().then(|| camera.scene_camera_json())
        })
        .unwrap_or_default();
    Ok(GisMapViewCommand::SetCamera { camera })
}
//#endregion 🧭️Camera

//#region 🧵️RetainedCommands
fn gis_map_view_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GIS_MAP_VIEW_RAW_BYTES, GIS_MAP_VIEW_WORK_ITEMS, 1, 16_384, 7_500)
}

#[expect(clippy::unnecessary_wraps, reason = "The retained work contract takes an optional extent callback, and one camera is always one work item.")]
fn gis_map_view_extent(_command: &GisMapViewCommand, _snapshot: &GisMapSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    Some(1)
}

/// 👁️ The one reducer the viewer's single tool runs. A `Migrated` verb without an exact app-owned
/// reducer is refused with `interactive-job.missing-owned-reducer`, so this function existing is
/// precisely what makes the read-only window's pan survive.
#[expect(clippy::too_many_arguments, reason = "The retained command reducer implements the framework's eight-argument callback contract.")]
fn gis_map_view_reduce(
    command: &GisMapViewCommand,
    _snapshot: &GisMapSnapshot,
    _config: &NoConfig,
    _history: &HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<ViewerApp<GisMapViewer>>>,
    _operation: &AppOperationContext,
) -> Result<Emit<crate::standards::v1::subsets::any::schema::mutations::GisMapMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    camera_emit(command, context.and_then(|context| context.view_state.as_deref()))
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
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: map::SET_CAMERA_ACTION_ID, lanes: &[ArtifactToolPublicationLane::WindowConfig] }];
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

    /// 👁️ Structurally read-only. `ViewEmit` has no window-config lane at all, so the ONE verb this viewer
    /// owns cannot be served here — `setCamera` is `InteractiveJobClassification::Migrated` and travels the
    /// RETAINED route ([`gis_map_view_reduce`]). This arm makes that route's absence a loud refusal
    /// rather than a silently dropped pan.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Err(Fault::new(FaultOrigin::App, FaultCode::new("gis.map.viewer.retained-route-required"), "a viewer camera is a window-config write, which ViewEmit cannot carry — it must reach the retained reducer"))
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
        tools: ["setCamera"]
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            map::BODY_KEY => map::render(doc.snapshot, map::config::current(cfg), view_state.locale).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(semio_ui_locale::Label::data(semio_ui_locale::LocalizedLabel::native(&format!("Unknown body: {body_key}"), &format!("Unbekannter Body: {body_key}")).resolve(view_state.terminology, view_state.locale))),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_gismap_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(GISMAP_DIALECT).document(["semio", "gis", "2d"]).icon_id("gis2d").mode_def(view::definition()).default_mode_id(view::GIS_MAP_VIEW_MODE_VIEW).window_kind_def(map::definition()).default_layout(view::layout()).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
