//! 🖥️ Imperative play app — the `ArtifactEditor` impl (dispatch-only), the aggregated command enum and the
//! manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, window renders in
//! `🎭️modes/*/🪟️windows/*`, panel trees in `📌️panels/*`, labels in `🦀️terminology.rs`, view state in
//! `🦀️config.rs`, shared compute in the artifact's `⚙️engine`. This file is a routing table: `handle` →
//! `ImperativeCommand::dispatch`, `render` → body-key → node, and a `🔖️Manifest` region that calls one
//! `definition()` per node.

use crate::editor::procedure::config::{ImperativeConfig, ImperativeConfigMutation};
use crate::editor::procedure::engine::imperative_io;
use crate::editor::procedure::modes::edit;
use crate::editor::procedure::modes::edit::windows::{main, script};
use crate::editor::procedure::panels::{catalogue as catalogue_panel, document as document_panel, inspection as inspection_panel};
use crate::editor::procedure::terminology::imperative_labels;
use crate::mutations::ProcedureMutation;
use crate::schema::default_snapshot;
use crate::{ProcedureSnapshot, Step, PROCEDURE_DOCUMENT_SCHEMA};
use semio_framework::InteractiveJobClassification;
use semio_plugin::app::InteractionView;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionKind;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactView;
use semio_plugin::CommandDefinition;
use semio_plugin::ComponentTree;
use semio_plugin::ConfigView;
use semio_plugin::DomainTopology;
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::InteractionTopology;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::MergeMode;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::TopologyNode;
// 🚧️ Dialect/StandardId/SubsetId are not yet in the crate-root re-export list (w0-f gap 1 closed
// ArtifactEditor/Editor/etc but left these three under `app::`, already reachable via
// `semio_framework::*` elsewhere) — see `crate::PROCEDURE_DIALECT`'s own
// definition for the qualified form this file only reads back through that constant.
use semio_framework_2d_compute::EngineHandles;
use store::{snapshot::ArtifactPack, };

/// 🏷️ Admits semantic labels for the imperative editor.
pub fn ui_label(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_ui_contract::Label> {
    semio_ui_contract::Label::try_from(value.as_ref()).map_err(|_| semio_plugin::PluginAssemblyError::new("imperative.ui.capacity", "label admission failed"))
}

//#region 🔖️Constants
pub const IMPERATIVE_PLAY_APP_ID: &str = "s.imperative.procedure@1/*#editor";
pub use catalogue_panel::IMPERATIVE_PLAY_BODY_CATALOGUE;
pub use document_panel::IMPERATIVE_PLAY_BODY_ARTIFACT;
pub use inspection_panel::IMPERATIVE_PLAY_BODY_INSPECTOR;
pub use main::{IMPERATIVE_PLAY_BODY_MAIN, IMPERATIVE_PLAY_WINDOW_MAIN};
pub use script::IMPERATIVE_PLAY_BODY_SCRIPT;

//#endregion 🔖️Constants

//#region 🔖️Interaction
/// 🕹️ "steps" — the single FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14) interaction domain
/// this app declares: `HierarchyProvider::Topology` over the document's own `Step::bodies` nesting
/// (`control.if`/`control.while` control-flow blocks), transitive (selecting/hovering a control step
/// covers the steps nested in its bodies).
pub const IMPERATIVE_INTERACTION_STEPS: &str = "steps";

/// 🕹️ The only granularity the "steps" domain declares — stamped on every pick row of the document
/// tree so the host synthesizes `interactionSelect` without a per-row argument map.
pub const IMPERATIVE_INTERACTION_GRANULARITY: &str = "step";

/// 🌳️ `steps` domain topology from the document's own `Step::bodies` nesting — row-id-prefixed ids
/// (matching the document panel tree's own item ids, see `document_panel::step_row_id`'s doc comment),
/// so `validate_state` prunes deleted steps and range/transitive selection walk the real control-flow
/// tree, including steps nested inside `control.if`/`control.while` bodies.
pub fn imperative_steps_topology(path: &crate::Path) -> DomainTopology {
    fn visit(steps: &[Step], parent: Option<&str>, out: &mut Vec<TopologyNode>) {
        for step in steps {
            let id = document_panel::step_row_id(&step.id);
            out.push(TopologyNode { id: id.clone(), granularity: "step".into(), parent: parent.map(str::to_string) });
            for body in step.bodies.values() {
                visit(&body.steps, Some(id.as_str()), out);
            }
        }
    }
    let mut ordered = Vec::new();
    visit(&path.steps, None, &mut ordered);
    DomainTopology { ordered }
}
//#endregion 🔖️Interaction

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ `ImperativePlayApp::Command` — the SOLE dispatch surface for imperative's own behavior,
    /// assembled from the `🎮️commands/*` payload modules. Each row states BOTH the manifest action id
    /// (`command_id()`, the camelCase id declared in `🔖️Manifest` below) and the `dsl` wire keyword (the
    /// proves they are different vocabularies. **Row order is the binary variant ordinal: appending is
    /// safe, reordering is a wire-format break.**
    pub enum ImperativeCommand for ProcedureSnapshot, ProcedureMutation, ImperativeConfig, ImperativeConfigMutation {
        "addStep" as "add-step" => add_step::AddStep,
        "addStepAt" as "add-step-at" => add_step_at::AddStepAt,
        "removeStep" as "remove-step" => remove_step::RemoveStep,
        "removeStepAt" as "remove-step-at" => remove_step_at::RemoveStepAt,
        "moveStep" as "move-step" => move_step::MoveStep,
        "moveStepAt" as "move-step-at" => move_step_at::MoveStepAt,
        "setStepParams" as "set-step-params" => set_step_params::SetStepParams,
        "setStepParamsAt" as "set-step-params-at" => set_step_params_at::SetStepParamsAt,
        "run" as "run" => run::Run,
        "setContributions" as "contributions" => set_contributions::SetContributions,
        "setActiveExample" as "active-example" => set_active_example::SetActiveExample,
        "exportDocument" as "export-document" => export_document::ExportDocument,
        "loadDocumentRequest" as "load-document-request" => load_document_request::LoadDocumentRequest,
        "importDocumentFile" as "import-document-file" => import_document_file::ImportDocumentFile,
    }
}

