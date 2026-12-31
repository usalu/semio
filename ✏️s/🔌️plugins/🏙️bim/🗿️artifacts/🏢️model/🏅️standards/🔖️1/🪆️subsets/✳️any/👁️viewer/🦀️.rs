//! 👁️ BIM model viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `BimModelViewer` implements `ArtifactViewer`, never
//! `ArtifactEditor`/`ArtifactApp` — `ViewerApp<BimModelViewer>` (framework SDK) is the sole runtime adapter, so this file can never
//! structurally emit an artifact or draft mutation. MUST NOT import anything from the sibling editor module
//! (`policyViewerPurityBreaches`); everything both surfaces draw lives in `crate::render`.
//!
//! 🎥️ The viewer owns exactly one kind of write: the window configuration of the window a gesture came from (camera, projection preset,
//! storey visibility, plan storey). Every verb is a retained bounded job whose publication contract names the window-config lane only.

use semio_s_artifact_bim_model_tests_5::render::world::{ELEMENT_DOMAIN, ELEMENT_GRANULARITY};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::{BIM_MODEL_DIALECT, BIM_MODEL_DOCUMENT_SCHEMA};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{kinds, Demand, ModelNode};
use semio_framework::kernel::UiDirtyScope;
use semio_framework_2d_compute::EngineHandles;
use semio_framework_artifact_reference::Dialect;
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::{
    ActionArgDef, ActionDefinition, ActionDescriptor, ActionKind, AppOperationContext, ArtifactInstanceOperationOwnerHandle, ArtifactOwnedToolJobRequest, ArtifactToolFactoryRegistry, ArtifactToolPublicationContract, ArtifactToolPublicationLane, ArtifactView, ArtifactViewer,
    CapabilityAudience, ComponentTree, ConfigView, DomainTopology, Emit, Fault, FaultCode, FaultOrigin, GranularityDefinition, HierarchyProvider, HistoryView, HoverSpec, InteractionDefinition, InteractionRef, InteractionTopology, InteractiveJobClassification, MergeMode, NoConfig,
    NoConfigMutation, NoDraftMutation, NoPresence, NoPresenceMutation, NoTransient, NoTransientMutation, SelectionMethod, SelectionMode, SelectionSpec, ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError, TopologyNode, UiAssemblyResult, ViewEmit, ViewModel, Viewer, ViewerApp,
    WindowConfigMutation, WindowConfigSnapshot, WindowEngagement, WindowEngagementStatus, WindowMeasure,
};
use semio_ui_locale::{Label, LocalizedLabel};
use semio_framework_value::{DslValue, FromValue};
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use std::collections::{BTreeMap, HashMap};


//#region 🔖️Constants
pub const SET_CAMERA: &str = "setCamera";
pub const SET_PROJECTION: &str = "setProjection";
pub const SET_PROJECTION_PARAMETER: &str = "setProjectionParam";
pub const SET_STOREY_VISIBLE: &str = "setStoreyVisible";
pub const SET_PLAN_STOREY: &str = "setPlanStorey";
pub const HIDE_ELEMENTS: &str = "hideElements";
pub const ISOLATE_ELEMENTS: &str = "isolateElements";
pub const SHOW_ALL_ELEMENTS: &str = "showAllElements";
const VIEW_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: SET_CAMERA, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: SET_PROJECTION, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: SET_PROJECTION_PARAMETER, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: SET_STOREY_VISIBLE, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: SET_PLAN_STOREY, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: HIDE_ELEMENTS, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: ISOLATE_ELEMENTS, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: SHOW_ALL_ELEMENTS, lanes: &[ArtifactToolPublicationLane::WindowConfig] },
];
/// 🏷️ Every dispatchable verb of this viewer, exactly once. All of them write window configuration and nothing else.
pub const BIM_VIEW_TOOL_IDS: &[&str] = &{
    let mut ids = [""; VIEW_PUBLICATION_CONTRACTS.len()];
    let mut index = 0;
    while index < ids.len() {
        ids[index] = VIEW_PUBLICATION_CONTRACTS[index].tool_id;
        index += 1;
    }
    ids
};
const BIM_VIEW_PAYLOAD_SCHEMA: &str = "bim.model.view-command.v1";
const BIM_VIEW_RAW_BYTES: usize = 8_192;
const BIM_VIEW_CONTROLLER: &str = "s.bim.model@1/*#viewer";
const HOVER_CHANNEL: &str = "pointer";
//#endregion 🔖️Constants

