//! 👁️ GIS terrain viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `GisTerrainViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<GisTerrainViewer>` (framework
//! SDK) is the sole runtime adapter, so this file can never structurally emit an artifact or draft
//! mutation. MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

#[path = "🚫️refusals/🦀️.rs"]
pub(crate) mod refusals;
use refusals::Refusal;

use crate::standards::v1::subsets::any::io::text::snapshot::{default_terrain_document, framed_terrain_camera_json, refit_terrain_camera_json};
use crate::standards::v1::subsets::any::schema::mutations::GisTerrainMutation;
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use {semio_plugin::AppOperationContext,semio_plugin::ArtifactOwnedToolJobRequest,semio_plugin::ArtifactToolFactoryRegistry,semio_plugin::ArtifactToolPublicationContract,semio_plugin::ArtifactToolPublicationLane,semio_plugin::Emit,semio_plugin::HistoryView,semio_plugin::InteractiveJobClassification,semio_plugin::NoDraftMutation,semio_plugin::ToolExecutionContract,semio_plugin::ToolFactoryKey,semio_plugin::ViewerApp};
use crate::viewer::gisterrain::modes::view;
use crate::viewer::gisterrain::modes::view::windows::terrain;
use crate::{GisTerrainSnapshot, GISTERRAIN_DIALECT, GIS_3D_TERRAIN_SCHEMA};
use {semio_plugin::ArtifactView,semio_plugin::ArtifactViewer,semio_plugin::ConfigView,semio_framework_artifact_reference::Dialect,semio_plugin::Fault,semio_plugin::NoConfig,semio_plugin::NoConfigMutation,semio_plugin::NoPresence,semio_plugin::NoPresenceMutation,semio_plugin::NoTransient,semio_plugin::NoTransientMutation,semio_plugin::ViewEmit,semio_plugin::Viewer};
use semio_framework_2d_compute::EngineHandles;

/// 🕹️ The interaction domain of the overlay features, the same one the editor declares.
const FEATURE_DOMAIN: &str = "features";

//#region 🔖️Command
/// 🏷️ Every verb of this viewer. All of them publish to the window-config lane only.
pub const GIS_TERRAIN_VIEW_TOOL_IDS: &[&str] = &[terrain::SET_CAMERA_ACTION_ID, terrain::CONFIGURE_DISPLAY_ACTION_ID, terrain::FIT_VIEW_ACTION_ID];
const GIS_TERRAIN_VIEW_PAYLOAD_SCHEMA: &str = "gis.terrain.view-command.v1";
const GIS_TERRAIN_VIEW_RAW_BYTES: usize = 8_192;

/// 👁️ The viewer's typed command channel. Row order is the binary variant ordinal.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum GisTerrainViewCommand {
    #[dsl(key = "setCamera")]
    SetCamera { camera_json: String },
    #[dsl(key = "configureTerrainDisplay")]
    ConfigureTerrainDisplay { mode: Option<String>, ramp: Option<String>, sun_azimuth_degrees: Option<u32>, sun_altitude_degrees: Option<u32> },
    #[dsl(key = "fitTerrainView")]
    FitTerrainView {},
}

impl Default for GisTerrainViewCommand {
    fn default() -> Self {
        Self::FitTerrainView {}
    }
}

impl GisTerrainViewCommand {
    pub fn action_id(&self) -> &'static str {
        match self {
            Self::SetCamera { .. } => terrain::SET_CAMERA_ACTION_ID,
            Self::ConfigureTerrainDisplay { .. } => terrain::CONFIGURE_DISPLAY_ACTION_ID,
            Self::FitTerrainView {} => terrain::FIT_VIEW_ACTION_ID,
        }
    }
}

impl protocol::OpBinary for GisTerrainViewCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = GIS_TERRAIN_VIEW_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}

/// 🪪️ The bridge from a dispatched action's arguments to the typed command.
pub fn command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<GisTerrainViewCommand, Fault> {
    use semio_framework_value::DslValue;
    let argument = |key: &str| args.and_then(|args| args.get(key)).filter(|value| !matches!(value, DslValue::Null));
    let text = |key: &str| argument(key).map(|value| value.as_str().map(str::to_owned).ok_or_else(|| Refusal::Display.fault())).transpose();
    let degrees = |key: &str| argument(key).map(|value| value.as_f64().filter(|value| value.fract() == 0.0 && (0.0..=360.0).contains(value)).map(|value| value as u32).ok_or_else(|| Refusal::Display.fault())).transpose();
    match action {
        terrain::SET_CAMERA_ACTION_ID => {
            let camera = argument("camera").or_else(|| argument("cameraJson")).ok_or_else(|| Refusal::Camera.fault())?;
            let camera_json = camera.as_str().map_or_else(|| semio_framework_pack_json::to_json_string(camera), str::to_owned);
            Ok(GisTerrainViewCommand::SetCamera { camera_json })
        }
        terrain::CONFIGURE_DISPLAY_ACTION_ID => Ok(GisTerrainViewCommand::ConfigureTerrainDisplay { mode: text("mode")?, ramp: text("ramp")?, sun_azimuth_degrees: degrees("sunAzimuthDegrees")?, sun_altitude_degrees: degrees("sunAltitudeDegrees")? }),
        terrain::FIT_VIEW_ACTION_ID => Ok(GisTerrainViewCommand::FitTerrainView {}),
        _ => Err(Refusal::Action.fault().with_param("action", action.to_owned())),
    }
}
//#endregion 🔖️Command