// 🧷️ `app_commands!` addresses each payload module by a single identifier, so every `🎮️commands/*`
// payload module is imported here under its own flat name.
use crate::editor::procedure::commands::media;
use crate::editor::procedure::commands::run;
use media::{export_document, import_document_file, load_document_request};
use crate::editor::procedure::commands::set_active_example;
use crate::editor::procedure::commands::set_contributions;
use crate::editor::procedure::commands::{add_step, add_step_at, move_step, move_step_at, remove_step, remove_step_at, set_step_params, set_step_params_at};
//#endregion 🔖️Commands

//#region 🧵️RetainedCommands
/// 🧵️ Every verb the shell may dispatch is a retained tool. `validate_ui_dispatch_classification`
/// refuses anything not classified `Migrated`, and `Migrated` only survives the guest's
/// `interactive-job.catalog-incomplete` boot check when this list, the publication contracts, the
/// extent function and the `bounded_first_step_tool_proofs!` block below all name the same ids against
/// ONE registered factory type. All ten verbs were `BatchOnlyPendingRewrite`, so every row of this
/// app's Actions pane was refused at the dispatch gate (ticket 26/09/18 slice B2c).
pub const IMPERATIVE_RETAINED_TOOL_IDS: &[&str] =
    &["addStep", "addStepAt", "removeStep", "removeStepAt", "moveStep", "moveStepAt", "setStepParams", "setStepParamsAt", "run", "setContributions", "setActiveExample"];
const IMPERATIVE_RETAINED_PAYLOAD_SCHEMA: &str = "imperative.procedure.tool-command.v1";
const IMPERATIVE_RETAINED_RAW_BYTES: usize = 8_192;
const IMPERATIVE_RETAINED_WORK_ITEMS: usize = 64;

/// 📁️ The file verbs, served by their own factory because a file is larger than a step command.
pub const IMPERATIVE_FILE_TOOL_IDS: &[&str] = &["exportDocument", "loadDocumentRequest", "importDocumentFile"];
const IMPERATIVE_FILE_RAW_BYTES: usize = media::PROCEDURE_FILE_BYTES + IMPERATIVE_RETAINED_RAW_BYTES;
const IMPERATIVE_FILE_OUTPUT_BYTES: usize = 32 * 1024 * 1024;

fn imperative_file_contract() -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::resumable(IMPERATIVE_FILE_RAW_BYTES, 64, 1, IMPERATIVE_FILE_OUTPUT_BYTES, 7_500, 1, 1)
}

/// 🚦️ Per-tool publication lanes, read straight off the command bodies: the eight structural step
/// verbs emit `artifact_mutations` only, while `run` and `setContributions` write the config store.
pub const IMPERATIVE_RETAINED_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    semio_plugin::ArtifactToolPublicationContract { tool_id: "addStep", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "addStepAt", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "removeStep", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "removeStepAt", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "moveStep", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "moveStepAt", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setStepParams", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setStepParamsAt", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "run", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setContributions", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
];

const IMPERATIVE_FILE_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    semio_plugin::ArtifactToolPublicationContract { tool_id: "exportDocument", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "loadDocumentRequest", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "importDocumentFile", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
];

fn imperative_retained_contract() -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::bounded_first_step(IMPERATIVE_RETAINED_RAW_BYTES, 64, IMPERATIVE_RETAINED_WORK_ITEMS as u64, 16_384, 7_500)
}

/// 📏️ Every imperative command is ONE bounded step: none of the ten walks a collection incrementally.
fn imperative_retained_extent(command: &ImperativeCommand, _snapshot: &ProcedureSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    let bytes = match command {
        ImperativeCommand::SetContributions(payload) => payload.json.len(),
        ImperativeCommand::SetActiveExample(payload) => payload.example_id.len(),
        ImperativeCommand::ExportDocument(payload) => payload.format.len(),
        ImperativeCommand::ImportDocumentFile(payload) => payload.name.len() + payload.payload.len(),
        _ => 0,
    };
    let admitted = if IMPERATIVE_FILE_TOOL_IDS.contains(&command.command_id()) { bytes <= IMPERATIVE_FILE_RAW_BYTES } else { bytes <= IMPERATIVE_RETAINED_RAW_BYTES && IMPERATIVE_RETAINED_TOOL_IDS.contains(&command.command_id()) };
    admitted.then_some(1)
}

/// 🧮️ One shell-supplied argument as this app's own `ValueDsl` scalar — `SetStepParams::params` is a
/// `BTreeMap<String, ValueDsl>` whose fields are private to `crate::standards::v1::subsets::any::io::text::snapshot`, so the conversion
/// goes through the engine `Value` the module already converts from.
fn imperative_value_dsl(value: &semio_framework_value::DslValue) -> crate::standards::v1::subsets::any::io::text::snapshot::ValueDsl {
    let engine = match value {
        semio_framework_value::DslValue::Bool(flag) => neural_engine::Value::Atom(neural_engine::Atom::Boolean(*flag)),
        semio_framework_value::DslValue::Number(number) => match number.as_i64() {
            Some(integer) => neural_engine::Value::Atom(neural_engine::Atom::Integer(integer)),
            None => neural_engine::Value::Atom(neural_engine::Atom::Decimal(number.as_f64())),
        },
        semio_framework_value::DslValue::String(text) => neural_engine::Value::Atom(neural_engine::Atom::String(text.clone())),
        semio_framework_value::DslValue::Null => neural_engine::Value::Atom(neural_engine::Atom::Null),
        other => neural_engine::Value::Atom(neural_engine::Atom::String(semio_framework_pack_json::to_json_string(other))),
    };
    crate::standards::v1::subsets::any::io::text::snapshot::value_to_value_dsl(&engine)
}