//#region 🔖️Command
/// 👁️ The viewer's typed command channel: eight window-configuration verbs. Row order is the binary variant ordinal: appending is safe,
/// reordering is a wire break.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslEnum)]
pub enum BimViewCommand {
    /// 🎥️ The camera of the addressed window as canonical JSON: `{position,target,zoom,up?}` for a world window, `{x,y,zoom}` for a plan window.
    #[dsl(key = "setCamera")]
    SetCamera { camera: String },
    /// 📐️ One projection preset field (`orthographicView`, `axonometricVariant`, `perspectiveKind`, ...) of the addressed world window.
    #[dsl(key = "setProjection")]
    SetProjection { field: String, value: String },
    /// 📐️ One numeric projection parameter (`fov`, `obliqueAngle`, ...) of the addressed world window.
    #[dsl(key = "setProjectionParam")]
    SetProjectionParameter { param: String, value: f64 },
    /// 👁️ Shows or hides one storey in the addressed world window.
    #[dsl(key = "setStoreyVisible")]
    SetStoreyVisible { storey: String, visible: bool },
    /// 🗺️ Shows another storey in the addressed plan window.
    #[dsl(key = "setPlanStorey")]
    SetPlanStorey { storey: String },
    /// 🙈️ Hides the selected elements in the addressed window.
    #[dsl(key = "hideElements")]
    HideElements,
    /// 🔦️ Shows only the selected elements in the addressed window.
    #[dsl(key = "isolateElements")]
    IsolateElements,
    /// 👁️ Shows every hidden or isolated element of the addressed window again.
    #[dsl(key = "showAllElements")]
    ShowAllElements,
}

impl Default for BimViewCommand {
    fn default() -> Self {
        Self::SetCamera { camera: String::new() }
    }
}

impl BimViewCommand {
    /// 🪪️ The manifest action id this command stands for.
    pub fn action_id(&self) -> &'static str {
        match self {
            Self::SetCamera { .. } => SET_CAMERA,
            Self::SetProjection { .. } => SET_PROJECTION,
            Self::SetProjectionParameter { .. } => SET_PROJECTION_PARAMETER,
            Self::SetStoreyVisible { .. } => SET_STOREY_VISIBLE,
            Self::SetPlanStorey { .. } => SET_PLAN_STOREY,
            Self::HideElements => HIDE_ELEMENTS,
            Self::IsolateElements => ISOLATE_ELEMENTS,
            Self::ShowAllElements => SHOW_ALL_ELEMENTS,
        }
    }
}

impl protocol::OpBinary for BimViewCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = BIM_VIEW_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        const OP_BINARY_FORMAT: u8 = 1;
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let ordinal = variants.iter().position(|(k, _)| *k == keyword).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 0, detail: format!("keyword {keyword:?} is not a declared variant") })?;
        let spec = (variants[ordinal].1.ordinary)();
        let body = store::pack_rt::encode_record_body(&spec, &record, &store::PackEncodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        let mut out = Vec::with_capacity(body.len() + 3);
        out.push(OP_BINARY_FORMAT);
        store::pack_rt::write_varint_u64(&mut out, ordinal as u64);
        out.extend_from_slice(&body);
        Ok(out)
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        const OP_BINARY_FORMAT: u8 = 1;
        let mut reader = store::pack_rt::ByteReader::new(bytes);
        let format = reader.read_u8()?;
        if format != OP_BINARY_FORMAT {
            return Err(protocol::ProtocolError::Malformed { what: "op format", offset: 0, detail: format!("unsupported op format {format}") });
        }
        let ordinal = reader.read_varint_u64()?;
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let (keyword, spec_fn) = variants.get(ordinal as usize).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 1, detail: format!("ordinal {ordinal} out of range for {} declared variants", variants.len()) })?;
        let spec = (spec_fn.ordinary)();
        let body = &bytes[reader.position()..];
        let (record, _report) = store::pack_rt::decode_record_body(body, &spec, &store::PackDecodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record).map_err(|error| protocol::ProtocolError::Malformed { what: "op record", offset: reader.position() as u64, detail: error.to_string() })
    }
}
//#endregion 🔖️Command

//#region 🎥️Configuration
fn refusal(code: &'static str, message: &str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message.to_string())
}

