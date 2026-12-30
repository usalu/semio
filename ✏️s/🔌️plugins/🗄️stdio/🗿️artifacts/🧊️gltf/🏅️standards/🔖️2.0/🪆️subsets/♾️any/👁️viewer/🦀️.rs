//! 👁️ glTF viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `GltfAnyViewer`
//! implements `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<GltfAnyViewer>`
//! (framework SDK) is the sole runtime adapter, so this file can never structurally emit an artifact
//! or draft mutation. MUST NOT reference the sibling editor module.

use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::viewer::gltf::modes::view as view_mode;
use crate::viewer::gltf::modes::view::windows::main;
use crate::viewer::gltf::surface::config::GltfViewConfig;
use crate::viewer::gltf::surface::config::GltfViewConfigMutation;
use crate::viewer::gltf::surface::faults::refuse;
use crate::viewer::gltf::surface::view::{self, VIEW_COMMANDS};
use crate::viewer::gltf::surface::{cache, panels, viewport, DOMAIN};
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::GltfMutation;
use semio_plugin::app::InteractionView;
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::Fault;
use semio_ui_locale::{Label, LocalizedLabel};
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::{AppOperationContext, ArtifactOwnedToolJobFactory, ArtifactOwnedToolJobRequest, ArtifactToolFactoryRegistry, ArtifactToolPublicationContract, ArtifactToolPublicationLane, Emit, InteractiveJobClassification, NoDraftMutation, ToolExecutionContract, ToolFactoryKey, ToolJobFactory, ViewerApp};
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use {semio_framework_artifact_reference::StandardId};
use {semio_framework_artifact_reference::SubsetId};
use semio_plugin::ViewEmit;
use semio_plugin::Viewer;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Dialect
/// 🪪️ Verified against this artifact's own `📸️snapshot/🦀️.rs`
/// `impl ArtifactAnalysis for …AnalyzerAnalysis { const DIALECT }` row (read, not guessed) — see
/// the packet report for the exact grep evidence per subset.
pub const GLTF_ANY_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.gltf", standard: StandardId("2.0"), subset: SubsetId::ANY };
pub const GLTF_ANY_DOCUMENT_SCHEMA: &str = "stdio.gltf";
//#endregion 🔖️Dialect

//#region 🔖️Command
/// 👁️ One of [`VIEW_COMMANDS`] with its host arguments; the viewer changes nothing but its own view.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
pub struct GltfAnyViewCommand {
    pub tool: String,
    pub args: semio_framework_value::DslValue,
}

/// 👁️ Shows every hidden node again.
impl Default for GltfAnyViewCommand {
    fn default() -> Self {
        Self { tool: "gltfShowAll".to_string(), args: semio_framework_value::DslValue::Null }
    }
}

impl protocol::OpBinary for GltfAnyViewCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = GLTF_ANY_VIEW_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let parsed = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Malformed { what: "GltfAnyViewCommand", offset: 0, detail: error.to_string() })?;
        <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|error| protocol::ProtocolError::Malformed { what: "GltfAnyViewCommand", offset: 0, detail: error.to_string() })
    }
}
//#endregion 🔖️Command

//#region 🔖️RetainedCommands
const GLTF_ANY_VIEW_TOOL_IDS: &[&str] = &["gltfToggleHidden", "gltfShowAll", "gltfToggleIsolate", "gltfToggleFold", "gltfCollapseAll", "gltfExpandAll", "gltfSetViewOption", "gltfSearch", "gltfFrameSelection", "gltfViewPreset", "gltfExportPicture", "setCamera"];
const GLTF_ANY_VIEW_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "gltfToggleHidden", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfShowAll", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfToggleIsolate", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfToggleFold", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfCollapseAll", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfExpandAll", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfSetViewOption", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfSearch", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfFrameSelection", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfViewPreset", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfExportPicture", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::Config] },
];
const GLTF_ANY_VIEW_SCHEMA: &str = "stdio.gltf.view-command.v1";
const GLTF_ANY_VIEW_BYTES: usize = 8_192;