/// 🌉️ Resolves the React/wgpu shells' `{action, args}` pair into the typed `ImperativeCommand` every
/// dispatch path already speaks. `ArtifactEditor::command_from_action`'s default refuses EVERY id
/// (`app.command.unsupported`), so without this bridge no Actions-pane row could reach
/// `ImperativeCommand::dispatch`.
fn imperative_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<ImperativeCommand, Fault> {
    let entries: &[(String, semio_framework_value::DslValue)] = match args {
        Some(semio_framework_value::DslValue::Object(object)) => object.as_slice(),
        _ => &[],
    };
    let lookup = |keys: &[&str]| keys.iter().find_map(|key| entries.iter().find(|(name, _)| name == key).map(|(_, value)| value));
    let text = |keys: &[&str], fallback: &str| match lookup(keys) {
        Some(semio_framework_value::DslValue::String(raw)) if !raw.is_empty() => raw.clone(),
        Some(semio_framework_value::DslValue::String(_)) | None => fallback.to_string(),
        Some(other) => semio_framework_pack_json::to_json_string(other),
    };
    let optional_text = |keys: &[&str]| match lookup(keys) {
        Some(semio_framework_value::DslValue::String(raw)) if !raw.is_empty() => Some(raw.clone()),
        _ => None,
    };
    let index = |keys: &[&str]| match lookup(keys) {
        Some(semio_framework_value::DslValue::Number(value)) => value.as_f64().max(0.0) as usize,
        Some(semio_framework_value::DslValue::String(raw)) => raw.trim().parse::<usize>().unwrap_or_default(),
        _ => 0,
    };
    let optional_index = |keys: &[&str]| match lookup(keys) {
        Some(semio_framework_value::DslValue::Number(value)) => Some(value.as_f64().max(0.0) as usize),
        Some(semio_framework_value::DslValue::String(raw)) => raw.trim().parse::<usize>().ok(),
        _ => None,
    };
    let params = |keys: &[&str]| match lookup(keys) {
        Some(semio_framework_value::DslValue::Object(object)) => object.iter().map(|(name, value)| (name.clone(), imperative_value_dsl(value))).collect(),
        _ => std::collections::BTreeMap::new(),
    };
    match action {
        "addStep" => Ok(ImperativeCommand::AddStep(add_step::AddStep { kind: text(&["kind", "value"], "log.print"), index: optional_index(&["index"]) })),
        "addStepAt" => Ok(ImperativeCommand::AddStepAt(add_step_at::AddStepAt {
            kind: text(&["kind", "value"], "log.print"),
            index: optional_index(&["index"]),
            owner: optional_text(&["owner", "ownerId", "owner_id"]),
            slot: optional_text(&["slot"]),
        })),
        "removeStep" => Ok(ImperativeCommand::RemoveStep(remove_step::RemoveStep { id: text(&["id", "stepId", "step_id", "value"], "") })),
        "removeStepAt" => Ok(ImperativeCommand::RemoveStepAt(remove_step_at::RemoveStepAt {
            id: text(&["id", "stepId", "step_id", "value"], ""),
            owner: optional_text(&["owner", "ownerId", "owner_id"]),
            slot: optional_text(&["slot"]),
        })),
        "moveStep" => Ok(ImperativeCommand::MoveStep(move_step::MoveStep { id: text(&["id", "stepId", "step_id"], ""), index: index(&["index"]) })),
        "moveStepAt" => Ok(ImperativeCommand::MoveStepAt(move_step_at::MoveStepAt {
            id: text(&["id", "stepId", "step_id"], ""),
            index: index(&["index"]),
            owner: optional_text(&["owner", "ownerId", "owner_id"]),
            slot: optional_text(&["slot"]),
        })),
        "setStepParams" => Ok(ImperativeCommand::SetStepParams(set_step_params::SetStepParams { id: text(&["id", "stepId", "step_id"], ""), params: params(&["params"]) })),
        "setStepParamsAt" => Ok(ImperativeCommand::SetStepParamsAt(set_step_params_at::SetStepParamsAt {
            id: text(&["id", "stepId", "step_id"], ""),
            owner: optional_text(&["owner", "ownerId", "owner_id"]),
            slot: optional_text(&["slot"]),
            params: params(&["params"]),
        })),
        "run" => Ok(ImperativeCommand::Run(run::Run {})),
        "setContributions" => Ok(ImperativeCommand::SetContributions(set_contributions::SetContributions { json: text(&["json", "value"], "{}") })),
        "setActiveExample" => Ok(ImperativeCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: text(&["exampleId", "example_id", "id", "value"], crate::examples::demo::ID) })),
        "exportDocument" => Ok(ImperativeCommand::ExportDocument(export_document::ExportDocument { format: text(&["format", "value"], "md") })),
        "loadDocumentRequest" => Ok(ImperativeCommand::LoadDocumentRequest(load_document_request::LoadDocumentRequest {})),
        "importDocumentFile" => Ok(ImperativeCommand::ImportDocumentFile(import_document_file::ImportDocumentFile { name: text(&["name", "filename"], ""), payload: text(&["payload", "contents"], "") })),
        other => Err(Fault::new(
            semio_plugin::FaultOrigin::App,
            semio_plugin::FaultCode::new("imperative.unhandled-action"),
            format!("action '{other}' is not one of this app's declared verbs"),
        )),
    }
}

#[expect(clippy::too_many_arguments, reason = "The retained command reducer implements the framework's eight-argument callback contract.")]
fn imperative_retained_reduce(
    command: &ImperativeCommand,
    snapshot: &ProcedureSnapshot,
    config: &ImperativeConfig,
    history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<semio_plugin::EditorApp<ImperativePlayApp>>>,
    operation: &semio_plugin::AppOperationContext,
) -> Result<Emit<ProcedureMutation, ImperativeConfigMutation, NoDraftMutation>, Fault> {
    let context = context.ok_or_else(|| Fault::from("imperative-retained-children-required"))?;
    let doc = ArtifactView::with_children(snapshot, history, (*context.children).clone()).bound_to_operation(operation.clone());
    let locale = context.view_state.as_deref().map(|view| view.locale);
    match command {
        ImperativeCommand::ExportDocument(payload) => media::export_emit(payload, &doc, locale),
        ImperativeCommand::ImportDocumentFile(payload) => media::import_emit(payload, &doc, locale),
        _ => command.dispatch(&doc, &ConfigView { snapshot: config, window: None }),
    }
}

/// 🏭️ The ONE registered factory serving every retained id — `bounded_first_step_tool_proofs!` binds
/// all of them to a single `factory_type`, and the guest's catalog authority rejects a boot where a
/// registered concrete factory for any id is a different type.
struct ImperativeRetainedCommandJobFactory {
    keys: Vec<semio_framework::ToolFactoryKey>,
}