fn invalid(message: &str) -> Fault {
    refusal("app.command.invalid-payload", message)
}

fn window_kind(view_state: &ViewModel) -> Result<&str, Fault> {
    let id = view_state.window_id.as_deref().ok_or_else(|| refusal("bim.model.viewer.window-required", "a view change requires a concrete window"))?;
    view_state.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| refusal("bim.model.viewer.window-stale", "the addressed window is no longer open"))
}

fn wrong_window(command: &BimViewCommand) -> Fault {
    refusal("bim.model.viewer.window-kind", &format!("{} does not apply to this window", command.action_id()))
}

fn json_arguments(pairs: [(&str, DslValue); 2]) -> semio_framework_pack_json::Value {
    semio_framework_pack_json::from_dsl_value(&DslValue::object(pairs.map(|(name, value)| (name.to_string(), value))))
}

fn parsed<T: FromValue>(text: &str, what: &str) -> Result<T, Fault> {
    let value = semio_framework_pack_json::from_json_str::<DslValue>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| invalid(&format!("the {what} is not a value: {error}")))?;
    T::from_value(value).map_err(|error| invalid(&format!("the {what} is malformed: {error}")))
}

/// 🎥️ Turns one view command into the write of the addressed window's configuration, or into an explicit refusal. This is the whole behaviour of
/// the viewer's command channel and it can only ever produce a window-config mutation.
pub fn window_config_mutation(command: &BimViewCommand, view_state: &ViewModel, window_config: Option<&WindowConfigSnapshot>, selected: &[String]) -> Result<WindowConfigMutation, Fault> {
    let kind = window_kind(view_state)?;
    let (is_world, is_plan) = (kind == semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::WINDOW_KIND_ID, kind == semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::WINDOW_KIND_ID);
    let world_config = || semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::config::from_snapshot(window_config);
    let plan_config = || semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::config::from_snapshot(window_config);
    if matches!(command, BimViewCommand::HideElements | BimViewCommand::IsolateElements) && selected.is_empty() {
        return Err(refusal("bim.model.viewer.nothing-selected", "no element is selected"));
    }
    let lists = |hidden: &mut Vec<String>, isolated: &mut Vec<String>| match command {
        BimViewCommand::HideElements => {
            hidden.extend(selected.iter().cloned());
            hidden.sort();
            hidden.dedup();
        }
        BimViewCommand::IsolateElements => *isolated = selected.to_vec(),
        _ => {
            hidden.clear();
            isolated.clear();
        }
    };
    match command {
        BimViewCommand::HideElements | BimViewCommand::IsolateElements | BimViewCommand::ShowAllElements if is_world => {
            let mut config = world_config();
            lists(&mut config.hidden_elements, &mut config.isolated_elements);
            semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::config::addressed(view_state, config)
        }
        BimViewCommand::HideElements | BimViewCommand::IsolateElements | BimViewCommand::ShowAllElements if is_plan => {
            let mut config = plan_config();
            lists(&mut config.hidden_elements, &mut config.isolated_elements);
            semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::config::addressed(view_state, config)
        }
        BimViewCommand::SetCamera { camera } if is_world => {
            let orbit: store::Viewport3dOrbit = parsed(camera, "camera pose")?;
            orbit.validate().map_err(|error| invalid(&error.to_string()))?;
            semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::config::addressed(view_state, world_config().with_orbit(orbit))
        }
        BimViewCommand::SetCamera { camera } if is_plan => {
            let viewport: store::Viewport2d = parsed(camera, "camera pose")?;
            viewport.validate().map_err(|error| invalid(&error.to_string()))?;
            semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::config::addressed(view_state, plan_config().with_viewport(viewport))
        }
        BimViewCommand::SetProjection { field, value } if is_world => {
            let arguments = json_arguments([("field", DslValue::String(field.clone())), ("value", DslValue::String(value.clone()))]);
            let next = world_config().with_projection_action(SET_PROJECTION, &arguments).ok_or_else(|| invalid("the projection field or value is unknown"))?;
            semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::config::addressed(view_state, next)
        }
        BimViewCommand::SetProjectionParameter { param, value } if is_world => {
            if !value.is_finite() {
                return Err(invalid("the projection parameter is not finite"));
            }
            let arguments = json_arguments([("param", DslValue::String(param.clone())), ("value", DslValue::float(*value))]);
            let next = world_config().with_projection_action(SET_PROJECTION_PARAMETER, &arguments).ok_or_else(|| invalid("the projection parameter is unknown"))?;
            semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::config::addressed(view_state, next)
        }
        BimViewCommand::SetStoreyVisible { storey, visible } if is_world => semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::config::addressed(view_state, world_config().with_storey_visible(storey, *visible)),
        BimViewCommand::SetPlanStorey { storey } if is_plan => semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::config::addressed(view_state, plan_config().with_storey(storey)),
        other => Err(wrong_window(other)),
    }
}