fn gltf_any_view_command_id(command: &GltfAnyViewCommand) -> &'static str {
    VIEW_COMMANDS.iter().find(|row| row.id == command.tool).map_or("other", |row| row.id)
}

fn gltf_any_view_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GLTF_ANY_VIEW_BYTES, 64, 1, 65_536, 7_500)
}

fn gltf_any_view_extent(_command: &GltfAnyViewCommand, _snapshot: &GltfSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    Some(1)
}

fn gltf_any_view_plan(command: &GltfAnyViewCommand, snapshot: &GltfSnapshot, config: &GltfViewConfig, selected: &[String], document_id: &str) -> Result<Vec<GltfViewConfigMutation>, Fault> {
    view::plan(&command.tool, &command.args, snapshot, config, selected, document_id, true).unwrap_or_else(|| Err(refuse("unknown command")))
}

fn gltf_any_view_reduce(
    command: &GltfAnyViewCommand,
    snapshot: &GltfSnapshot,
    config: &GltfViewConfig,
    _history: &semio_plugin::HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<ViewerApp<GltfAnyViewer>>>,
    operation: &AppOperationContext,
) -> Result<Emit<GltfMutation, GltfViewConfigMutation, NoDraftMutation>, Fault> {
    let selected = interaction.selection.get(DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice());
    Ok(Emit { config_mutations: gltf_any_view_plan(command, snapshot, config, selected, &operation.parent_document_id)?, ..Default::default() })
}

struct GltfAnyViewFactory {
    keys: Vec<ToolFactoryKey>,
}

impl ToolJobFactory for GltfAnyViewFactory {
    type Payload = ArtifactRetainedCommandPayload<ViewerApp<GltfAnyViewer>>;
    type Job = ArtifactRetainedCommandJob<ViewerApp<GltfAnyViewer>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { GLTF_ANY_VIEW_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { gltf_any_view_contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GLTF_ANY_VIEW_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for GltfAnyViewFactory {
    type Owner = ViewerApp<GltfAnyViewer>;
    const TOOL_IDS: &'static [&'static str] = GLTF_ANY_VIEW_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = GLTF_ANY_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = GLTF_ANY_VIEW_CONTRACTS;
}
//#endregion 🔖️RetainedCommands

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct GltfAnyViewer;

impl ArtifactViewer for GltfAnyViewer {
    type Snapshot = GltfSnapshot;
    type Mutation = GltfMutation;
    type Config = GltfViewConfig;
    type ConfigMutation = GltfViewConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = GltfAnyViewCommand;

    const DIALECT: Dialect = GLTF_ANY_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = GLTF_ANY_DOCUMENT_SCHEMA;

    fn reference_birth()->Option<fn()->Result<GltfSnapshot, Fault>>{Some(||{
        Ok(GltfSnapshot::default())
    })}

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        GLTF_ANY_VIEW_TOOL_IDS
            .iter()
            .map(|tool| semio_plugin::ArtifactBoundedFirstStepProof::new::<ViewerApp<Self>>("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/👁️viewer/🦀️.rs", "s.stdio.gltf@2.0/*#viewer", "GltfAnyViewFactory", tool, "stdio.gltf", gltf_any_view_contract()).with_factory_type::<ViewerApp<Self>, GltfAnyViewFactory>())
            .collect()
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, ViewerApp<Self>>) -> Result<(), Fault> {
        let keys = GLTF_ANY_VIEW_TOOL_IDS.iter().map(|tool| ToolFactoryKey::new(registry.controller_id(), *tool)).collect();
        registry.register(GltfAnyViewFactory { keys })
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<ViewerApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction: &mut semio_plugin::__job::OriginalConstructionAdmission, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !GLTF_ANY_VIEW_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if gltf_any_view_command_id(&original.command) != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-view-tool-mismatch").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, gltf_any_view_command_id, GLTF_ANY_VIEW_BYTES, 1, false, |request| BoundedArtifactCommandWork::new(gltf_any_view_command_id(&request.command), gltf_any_view_reduce, gltf_any_view_extent))
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Config, Self::ConfigMutation>())
    }

    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        crate::viewer::gltf::surface::faults::notices()
    }

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        Ok(view::topology(&doc.snapshot.document))
    }

    fn command_id(command: &Self::Command) -> &'static str {
        gltf_any_view_command_id(command)
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() {
            return Err(fault);
        }
        if !GLTF_ANY_VIEW_TOOL_IDS.contains(&action) {
            return Err(refuse("unknown command"));
        }
        Ok(GltfAnyViewCommand { tool: action.to_string(), args: args.clone().unwrap_or(semio_framework_value::DslValue::Null) })
    }

    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Ok(ViewEmit { config_mutations: gltf_any_view_plan(command, doc.snapshot, cfg.snapshot, interaction.selection(DOMAIN).ids.as_slice(), doc.operation_optional().map(|operation| operation.parent_document_id.as_str()).or(doc.parent_document_id()).unwrap_or_default())?, ..Default::default() })
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        gltf_any_viewer_render(body_key, doc, cfg.snapshot, view_state, &[], None)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        gltf_any_viewer_render(body_key, doc, cfg.snapshot, view_state, interaction.selection(DOMAIN).ids.as_slice(), interaction.hover(DOMAIN, "pointer").ids.first().map(String::as_str)).map(Some).map_err(Into::into)
    }
}