impl ImperativeRetainedCommandJobFactory {
    fn new(controller: &str) -> Self {
        Self { keys: IMPERATIVE_RETAINED_TOOL_IDS.iter().map(|tool| semio_framework::ToolFactoryKey::new(controller, *tool)).collect() }
    }
}

impl semio_framework::ToolJobFactory for ImperativeRetainedCommandJobFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<semio_plugin::EditorApp<ImperativePlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<semio_plugin::EditorApp<ImperativePlayApp>>;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        IMPERATIVE_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        imperative_retained_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: IMPERATIVE_RETAINED_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for ImperativeRetainedCommandJobFactory {
    type Owner = semio_plugin::EditorApp<ImperativePlayApp>;
    const TOOL_IDS: &'static [&'static str] = IMPERATIVE_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = PROCEDURE_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = IMPERATIVE_RETAINED_PUBLICATION_CONTRACTS;
}
struct ImperativeFileJobFactory {
    keys: Vec<semio_framework::ToolFactoryKey>,
}

impl ImperativeFileJobFactory {
    fn new(controller: &str) -> Self {
        Self { keys: IMPERATIVE_FILE_TOOL_IDS.iter().map(|tool| semio_framework::ToolFactoryKey::new(controller, *tool)).collect() }
    }
}

impl semio_framework::ToolJobFactory for ImperativeFileJobFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<semio_plugin::EditorApp<ImperativePlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<semio_plugin::EditorApp<ImperativePlayApp>>;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        IMPERATIVE_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        imperative_file_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: IMPERATIVE_FILE_RAW_BYTES, checkpoint_resume: true);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for ImperativeFileJobFactory {
    type Owner = semio_plugin::EditorApp<ImperativePlayApp>;
    const TOOL_IDS: &'static [&'static str] = IMPERATIVE_FILE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = PROCEDURE_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = IMPERATIVE_FILE_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands

//#region 🔖️ImperativePlayApp
/// 🧪️ B1: unit struct — the former `ImperativePlayRuntime`/`self.runtime` field now lives in
/// `ImperativeConfig` (see `ArtifactEditor::Config`), written via `ImperativeConfigMutation`s.
#[derive(Default)]
pub struct ImperativePlayApp;

/// 🧬️ The whole-document replacement `setActiveExample` emits. `store::os_store::text_format::empty_document_spr` (never a
/// minted `create_document_envelope`) is what keeps the guest off the `terminal shell reached Drop
/// before its app-owned bounded retirement authority detached` trap on this path; the framework
/// re-stamps the log with the live mount's identity before hydration sees it
/// (`store::os_store::text_format::stamp_document_spr_identity`), so no app ever states its own mount.
pub fn reset_procedure_document_effect(document: &ProcedureSnapshot) -> semio_plugin::Effect {
    let pack = <ProcedureSnapshot as ArtifactPack>::encode_pack(document);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("procedure", PROCEDURE_DOCUMENT_SCHEMA));
    semio_plugin::Effect::LoadDocument { pack, spr }
}