pub fn view_emit(command: &BimViewCommand, view_state: Option<&ViewModel>, window_config: Option<&WindowConfigSnapshot>, selected: &[String]) -> Result<Emit<ModelMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    let view_state = view_state.ok_or_else(|| refusal("bim.model.viewer.window-required", "a view change requires a concrete window"))?;
    let mutation = window_config_mutation(command, view_state, window_config, selected)?;
    let body = if window_kind(view_state)? == semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::WINDOW_KIND_ID { semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::BODY_KEY } else { semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::BODY_KEY };
    let ui_scope = if matches!(command, BimViewCommand::SetCamera { .. }) { redraws(&[], false) } else { redraws(&[body], true) };
    Ok(Emit { window_config_mutations: vec![mutation], ui_scope, ..Default::default() })
}

/// 🎯️ The narrow refresh of the viewer: the named window bodies and, with `measures`, the window chrome.
fn redraws(bodies: &[&str], measures: bool) -> UiDirtyScope {
    UiDirtyScope::Partial { window_bodies: bodies.iter().map(|body| (*body).to_string()).collect(), panel_bodies: Vec::new(), utilities: false, tools: false, engagements: measures, measures, labels: false }
}

fn text_argument(args: Option<&DslValue>, names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| args.and_then(|args| args.get(name)).and_then(DslValue::as_str)).map(str::to_string)
}

/// 🪪️ The bridge from a dispatched action's args to the typed command. The camera pose is validated as one of the two pose shapes and
/// canonicalised to JSON text; the window kind then decides which shape it must be.
pub fn command_from_action(action: &str, args: Option<&DslValue>) -> Result<BimViewCommand, Fault> {
    let required = |names: &[&str]| text_argument(args, names).ok_or_else(|| invalid(&format!("{action} lacks its {} argument", names[0])));
    Ok(match action {
        SET_CAMERA => {
            let camera = args.and_then(|args| args.get("camera")).ok_or_else(|| invalid("setCamera carries no camera pose"))?;
            let is_orbit = <store::Viewport3dOrbit as FromValue>::from_value(camera.clone()).is_ok_and(|pose| pose.validate().is_ok());
            let is_plan = <store::Viewport2d as FromValue>::from_value(camera.clone()).is_ok_and(|pose| pose.validate().is_ok());
            if !is_orbit && !is_plan {
                return Err(invalid("the camera pose is neither an orbit nor a plan viewport"));
            }
            BimViewCommand::SetCamera { camera: semio_framework_pack_json::to_json_string(camera) }
        }
        SET_PROJECTION => BimViewCommand::SetProjection { field: required(&["field"])?, value: required(&["value"])? },
        SET_PROJECTION_PARAMETER => {
            let value = args.and_then(|args| args.get("value")).and_then(DslValue::as_f64).ok_or_else(|| invalid("setProjectionParam carries no numeric value"))?;
            BimViewCommand::SetProjectionParameter { param: required(&["param"])?, value }
        }
        SET_STOREY_VISIBLE => {
            let visible = args.and_then(|args| args.get("visible").or_else(|| args.get("value"))).and_then(DslValue::as_bool).ok_or_else(|| invalid("setStoreyVisible carries no visibility"))?;
            BimViewCommand::SetStoreyVisible { storey: required(&["storey"])?, visible }
        }
        SET_PLAN_STOREY => BimViewCommand::SetPlanStorey { storey: required(&["storey", "value"])? },
        HIDE_ELEMENTS => BimViewCommand::HideElements,
        ISOLATE_ELEMENTS => BimViewCommand::IsolateElements,
        SHOW_ALL_ELEMENTS => BimViewCommand::ShowAllElements,
        other => return Err(refusal("app.command.unsupported", &format!("the BIM viewer has no command for action '{other}'"))),
    })
}
//#endregion 🎥️Configuration