fn gltf_any_viewer_render(body_key: &str, doc: &ArtifactView<'_, GltfSnapshot>, config: &GltfViewConfig, view_state: &semio_plugin::ViewModel, selected: &[String], hovered: Option<&str>) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let windows = semio_plugin::TreeWindows::for_body(view_state, body_key);
    match body_key {
        main::BODY_KEY => viewport::render(doc.snapshot, cache::revision(doc), doc.parent_document_id(), config, selected, hovered, None, false, view_state, main::SURFACE_ID, main::BODY_KEY),
        main::OUTLINER_BODY_KEY => panels::outliner(doc.snapshot, doc.parent_document_id().unwrap_or_default(), config, selected, &windows, view_state.locale, "s.stdio.gltf@2.0/*#viewer", false),
        main::FINDINGS_BODY_KEY => panels::findings(doc.snapshot, cache::revision(doc), &windows, view_state.locale, "s.stdio.gltf@2.0/*#viewer"),
        _ => return semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
    }
    .map(semio_plugin::built_to_component_tree)
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_gltf_any_viewer() -> semio_plugin::AppDefinition {
    let mut builder = Viewer::builder(GLTF_ANY_DIALECT)
        .document(["stdio", "gltf"])
        .icon_id("box")
        .mode_def(view_mode::definition())
        .default_mode_id(view_mode::GLTF_ANY_VIEW_MODE_ID)
        .window_kind_def(main::definition())
        .window_kind_def(main::outliner_definition())
        .window_kind_def(main::findings_definition())
        .interaction(main::interaction())
        .default_layout(view_mode::layout());
    for row in VIEW_COMMANDS {
        builder = builder
            .command(semio_plugin::CommandDefinition::new(row.id, LocalizedLabel::native(row.name.0, row.name.1), "view", "box", semio_plugin::ActionKind::View))
            .action_interactive_job(row.id, InteractiveJobClassification::Migrated)
            .action_describe(row.id, LocalizedLabel::native(row.description.0, row.description.1));
        for (keys, name, value) in row.shortcuts {
            builder = if name.is_empty() {
                builder.keybinding(*keys, row.id)
            } else {
                builder.keybinding_with_args(*keys, row.id, semio_framework_value::DslValue::object([(name.to_string(), semio_framework_value::DslValue::String(value.to_string()))]))
            };
        }
    }
    builder.command_args("gltfSetViewOption", view::view_option_args()).command_args("gltfExportPicture", view::picture_args()).command_args("gltfViewPreset", view::preset_args()).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