impl ArtifactEditor for ImperativePlayApp {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![crate::examples::demo::source()]
    }
    /// 🧩️ The roster both composed `s.stdio.semio` children (`flow`, `text`) open through. A
    /// `NoMembers` editor cannot materialise the children `genesis_child_pack` derives, so every
    /// whole-document load fails its archive closure leg before any of them is opened.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;
    type Snapshot = ProcedureSnapshot;
    type Mutation = ProcedureMutation;
    type Config = ImperativeConfig;
    type ConfigMutation = ImperativeConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_plugin::NoPresence;
    type PresenceMutation = semio_plugin::NoPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = ImperativeCommand;

    const DIALECT: semio_plugin::app::Dialect = crate::PROCEDURE_DIALECT;
    /// 🧬️ The crate's one loaded-parent child projection (`crate::procedure_child_restore_projection`).
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        crate::procedure_child_restore_projection(snapshot)
    }
    const DOCUMENT_SCHEMA: &'static str = PROCEDURE_DOCUMENT_SCHEMA;

    /// 📬️ The ARTIFACT lane's publication authority — a retained tool whose contract states `Artifact`
    /// has nowhere to stage its edit without one, and dies after reaching the typed operation.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    /// 📬️ The CONFIG lane's twin, for `run` and `setContributions`.
    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(store::snapshot_clone_preparation::config_apply_preparation_factory::<Self::Config, Self::ConfigMutation>())
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin::no_presence_store_disposer())
    }

    /// 👤️ `EditorApp<E>` forwards these two straight to the editor (only the VIEWER adapter falls
    /// back to the `NoPresence` owners), so an editor that declares neither leaves
    /// `PresenceStore::local_retirement_factory` empty — and every read fails closed with `presence
    /// local read requires a live exact local retirement owner`, every close with `presence close
    /// requires its installed local-root retirement factory`. The step dispatch path reads local
    /// presence, so this editor needs the owners even though its presence is `NoPresence`
    /// (`🕸️dag` and `🪐️space`'s Home declare the same pair).
    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::plugin_app_close_prelude::ArtifactBoundedFirstStepProof> {
        let proof = |factory, tool, contract| {
            semio_plugin::plugin_app_close_prelude::ArtifactBoundedFirstStepProof::new::<semio_plugin::EditorApp<ImperativePlayApp>>(
                "✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
                IMPERATIVE_PLAY_APP_ID,
                factory,
                tool,
                PROCEDURE_DOCUMENT_SCHEMA,
                contract,
            )
        };
        let mut proofs: Vec<_> = IMPERATIVE_RETAINED_TOOL_IDS.iter().map(|tool| proof("ImperativeRetainedCommandJobFactory", *tool, imperative_retained_contract()).with_factory_type::<semio_plugin::EditorApp<ImperativePlayApp>, ImperativeRetainedCommandJobFactory>()).collect();
        proofs.extend(IMPERATIVE_FILE_TOOL_IDS.iter().map(|tool| proof("ImperativeFileJobFactory", *tool, imperative_file_contract()).with_factory_type::<semio_plugin::EditorApp<ImperativePlayApp>, ImperativeFileJobFactory>()));
        proofs
    }

    /// 📏️ A procedure file arrives as one base64 payload, larger than the framework's default import extent.
    fn import_maximum_bytes(action: &str) -> usize {
        if action == "importDocumentFile" { media::PROCEDURE_FILE_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(ImperativeRetainedCommandJobFactory::new(&controller))?;
        registry.register(ImperativeFileJobFactory::new(&controller))
    }

    /// 🌉️ The `{action, args}` bridge every shell dispatch arrives as.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        imperative_command_from_action(action, args)
    }

    fn build_tool_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        let file_tool = IMPERATIVE_FILE_TOOL_IDS.contains(&original.tool_id.as_str());
        if !file_tool && !IMPERATIVE_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "procedure command does not match its exact registered tool").into());
        }
        if imperative_retained_extent(&original.command, &original.snapshot, &original.interaction_state) != Some(1) {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "procedure command payload exceeds its bounded retained extent").into());
        }
        let tool_id = original.command.command_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, ImperativeCommand::command_id, if file_tool { IMPERATIVE_FILE_RAW_BYTES } else { IMPERATIVE_RETAINED_RAW_BYTES }, IMPERATIVE_RETAINED_WORK_ITEMS, false, |request| semio_plugin::retained_command::BoundedArtifactCommandWork::new(tool_id, imperative_retained_reduce, imperative_retained_extent))
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(crate::editor::procedure::config::schema::app_schema_descriptor())
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::genesis_procedure_child_pack(snapshot, slot, child_id)
    
})())
}

    fn reference_birth()->Option<fn()->Result<ProcedureSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(default_snapshot())
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(imperative_io())
    }

    /// 🏷️ The manifest action id each command was declared under — supplied wholesale by
    /// `app_commands!`'s generated `command_id()`.
    fn command_id(command: &ImperativeCommand) -> &'static str {
        command.command_id()
    }

    fn handle(
        command: &ImperativeCommand,
        doc: &ArtifactView<'_, ProcedureSnapshot>,
        cfg: &ConfigView<'_, ImperativeConfig>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<ProcedureMutation, ImperativeConfigMutation, Self::DraftMutation>, Fault> {
        command.dispatch(doc, cfg)
    }

    /// 🕹️ `steps` domain: `HierarchyProvider::Topology` from the document's own `Step::bodies` nesting —
    /// see `imperative_steps_topology`'s doc comment.
    fn interaction_topology(doc: &ArtifactView<'_, ProcedureSnapshot>, _cfg: &ConfigView<'_, ImperativeConfig>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        let mut domains = std::collections::BTreeMap::new();
        let scene = crate::procedure_scene(doc).unwrap_or_default();
        domains.insert(IMPERATIVE_INTERACTION_STEPS.to_string(), imperative_steps_topology(&scene.path));
        InteractionTopology { domains }
    
})())
}

    /// 🎞️ `"result:out"` exports the last `run` scope (a generic data value, the port recipe's
    /// `computation.procedure`-kinded output); `"artifact:out"` replicates `ArtifactEditor::export_media`'s
    /// default whole-document-pack behavior (unreachable once this override exists).
    fn export_media(port: &str, doc: &ArtifactView<'_, ProcedureSnapshot>) -> Result<Media, MediaError> {
        match port {
            "result:out" => {
                let scene = crate::procedure_scene(doc).map_err(|error| MediaError::Payload(port.to_string(), format!("{error:?}")))?;
                let host = crate::editor::procedure::engine::ImperativeHost::from_scene(&scene);
                let result = host.run();
                let json = semio_framework_pack_json::to_json_string(&result.scope);
                neural_engine::ColdRetire::retire_cold(result);
                Ok(Media { media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value }, payload: MediaPayload::Structured { schema: "computation.procedure".into(), json } })
            }
            "artifact:out" => {
                let media_type = imperative_io().artifact_media_type;
                let bytes = doc.snapshot.encode_pack();
                Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, ProcedureSnapshot>, cfg: &ConfigView<'_, ImperativeConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<ComponentTree> {
        imperative_engine::sync_imperative_module_contributions(&cfg.snapshot.contributions_json);
        let scene = crate::procedure_scene(doc).map_err(|error| semio_plugin::PluginAssemblyError::new("imperative.child-content", format!("{error:?}")))?;
        let config = cfg.snapshot;
        let labels = imperative_labels(view_state);
        (match body_key {
            IMPERATIVE_PLAY_BODY_MAIN => main::render(&scene, &config.run_output_json, labels, view_state.locale),
            IMPERATIVE_PLAY_BODY_SCRIPT => script::render(&scene, view_state.locale),
            IMPERATIVE_PLAY_BODY_ARTIFACT => document_panel::render(&scene, labels, &semio_plugin::TreeWindows::for_body(view_state, IMPERATIVE_PLAY_BODY_ARTIFACT)),
            IMPERATIVE_PLAY_BODY_CATALOGUE => catalogue_panel::render(labels, &semio_plugin::TreeWindows::for_body(view_state, IMPERATIVE_PLAY_BODY_CATALOGUE)),
            IMPERATIVE_PLAY_BODY_INSPECTOR => inspection_panel::render(&scene, labels),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("imperative.ui.capacity", "diagnostic admission failed")),
        })
        .map(semio_plugin::built_to_component_tree)
    }
}
//#endregion 🔖️ImperativePlayApp