//#region 🧵️RetainedCommands
fn bim_view_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(BIM_VIEW_RAW_BYTES, 1, 1, 16_384, 7_500)
}

#[expect(clippy::unnecessary_wraps, reason = "The retained work contract takes an optional extent callback, and one window configuration write is always one work item.")]
fn bim_view_extent(_command: &BimViewCommand, _snapshot: &ModelSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    Some(1)
}

#[expect(clippy::too_many_arguments, reason = "The retained command reducer implements the framework's eight-argument callback contract.")]
#[allow(clippy::needless_pass_by_value)]
fn bim_view_reduce(
    command: &BimViewCommand,
    _snapshot: &ModelSnapshot,
    _config: &NoConfig,
    _history: &HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<ViewerApp<BimModelViewer>>>,
    _operation: &AppOperationContext,
) -> Result<Emit<ModelMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    let selected = interaction.selection.get(ELEMENT_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice());
    view_emit(command, context.and_then(|context| context.view_state.as_deref()), context.and_then(|context| context.window_config.as_ref()), selected)
}

struct BimViewCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl BimViewCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: BIM_VIEW_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_plugin::ToolJobFactory for BimViewCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<ViewerApp<BimModelViewer>>;
    type Job = ArtifactRetainedCommandJob<ViewerApp<BimModelViewer>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        BIM_VIEW_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        bim_view_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: BIM_VIEW_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for BimViewCommandJobFactory {
    type Owner = ViewerApp<BimModelViewer>;
    const TOOL_IDS: &'static [&'static str] = BIM_VIEW_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = BIM_MODEL_DOCUMENT_SCHEMA;
    /// 🔒️ WINDOW-CONFIG ONLY: naming the artifact lane here would be rejected against a viewer's own emit.
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = VIEW_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands

//#region 🔖️Viewer
/// 🗃️ The drawing of the plan window `window` for `key`: the one the instance kept while its key holds, else the one `build` makes.
fn plan_layer(instance: semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::Instance<'_>, window: &str, key: Option<semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::LayerKey>, build: impl FnOnce() -> semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::StaticLayer) -> std::sync::Arc<semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::StaticLayer> {
    let (Some(instance), Some(key)) = (instance, key) else { return std::sync::Arc::new(build()) };
    let kept = instance.with_mut::<semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::SceneOwner, _>(|owner| Ok(owner.layers.get(window).filter(|(held, _)| *held == key).map(|(_, layer)| layer.clone()))).unwrap_or_default();
    kept.unwrap_or_else(|| {
        let layer = std::sync::Arc::new(build());
        let _ = instance.with_mut::<semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::SceneOwner, _>(|owner| {
            owner.layers.insert(window.to_string(), (key, layer.clone()));
            Ok(())
        });
        layer
    })
}

/// 👁️ Reads the framework-owned selection and hover of the element domain.
fn marks_of(interaction: &semio_plugin::app::InteractionView<'_>) -> semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::Marks {
    semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::Marks { selected: interaction.selection(ELEMENT_DOMAIN).ids.clone(), hovered: interaction.hover(ELEMENT_DOMAIN, HOVER_CHANNEL).ids.clone() }
}