//#region 🧵️RetainedCommands
/// 🎚️ Turns one command into the addressed window-config write; the document is only read.
pub fn window_emit(command: &GisTerrainViewCommand, snapshot: &GisTerrainSnapshot, window: terrain::config::GisTerrainViewerWindowConfig, view: Option<&semio_plugin::ViewModel>) -> Result<Emit<GisTerrainMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    use terrain::config::{GisTerrainViewerWindowConfigMutation, SetCamera, SetTerrainDisplay, TerrainDisplaySettings};
    let mutation = match command {
        GisTerrainViewCommand::SetCamera { camera_json } => {
            let camera_json = framed_terrain_camera_json(camera_json, snapshot, &window.camera_json).ok_or_else(|| Refusal::Camera.fault())?;
            GisTerrainViewerWindowConfigMutation::SetCamera(SetCamera { camera_json })
        }
        GisTerrainViewCommand::ConfigureTerrainDisplay { mode, ramp, sun_azimuth_degrees, sun_altitude_degrees } => {
            let display = TerrainDisplaySettings {
                mode: mode.clone().unwrap_or(window.display.mode),
                ramp: ramp.clone().unwrap_or(window.display.ramp),
                sun_azimuth_degrees: sun_azimuth_degrees.unwrap_or(window.display.sun_azimuth_degrees),
                sun_altitude_degrees: sun_altitude_degrees.unwrap_or(window.display.sun_altitude_degrees),
            }
                .validate().map_err(|_| Refusal::Display.fault())?;
            GisTerrainViewerWindowConfigMutation::SetTerrainDisplay(SetTerrainDisplay { display })
        }
        GisTerrainViewCommand::FitTerrainView {} => GisTerrainViewerWindowConfigMutation::SetCamera(SetCamera { camera_json: refit_terrain_camera_json(&window.camera_json) }),
    };
    Ok(Emit {
        window_config_mutations: vec![terrain::config::addressed(view, mutation)?],
        ui_scope: UiDirtyScope::Partial { window_bodies: if matches!(command, GisTerrainViewCommand::SetCamera { .. }) { Vec::new() } else { vec![terrain::BODY_KEY.into()] }, panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false },
        ..Default::default()
    })
}

fn gis_terrain_view_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GIS_TERRAIN_VIEW_RAW_BYTES, 1, 1, 16_384, 7_500)
}

#[expect(clippy::unnecessary_wraps, reason = "The retained work contract takes an optional extent callback, and every command is one work item.")]
fn gis_terrain_view_extent(_command: &GisTerrainViewCommand, _snapshot: &GisTerrainSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    Some(1)
}

#[expect(clippy::too_many_arguments, reason = "The retained command reducer implements the framework's eight-argument callback contract.")]
fn gis_terrain_view_reduce(
    command: &GisTerrainViewCommand,
    snapshot: &GisTerrainSnapshot,
    config: &NoConfig,
    _history: &HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<ViewerApp<GisTerrainViewer>>>,
    _operation: &AppOperationContext,
) -> Result<Emit<GisTerrainMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    let window = terrain::config::current(&ConfigView { snapshot: config, window: context.and_then(|context| context.window_config.as_ref()) });
    window_emit(command, snapshot, window, context.and_then(|context| context.view_state.as_deref()))
}

pub struct GisTerrainViewCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl GisTerrainViewCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: GIS_TERRAIN_VIEW_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_plugin::ToolJobFactory for GisTerrainViewCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<ViewerApp<GisTerrainViewer>>;
    type Job = ArtifactRetainedCommandJob<ViewerApp<GisTerrainViewer>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        GIS_TERRAIN_VIEW_PAYLOAD_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        gis_terrain_view_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GIS_TERRAIN_VIEW_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for GisTerrainViewCommandJobFactory {
    type Owner = ViewerApp<GisTerrainViewer>;
    const TOOL_IDS: &'static [&'static str] = GIS_TERRAIN_VIEW_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = GIS_3D_TERRAIN_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: terrain::SET_CAMERA_ACTION_ID, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: terrain::CONFIGURE_DISPLAY_ACTION_ID, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: terrain::FIT_VIEW_ACTION_ID, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ];
}
//#endregion 🧵️RetainedCommands

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct GisTerrainViewer;