//#region 🔖️Manifest
/// 🧱️ The manifest stitch: one call per taxonomy node, each sourced from that node's own `definition()`.
/// Only the leaf action/keybinding declarations (which have no dedicated `_def` passthrough) are written
/// out inline.
pub fn create_imperative_app() -> semio_plugin::AppDefinition {
    Editor::builder(crate::PROCEDURE_DIALECT)
            .command(CommandDefinition {
                args: vec![ActionArgDef::text("json", LocalizedLabel::native("Contributions", "Beiträge"))],
                in_palette: false,
                ..CommandDefinition::bounded_catalog("setContributions", LocalizedLabel::native("Set Contributions", "Beiträge festlegen"), "host", ActionKind::View)
            })
            .document(["semio", "imperative"])
            .artifact_kind(crate::artifact_kind())
            .icon_id("imperative")
            .mode_def(edit::definition())
            .default_mode_id(edit::IMPERATIVE_PLAY_MODE_EDIT)
            .window_kind_def(main::definition())
            .window_kind_def(script::definition())
            .default_layout(edit::layout())
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(catalogue_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .mutation_command("addStep", LocalizedLabel::native("Add Step", "Schritt hinzufügen"), "document")
            .mutation_command("addStepAt", LocalizedLabel::native("Add Step At", "Schritt bei Position hinzufügen"), "document")
            .mutation_command("removeStep", LocalizedLabel::native("Remove Step", "Schritt entfernen"), "document")
            .action_destructive("removeStep")
            .mutation_command("removeStepAt", LocalizedLabel::native("Remove Step At", "Schritt bei Position entfernen"), "document")
            .action_destructive("removeStepAt")
            .mutation_command("moveStep", LocalizedLabel::native("Move Step", "Schritt verschieben"), "document")
            .mutation_command("moveStepAt", LocalizedLabel::native("Move Step At", "Schritt bei Position verschieben"), "document")
            .mutation_command("setStepParams", LocalizedLabel::native("Set Step Params", "Schrittparameter festlegen"), "document")
            .mutation_command("setStepParamsAt", LocalizedLabel::native("Set Step Params At", "Schrittparameter bei Position festlegen"), "document")
            .command(CommandDefinition::new("run", LocalizedLabel::native("Run", "Ausführen"), "play", "play", ActionKind::View))
            .command(
                CommandDefinition::new("setActiveExample", LocalizedLabel::native("Set Active Example", "Beispiel setzen"), "document", "file", ActionKind::View)
                    .with_args(vec![ActionArgDef::text("exampleId", LocalizedLabel::native("Example", "Beispiel")).default_value(&crate::examples::demo::ID)]),
            )
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
            .action_interactive_job("setContributions", InteractiveJobClassification::Migrated)
            .action_interactive_job("addStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("addStepAt", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeStepAt", InteractiveJobClassification::Migrated)
            .action_interactive_job("moveStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("moveStepAt", InteractiveJobClassification::Migrated)
            .action_interactive_job("setStepParams", InteractiveJobClassification::Migrated)
            .action_interactive_job("setStepParamsAt", InteractiveJobClassification::Migrated)
            .action_interactive_job("run", InteractiveJobClassification::Migrated)
            .command_args("addStep", vec![
                ActionArgDef::select("kind", LocalizedLabel::native("Kind", "Art"), vec![
                    ActionArgOption::new("state.set", LocalizedLabel::native("Set State", "Zustand setzen")),
                    ActionArgOption::new("log.print", LocalizedLabel::native("Print Log", "Log ausgeben")),
                    ActionArgOption::new("control.if", LocalizedLabel::native("If", "Wenn")),
                    ActionArgOption::new("control.while", LocalizedLabel::native("While", "Solange")),
                    ActionArgOption::new("math.add", LocalizedLabel::native("Add", "Addieren")),
                ]).default_value(&"log.print"),
            ])
            .app_command("exportDocument", LocalizedLabel::native("Export Procedure…", "Prozedur exportieren…"), "transfer", ActionKind::Shell)
            .app_command("loadDocumentRequest", LocalizedLabel::native("Import Procedure…", "Prozedur importieren…"), "transfer", ActionKind::Shell)
            .command(CommandDefinition::bounded_catalog("importDocumentFile", LocalizedLabel::native("Import Procedure File", "Prozedurdatei importieren"), "transfer", ActionKind::Mutation).with_in_palette(false))
            .action_interactive_job("exportDocument", InteractiveJobClassification::Migrated)
            .action_interactive_job("loadDocumentRequest", InteractiveJobClassification::Migrated)
            .action_interactive_job("importDocumentFile", InteractiveJobClassification::Migrated)
            .action_describe("exportDocument", LocalizedLabel::native("Downloads the steps and variables as Markdown, Word, PDF, HTML, plain text or JSON, and reports what the format cannot hold.", "Lädt die Schritte und Variablen als Markdown, Word, PDF, HTML, reinen Text oder JSON herunter und meldet, was das Format nicht aufnehmen kann."))
            .action_describe("loadDocumentRequest", LocalizedLabel::native("Opens the host's file picker for a procedure file, whose steps and variables then replace the current ones.", "Öffnet die Dateiauswahl des Hosts für eine Prozedurdatei, deren Schritte und Variablen dann die aktuellen ersetzen."))
            .action_describe("importDocumentFile", LocalizedLabel::native("Loads a Markdown, Word, HTML, text or JSON file into the procedure as one undoable edit.", "Lädt eine Markdown-, Word-, HTML-, Text- oder JSON-Datei als eine rückgängig machbare Änderung in die Prozedur."))
            .action_destructive("importDocumentFile")
            .command_args("exportDocument", vec![ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), vec![
                ActionArgOption::new("md", LocalizedLabel::native("Markdown", "Markdown")),
                ActionArgOption::new("docx", LocalizedLabel::native("Word document (DOCX)", "Word-Dokument (DOCX)")),
                ActionArgOption::new("pdf", LocalizedLabel::native("PDF", "PDF")),
                ActionArgOption::new("html", LocalizedLabel::native("Web page (HTML)", "Webseite (HTML)")),
                ActionArgOption::new("txt", LocalizedLabel::native("Plain text (TXT)", "Reiner Text (TXT)")),
                ActionArgOption::new("json", LocalizedLabel::native("Procedure data (JSON)", "Prozedurdaten (JSON)")),
            ]).default_value(&"md")])
            .command_args("importDocumentFile", ActionArgDef::file_drop(&media::PROCEDURE_FILE_EXTENSIONS, media::PROCEDURE_FILE_RAW_BYTES))
            .keybinding("mod+z", "undo")
            .keybinding("mod+shift+z", "redo")
            .interaction(InteractionDefinition {
                id: IMPERATIVE_INTERACTION_STEPS.into(),
                label: LocalizedLabel::native("Steps", "Schritte"),
                granularities: vec![GranularityDefinition { id: IMPERATIVE_INTERACTION_GRANULARITY.into(), label: LocalizedLabel::native("Step", "Schritt"), icon_id: "square".into() }],
                hierarchy: HierarchyProvider::Topology,
                hover: HoverSpec { transitive: true, ..HoverSpec::default() },
                selection: SelectionSpec {
                    modes: vec![SelectionMode::Multiple, SelectionMode::Single],
                    methods: vec![SelectionMethod::Pick],
                    merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive, MergeMode::Range],
                    transitive: true,
                    broadcast: true,
                },
            })
            .window_kind_interactions(IMPERATIVE_PLAY_WINDOW_MAIN, vec![IMPERATIVE_INTERACTION_STEPS.into()])
            .io(imperative_io())
            .action_describe("addStep", LocalizedLabel::native("Appends a new step of the given kind (for example a control, math, text or effect step) to the end of the procedure.", "Hängt einen neuen Schritt der angegebenen Art (etwa einen Steuerungs-, Mathe-, Text- oder Effektschritt) an das Ende der Prozedur an."))
            .action_describe("addStepAt", LocalizedLabel::native("Appends a new step of the given kind inside a slot of a control step (such as the then or else branch of an if), or to the procedure's end without owner and slot.", "Hängt einen neuen Schritt der angegebenen Art in einen Slot eines Steuerungsschritts (etwa den Dann- oder Sonst-Zweig eines Wenn) an, ohne Besitzer und Slot an das Ende der Prozedur."))
            .action_describe("removeStep", LocalizedLabel::native("Removes one step by id from the top level of the procedure, including every step nested inside it.", "Entfernt einen Schritt anhand seiner Id aus der obersten Ebene der Prozedur, samt aller darin verschachtelten Schritte."))
            .action_describe("removeStepAt", LocalizedLabel::native("Removes one step by id from a control step's slot, or from the top level, including every step nested inside it.", "Entfernt einen Schritt anhand seiner Id aus dem Slot eines Steuerungsschritts oder der obersten Ebene, samt aller darin verschachtelten Schritte."))
            .action_describe("moveStep", LocalizedLabel::native("Moves one top-level step to a new position (index) in the procedure.", "Verschiebt einen Schritt der obersten Ebene an eine neue Position (Index) in der Prozedur."))
            .action_describe("moveStepAt", LocalizedLabel::native("Moves one step to a new position (index) within its control step's slot or the top level.", "Verschiebt einen Schritt an eine neue Position (Index) innerhalb des Slots seines Steuerungsschritts oder der obersten Ebene."))
            .action_describe("setStepParams", LocalizedLabel::native("Replaces the parameters of one top-level step with the given name-to-value map.", "Ersetzt die Parameter eines Schritts der obersten Ebene durch die angegebene Zuordnung von Namen zu Werten."))
            .action_describe("setStepParamsAt", LocalizedLabel::native("Replaces the parameters of one step inside a control step's slot, or at the top level, with the given name-to-value map.", "Ersetzt die Parameter eines Schritts im Slot eines Steuerungsschritts oder der obersten Ebene durch die angegebene Zuordnung von Namen zu Werten."))
            .action_describe("run", LocalizedLabel::native("Runs the procedure from its first step and shows the resulting variable scope in the output view; the procedure itself is not changed.", "Führt die Prozedur ab dem ersten Schritt aus und zeigt den entstandenen Variablenbereich in der Ausgabeansicht; die Prozedur selbst ändert sich nicht."))
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole procedure with the bundled demo program, or with an empty procedure for any other example id.", "Ersetzt die gesamte Prozedur durch das mitgelieferte Demoprogramm, bei jeder anderen Beispiel-Id durch eine leere Prozedur."))
            .action_destructive("setActiveExample")
            .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️UnitTests