fn render_body(body_key: &str, instance: semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::Instance<'_>, revision: Option<[u8; 32]>, snapshot: &ModelSnapshot, cfg: &ConfigView<'_, NoConfig>, marks: &semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::Marks, labels: &semio_s_artifact_bim_model_tests::viewer::bim::terminology::BimViewerLabels, view_state: &ViewModel) -> UiAssemblyResult<ComponentTree> {
    let locale = view_state.locale;
    let demand = match body_key {
        semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::BODY_KEY => Demand::of(kinds::SOLIDS),
        semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::BODY_KEY => semio_s_artifact_bim_model_tests_5::render::plan_storey(snapshot, &semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::config::current(cfg).storey).map_or_else(Demand::default, |storey| Demand::default().with(ModelNode::Plan(storey.to_string()))),
        _ => Demand::default(),
    };
    let node = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_demand(instance, revision, snapshot, &demand, |inference| match body_key {
        semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::BODY_KEY => {
            use semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world;
            let config = world::config::current(cfg);
            match semio_plugin::WindowResourceRequests::scene(view_state, body_key) {
                Some(requests) => {
                    let key = revision.filter(|_| !semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::faulted(inference)).map(|revision| world::SceneKey::of(revision, &config, marks));
                    let pages = world::kept_pages(instance, requests.window_id, key, || world::with_meshes(instance, |meshes| world::pages_of(snapshot, inference, &config, marks, revision, meshes, requests.window_id)))?;
                    world::render_pages(&pages, locale, &requests)
                }
                None => world::render(snapshot, inference, &config, marks, locale),
            }
        },
        semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::BODY_KEY => {
            use semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan;
            let config = plan::config::current(cfg);
            let key = revision.filter(|_| !semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::faulted(inference)).map(|revision| plan::LayerKey::of(revision, snapshot, &config));
            let layer = plan_layer(instance, view_state.window_id.as_deref().unwrap_or_default(), key, || plan::static_layer(snapshot, inference, &config));
            plan::compose(&layer, &config, &marks.selected, &marks.hovered, locale)
        }
        _ => semio_plugin::built_text_node(Label::data(format!("{}: {body_key}", labels.unknown_body.as_str()))).map_err(|_| semio_plugin::PluginAssemblyError::new("bim.viewer.ui.capacity", "viewer label admission failed")),
    })?;
    Ok(semio_plugin::built_to_component_tree(node))
}

#[derive(Default, Clone, Copy)]
pub struct BimModelViewer;

impl ArtifactViewer for BimModelViewer {
    type Snapshot = ModelSnapshot;
    type Mutation = ModelMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = BimViewCommand;

    const DIALECT: Dialect = BIM_MODEL_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = BIM_MODEL_DOCUMENT_SCHEMA;