impl ArtifactViewer for GisTerrainViewer {
    type Snapshot = GisTerrainSnapshot;
    type Mutation = GisTerrainMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = GisTerrainViewCommand;

    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        refusals::fault_notices()
    }

    const DIALECT: Dialect = GISTERRAIN_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = GIS_3D_TERRAIN_SCHEMA;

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

    fn reference_birth()->Option<fn()->Result<GisTerrainSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(default_terrain_document())
    })}

    fn command_id(command: &Self::Command) -> &'static str {
        command.action_id()
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        command_from_action(action, args.as_ref())
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<terrain::config::GisTerrainViewerWindowConfigOwner>()
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, ViewerApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(GisTerrainViewCommandJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<ViewerApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction: &mut semio_plugin::__job::OriginalConstructionAdmission, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !GIS_TERRAIN_VIEW_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.action_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "the gis terrain view command does not match its exact registered tool").into());
        }
        let tool_id = original.command.action_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, GisTerrainViewCommand::action_id, GIS_TERRAIN_VIEW_RAW_BYTES, 1, false, |_| BoundedArtifactCommandWork::new(tool_id, gis_terrain_view_reduce, gis_terrain_view_extent))
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: ViewerApp<GisTerrainViewer>,
        owner_file: "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
        controller: "s.gis.gisterrain@1/*#viewer",
        artifact_schema: "gis.terrain",
        factory: "GisTerrainViewCommandJobFactory",
        factory_type: GisTerrainViewCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(8_192, 1, 1, 16_384, 7_500),
        tools: ["setCamera", "configureTerrainDisplay", "fitTerrainView"]
    }

    /// 👁️ `ViewEmit` has no window-config lane, so every verb travels the retained route; reaching this arm is refused.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Err(Refusal::Route.fault())
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        render_body(body_key, doc, cfg, &[], view_state)
    }

    /// 🕹️ Marks the live selection of the `features` domain on the terrain.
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
        render_body(body_key, doc, cfg, &interaction.selection(FEATURE_DOMAIN).ids, view_state).map(Some).map_err(Into::into)
    }

    /// 🕹️ Every overlay feature is a pickable target of the `features` domain.
    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        let ordered = doc.snapshot.imported_map.as_ref().map(crate::schema::imported_map::ImportedMap::feature_ids).unwrap_or_default().into_iter().map(|id| semio_plugin::TopologyNode { id, granularity: "pin".into(), parent: None }).collect();
        Ok(semio_plugin::InteractionTopology { domains: std::collections::BTreeMap::from([(FEATURE_DOMAIN.to_string(), semio_plugin::DomainTopology { ordered })]) })
    }
}

/// 🖼️ The one body renderer; `selected` names the marked features.
fn render_body(body_key: &str, doc: &ArtifactView<'_, GisTerrainSnapshot>, cfg: &ConfigView<'_, NoConfig>, selected: &[String], view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    match body_key {
        terrain::BODY_KEY => terrain::render(doc.snapshot, terrain::config::current(cfg), selected, view_state).map(semio_plugin::built_to_component_tree),
        _ => semio_plugin::built_text_to_component_tree(semio_ui_locale::Label::data(semio_ui_locale::LocalizedLabel::native("This view is not available.", "Diese Ansicht ist nicht verfügbar.").resolve(view_state.terminology, view_state.locale))),
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
fn display_mode_args(mode: &str) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::Object(vec![("mode".into(), semio_framework_value::DslValue::String(mode.into()))])
}

pub fn create_gisterrain_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(GISTERRAIN_DIALECT)
        .document(["semio", "gis", "3d"])
        .icon_id("gis3d")
        .mode_def(view::definition())
        .default_mode_id(view::GIS_TERRAIN_VIEW_MODE_VIEW)
        .window_kind_def(terrain::definition())
        .default_layout(view::layout())
        .interaction(semio_plugin::InteractionDefinition {
            id: FEATURE_DOMAIN.into(),
            label: semio_ui_locale::LocalizedLabel::native("Features", "Objekte"),
            granularities: vec![semio_plugin::GranularityDefinition { id: "pin".into(), label: semio_ui_locale::LocalizedLabel::native("Pin", "Stift"), icon_id: "map-pin".into() }],
            hierarchy: semio_plugin::HierarchyProvider::Flat,
            hover: semio_plugin::HoverSpec::default(),
            selection: semio_plugin::SelectionSpec {
                modes: vec![semio_plugin::SelectionMode::Multiple, semio_plugin::SelectionMode::Single],
                methods: vec![semio_plugin::SelectionMethod::Pick, semio_plugin::SelectionMethod::Rectangle],
                merges: vec![semio_plugin::MergeMode::Replace, semio_plugin::MergeMode::Additive, semio_plugin::MergeMode::Subtractive, semio_plugin::MergeMode::Invertive],
                transitive: false,
                broadcast: true,
            },
        })
        .window_kind_interactions(terrain::WINDOW_KIND_ID, vec![semio_plugin::InteractionRef::new(FEATURE_DOMAIN)])
        .keybinding("f", terrain::FIT_VIEW_ACTION_ID)
        .keybinding_with_args("1", terrain::CONFIGURE_DISPLAY_ACTION_ID, display_mode_args("elevation"))
        .keybinding_with_args("2", terrain::CONFIGURE_DISPLAY_ACTION_ID, display_mode_args("slope"))
        .keybinding_with_args("3", terrain::CONFIGURE_DISPLAY_ACTION_ID, display_mode_args("aspect"))
        .keybinding_with_args("4", terrain::CONFIGURE_DISPLAY_ACTION_ID, display_mode_args("hillshade"))
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