/// 🧪️ Shared test scaffolding for every taxonomy node's own `🧪️Tests` region — a component file must be
/// able to drive the whole app without re-deriving the harness.
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub(crate) mod unit_tests;
//#endregion 🧪️UnitTests

//#region 🪢️TaxonomyMounts



//#endregion 🪢️TaxonomyMounts

//#region 🧩️ArtifactItems4
pub mod artifact_items_4 {
//#region 🔖️Register
/// 🔖️ This artifact's declaration (ticket 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE M1) — replaces
/// the old side-effecting `register()`, which called four different global registries directly from a
/// plugin `.setup()` callback. `bootstrap_imperative_runtime()` runs here too, NOT as a §6 registrar
/// (`register_language`/`register_artifact_schema_descriptor`/… all ARE §6 and now live in the builder
/// chain below) but as this artifact's OWN native-module bootstrap
/// (`register_native_imperative_module` × 4 + `register_default_imperative_contributions`) — it has no
/// `ArtifactDeclaration` field because it isn't one of the census's global SDK registrars, it is
/// imperative's private compute-runtime setup. `Once`-guarded, so calling it eagerly here reproduces
/// the old `register()`'s timing exactly (native modules populated before any `ImperativeHost`/
/// `render()` call can observe an empty registry) without adding a second purpose to `.setup()` — see
/// the plugin root's own doc for why `.setup()` stays narrowed to `register_app_schema` alone. Lives at
/// the artifact root, not `⚙️engine` (reloc-g7 revision of that same ticket) — `declaration()` describes
/// the artifact (kind/schema/io/ownership), it is not engine behaviour.
///
/// 🔄️ UPDATE (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES): `⚙️engine` is deleted.
/// `bootstrap_imperative_runtime()` and `io_registry` now live in `🚪️io` (multi-caller: this
/// `declaration()`, the app's `🎚️config`, and the app engine's `ImperativeHost::from_scene` — an
/// artifact must not depend on its app, so both stayed artifact-side rather than moving to the app),
/// reached below by their full qualified path. `bootstrap_imperative_runtime` stays `pub` (widened from
/// its former `pub(crate)`) since the app engine module now reaches it by the same long qualified path.
pub fn definition() -> Result<semio_plugin::ArtifactDefinition, semio_plugin::ArtifactDefinitionError> {
    use semio_plugin::{ArtifactCapability, ArtifactCapabilityKind, ArtifactDefinition, ArtifactIdentity, ArtifactIdentityClaim, ArtifactIdentityNamespace, ArtifactLocale, ArtifactLocalization};
    let rows: &[semio_plugin::ArtifactCapabilityRow<'_>] = &[
        ("s.imperative.procedure.standard.v1", "standard", "1", &[], None),
        ("s.imperative.procedure.standard.v1.profile.any", "profile", "any", &[], None),
        ("s.imperative.procedure.schema.artifact", "schema", "s.imperative.procedure", &[("schema", "s.imperative.procedure")], None),
        ("s.imperative.procedure.inference.artifact", "inference", "s.imperative.procedure.inference", &[("schema", "s.imperative.procedure.inference")], None),
        ("s.imperative.procedure.inference.run", "inference", "s.imperative.procedure.run", &[("schema", "s.imperative.procedure.run")], None),
        ("s.imperative.procedure.composer.native", "composer", "s.imperative.procedure@1/*", &[("dialect", "s.imperative.procedure@1/*")], None),
        ("s.imperative.procedure.composer.json", "composer", "s.stdio.json@rfc8259/*", &[("composition-route", "26:s.imperative.procedure@1/*22:s.stdio.json@rfc8259/*")], None),
        ("s.imperative.procedure.composer.md", "composer", "s.stdio.md@commonmark/*", &[("composition-route", "26:s.imperative.procedure@1/*23:s.stdio.md@commonmark/*")], None),
        ("s.imperative.procedure.composer.docx", "composer", "s.stdio.docx@ecma-376/*", &[("composition-route", "26:s.imperative.procedure@1/*23:s.stdio.docx@ecma-376/*")], None),
        ("s.imperative.procedure.composer.html", "composer", "s.stdio.html@5/*", &[("composition-route", "26:s.imperative.procedure@1/*16:s.stdio.html@5/*")], None),
        ("s.imperative.procedure.composer.pdf", "composer", "s.stdio.pdf@1.4/*", &[("composition-route", "26:s.imperative.procedure@1/*17:s.stdio.pdf@1.4/*")], None),
        ("s.imperative.procedure.composer.txt", "composer", "s.stdio.txt@utf-8/*", &[("composition-route", "26:s.imperative.procedure@1/*19:s.stdio.txt@utf-8/*")], None),
        ("s.imperative.procedure.grammar.document", "grammar", "procedure.document", &[("grammar", "procedure.document")], None),
        ("s.imperative.procedure.grammar.diff", "grammar", "imperative.procedure.diff", &[("grammar", "imperative.procedure.diff")], None),
        ("s.imperative.procedure.grammar.pack", "grammar", "procedure.pack", &[("grammar", "procedure.pack")], None),
        ("s.imperative.procedure.codec.document.v1", "codec", "procedure.document/v1:imperative", &[("codec", "procedure.document/v1"), ("codec-extension", "21:procedure.document/v1:imperative")], None),
        ("s.imperative.procedure.localization.en", "localization", "Procedure", &[], Some(("en", "Procedure"))),
        ("s.imperative.procedure.localization.de", "localization", "Prozedur", &[], Some(("de", "Prozedur"))),
    ];
    let mut definition = ArtifactDefinition::new(ArtifactIdentity::parse("s.imperative.procedure")?);
    for (identity, kind, descriptor, claims, localization) in rows {
        let mut capability = ArtifactCapability::new(ArtifactIdentity::parse(*identity)?, ArtifactCapabilityKind::parse(*kind)?).descriptor(descriptor.as_bytes())?;
        for (namespace, value) in *claims {
            capability = capability.claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::parse(*namespace)?, *value)?)?;
        }
        if let Some((locale, text)) = localization {
            capability = capability.localization(ArtifactLocalization::new(ArtifactLocale::parse(*locale)?, *text)?)?;
        }
        definition = definition.capability(capability)?;
    }
    Ok(definition)
}