    /// 🧬️ The loaded-parent child projection, read off the snapshot's own composition fields; without it a live envelope load faults before the decoded document can replace the store.
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| refusal("bim.model.viewer.child-projection", &error.to_string()))
    }

    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![semio_s_artifact_bim_model_formula::examples::demo::source(), semio_s_artifact_bim_model_examples::examples::house::source(), semio_s_artifact_bim_model_formula::examples::office::source()]
    }

    fn reference_birth()->Option<fn()->Result<ModelSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(ModelSnapshot::default())
    })}

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::no_config_store_disposer())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin::no_presence_store_disposer())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    fn mounted_job_close_demands(_instance_id: u32, _body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand::default())
    }

    fn command_id(command: &Self::Command) -> &'static str {
        command.action_id()
    }

    fn command_from_action(action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        command_from_action(action, args)
    }

    /// 👁️ Structurally read-only. `ViewEmit` has no window-config lane at all, so every verb of this viewer travels the retained route
    /// ([`bim_view_reduce`]); this arm exists so that route's absence is a loud refusal rather than a silently dropped gesture.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Err(refusal("bim.model.viewer.retained-route-required", "a viewer window configuration write must reach the retained reducer"))
    }

    /// 🕹️ Every drawn element is a pickable target of the `elements` domain; without it the framework prunes every world pick.
    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
        let ordered = semio_s_artifact_bim_model_tests_5::render::element_ids(doc.snapshot).into_iter().map(|id| TopologyNode { id, granularity: ELEMENT_GRANULARITY.into(), parent: None }).collect();
        Ok(InteractionTopology { domains: BTreeMap::from([(ELEMENT_DOMAIN.to_string(), DomainTopology { ordered })]) })
    }

    /// 🕹️ A changed selection redraws the marks of both windows; hover keeps the framework's scope.
    fn interaction_scope(verb: semio_framework::InteractionVerb, _domains: &[&str]) -> Option<UiDirtyScope> {
        matches!(verb, semio_framework::InteractionVerb::Select | semio_framework::InteractionVerb::ClearSelection | semio_framework::InteractionVerb::SelectAll).then(|| redraws(&[semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::BODY_KEY, semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::BODY_KEY], false))
    }

    fn build_instance_operation_owner() -> Box<dyn semio_plugin::ArtifactInstanceOperationOwner> {
        Box::<semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::SceneOwner>::default()
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::config::BimViewerWorldWindowConfigOwner>()?;
        registry.register::<semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::config::BimViewerPlanWindowConfigOwner>()
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, ViewerApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(BimViewCommandJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<ViewerApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !BIM_VIEW_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.action_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "the BIM view command does not match its exact registered tool").into());
        }
        let tool_id = original.command.action_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, BimViewCommand::action_id, BIM_VIEW_RAW_BYTES, 1, false, |request| BoundedArtifactCommandWork::new(tool_id, bim_view_reduce, bim_view_extent))
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: ViewerApp<BimModelViewer>,
        owner_file: "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
        controller: "s.bim.model@1/*#viewer",
        artifact_schema: "s.bim.model@1",
        factory: "BimViewCommandJobFactory",
        factory_type: BimViewCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(8_192, 1, 1, 16_384, 7_500),
        tools: ["setCamera", "setProjection", "setProjectionParam", "setStoreyVisible", "setPlanStorey", "hideElements", "isolateElements", "showAllElements"]
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> UiAssemblyResult<ComponentTree> {
        render_body(body_key, None, None, doc.snapshot, cfg, &semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::Marks::default(), semio_s_artifact_bim_model_tests::viewer::bim::terminology::bim_viewer_labels(view_state), view_state)
    }

    fn render_with_request_context(
        owner: &ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        render_body(body_key, Some(owner), doc.committed_render_operation().map(|operation| operation.canonical_base_revision), doc.snapshot, cfg, &marks_of(interaction), semio_s_artifact_bim_model_tests::viewer::bim::terminology::bim_viewer_labels(view_state), view_state)

        })();
        rendered.map(Some).map_err(Into::into)
        }

    /// 📟️ The status of the addressed window: the count of elements its hide and isolate lists keep from view.
    fn window_engagements(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> HashMap<String, WindowEngagement> {
        let Some(id) = view_state.window_id.as_deref() else { return HashMap::new() };
        let Ok(kind) = window_kind(view_state) else { return HashMap::new() };
        let (hidden, isolated) = match kind {
            semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::WINDOW_KIND_ID => {
                let config = semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::config::current(cfg);
                (config.hidden_elements, config.isolated_elements)
            }
            semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::WINDOW_KIND_ID => {
                let config = semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::config::current(cfg);
                (config.hidden_elements, config.isolated_elements)
            }
            _ => return HashMap::new(),
        };
        let status = hidden_status(doc.snapshot, &hidden, &isolated, view_state).map(|text| WindowEngagementStatus { id: format!("{id}.hidden"), text });
        let engagement = WindowEngagement { session_active: None, options: None, input: None, control: None, controls: None, status: Some(status.into_iter().collect()), possible_engagements: None, requested_utility: None };
        HashMap::from([(id.to_string(), engagement)])
    }

    /// 🎚️ The chrome of the addressed window: the projection tree and storey toggles of a world window, the storey picker of a plan window.
    fn window_measures(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let Some(id) = view_state.window_id.as_deref() else { return HashMap::new() };
        let Ok(kind) = window_kind(view_state) else { return HashMap::new() };
        let labels = semio_s_artifact_bim_model_tests::viewer::bim::terminology::bim_viewer_labels(view_state);
        let measures = match kind {
            semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::WINDOW_KIND_ID => semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::measures(doc.snapshot, &semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::config::current(cfg), labels, viewer_action),
            semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::WINDOW_KIND_ID => semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::measures(doc.snapshot, &semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::config::current(cfg), labels, viewer_action),
            _ => return HashMap::new(),
        };
        HashMap::from([(id.to_string(), measures)])
    }
}

/// 📟️ The status line of a window that hides or isolates something: how many elements of the model it does not show, so a partial view is never taken for the whole model. `None` while the window shows everything.
pub fn hidden_status(snapshot: &ModelSnapshot, hidden: &[String], isolated: &[String], view_state: &ViewModel) -> Option<String> {
    let count = semio_s_artifact_bim_model_tests_5::render::Shown::of(snapshot, hidden, isolated).hidden_count();
    (count > 0).then(|| semio_s_artifact_bim_model_tests::viewer::bim::terminology::bim_viewer_labels(view_state).status_hidden.as_str().replace("{count}", &count.to_string()))
}