pub fn declaration() -> Result<semio_plugin::ArtifactDeclaration, semio_plugin::ArtifactDefinitionError> {
    crate::standards::v1::subsets::any::io::bootstrap_imperative_runtime();
    semio_plugin::ArtifactDeclaration::builder(definition()?)
        .schema(crate::schema::procedure_artifact_schema_descriptor())
        .snapshot_inference::<crate::standards::v1::subsets::any::schema::inferences::ProcedureInference, _>(crate::standards::v1::subsets::any::schema::inferences::procedure_artifact_inference_descriptor())
        .snapshot_inference::<crate::standards::v1::subsets::any::schema::inferences::run::ProcedureRunInference, _>(crate::standards::v1::subsets::any::schema::inferences::run::procedure_run_inference_descriptor())
        .composers(crate::standards::v1::subsets::any::io::io_registry::entries())
        .io_entries(crate::standards::v1::subsets::any::io::hubs::hub_io_entries())
        .languages(pilot_languages())
        .document_codec::<semio_plugin::EditorApp<crate::editor::procedure::ImperativePlayApp>>()
        .try_build()
}

/// 📌️ Handcrafted facet grammars (text) and protocols (binary) for in-process execution — built once
/// and leaked to a `&'static` slice since `dsl::passthrough_hooks` isn't `const fn`. Private:
/// `declaration()` above is its only caller (moved here with it from `⚙️engine`, ticket
/// 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE reloc-g7 — kept unexported, not widened).
pub fn pilot_languages() -> &'static [semio_framework_dsl::LanguageSpec] {
    static LANGUAGES: std::sync::OnceLock<Vec<semio_framework_dsl::LanguageSpec>> = std::sync::OnceLock::new();
    LANGUAGES
        .get_or_init(|| {
            vec![
                semio_framework_dsl::LanguageSpec {
                    id: "procedure.document",
                    extension: Some("procedure"),
                    role: semio_framework_dsl::LanguageRole::Document,
                    grammar: Some(crate::standards::v1::subsets::any::io::text::snapshot::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(crate::standards::v1::subsets::any::io::text::snapshot::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(crate::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("procedure.document"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "imperative.procedure.diff",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Diff,
                    grammar: Some(crate::standards::v1::subsets::any::io::text::diff::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(crate::standards::v1::subsets::any::io::text::diff::COMPONENT_GRAMMAR_PATH),
                    protocol: None,
                    protocol_path: None,
                    hooks: semio_framework_dsl::passthrough_hooks("imperative.procedure.diff"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "procedure.pack",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Pack,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(crate::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("procedure.pack"),
                },
            ]
        })
        .as_slice()
}
//#endregion 🔖️Register
}
//#endregion 🧩️ArtifactItems4