/// 🎚️ A window chrome control bound to this viewer's own controller.
pub fn viewer_action(action: &str, args: Option<DslValue>) -> ActionDescriptor {
    ActionDescriptor { controller_id: BIM_VIEW_CONTROLLER.into(), action: action.into(), args }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
/// 🗣️ A label of the viewer's one `app_labels!` block in both languages.
fn localized(pick: fn(&semio_s_artifact_bim_model_tests::viewer::bim::terminology::BimViewerLabels) -> semio_ui_locale::LabelText) -> LocalizedLabel {
    semio_s_artifact_bim_model_tests::viewer::bim::terminology::BimViewerLabels::localized(pick)
}

fn view_action(id: &str, label: LocalizedLabel, args: Vec<ActionArgDef>) -> ActionDefinition {
    ActionDefinition::bounded_catalog(id, label, ActionKind::View).with_args(args).in_palette(false).category("view")
}

/// 🧱️ The viewer manifest: the `view` mode with its world and plan windows, the eight window-configuration verbs (chrome audience), and the
/// read-only `elements` interaction domain bound to the world window.
pub fn create_bim_viewer() -> semio_plugin::AppDefinition {
    let mut builder = Viewer::builder(BIM_MODEL_DIALECT)
        .document(["semio", "bim"])
        .icon_id("building")
        .mode_def(semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::definition())
        .default_mode_id(semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::BIM_VIEW_MODE_VIEW)
        .window_kind_def(semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::definition())
        .window_kind_def(semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::definition())
        .default_layout(semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::layout())
        .view_command("setActiveExample", LocalizedLabel::native("Load example", "Beispiel laden"), "document")
        .action_describe("setActiveExample", LocalizedLabel::native("Loads the selected bundled BIM example into the viewer.", "Lädt das ausgewählte mitgelieferte BIM-Beispiel in den Viewer."))
        .command_args("setActiveExample", vec![ActionArgDef::text("exampleId", LocalizedLabel::native("Example", "Beispiel")).required()])
        .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
        .action_with(view_action(SET_CAMERA, localized(|labels| labels.set_camera), vec![ActionArgDef::text("camera", localized(|labels| labels.camera_pose)).required()]))
        .action_with(view_action(SET_PROJECTION, localized(|labels| labels.set_projection), Vec::new()))
        .action_with(view_action(SET_PROJECTION_PARAMETER, localized(|labels| labels.set_projection_parameter), Vec::new()))
        .action_with(view_action(SET_STOREY_VISIBLE, localized(|labels| labels.set_storey_visible), vec![ActionArgDef::text("storey", localized(|labels| labels.storey)).required()]))
        .action_with(view_action(SET_PLAN_STOREY, localized(|labels| labels.set_plan_storey), vec![ActionArgDef::text("storey", localized(|labels| labels.storey)).required()]))
        .action_with(view_action(HIDE_ELEMENTS, localized(|labels| labels.hide_elements), Vec::new()))
        .action_with(view_action(ISOLATE_ELEMENTS, localized(|labels| labels.isolate_elements), Vec::new()))
        .action_with(view_action(SHOW_ALL_ELEMENTS, localized(|labels| labels.show_all_elements), Vec::new()));
    for (keys, action) in [("h", HIDE_ELEMENTS), ("j", ISOLATE_ELEMENTS), ("shift+j", SHOW_ALL_ELEMENTS)] {
        builder = builder.keybinding(keys, action);
    }
    for tool_id in BIM_VIEW_TOOL_IDS {
        builder = builder.action_audience(tool_id, CapabilityAudience::Chrome).action_interactive_job(tool_id, InteractiveJobClassification::Migrated);
    }
    builder
        .interaction(InteractionDefinition {
            id: ELEMENT_DOMAIN.into(),
            label: localized(|labels| labels.elements),
            granularities: vec![GranularityDefinition { id: ELEMENT_GRANULARITY.into(), label: localized(|labels| labels.element), icon_id: "box".into() }],
            hierarchy: HierarchyProvider::Flat,
            hover: HoverSpec::default(),
            selection: SelectionSpec {
                modes: vec![SelectionMode::Multiple, SelectionMode::Single],
                methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle],
                merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive],
                transitive: false,
                broadcast: true,
            },
        })
        .window_kind_interactions(semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::WINDOW_KIND_ID, vec![InteractionRef::new(ELEMENT_DOMAIN)])
        .window_kind_interactions(semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::WINDOW_KIND_ID, vec![InteractionRef::new(ELEMENT_DOMAIN)])
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧩️Modules

//#endregion 🧩️Modules
