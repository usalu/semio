//! 🏛️ Architect editor — the `ArtifactEditor` impl (dispatch-only), the aggregated command enum and
//! the manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, the five window
//! surfaces in `🎭️modes/✏️edit/🪟️windows/*`, panel trees in `📌️panels/*`, view state in
//! `🦀️config.rs`, presentation factories in `🦀️chrome.rs`, the register bridge in `🦀️catalog.rs`;
//! pure derived reads over the document live in the artifact's own `🧬️schema` / `🧬️schema/💡️inferences`
//! (see `//#region 🔧️Behavior` below for the app-scoped, `&mut`-taking counterpart).

use crate::editor::architect::catalog::{adjacency_kind_from_id, analysis_kind_picker_options, parse_entity_id, parse_entity_id_from_args, parse_register_id, report_kind_picker_options, REGISTER_IDS};
use crate::editor::architect::commands::adjacency::{set_adjacency_field, set_adjacency_filter, set_adjacency_kind};
use crate::editor::architect::commands::analysis::{run_analysis, run_report, run_validation};
use crate::editor::architect::commands::element::{add_element, remove_element};
use crate::editor::architect::commands::example::set_active_example;
use crate::editor::architect::commands::exchange::{export_program, import_program, import_program_request, ARCHITECT_EXPORT_FORMATS, ARCHITECT_IMPORT_EXTENSIONS, ARCHITECT_TABLE_FILE_BYTES, ARCHITECT_TABLE_FILE_RAW_BYTES};
use crate::editor::architect::commands::graph::{node_graph_edit, node_graph_viewport};
use crate::editor::architect::commands::register::{add_register_item, add_step, patch_register_item, remove_register_item, remove_step, rename_step, select_register};
use crate::editor::architect::commands::search::query;
use crate::editor::architect::commands::template::apply;
use crate::editor::architect::config::{ArchitectConfig, ArchitectConfigMutation};
use crate::editor::architect::modes::edit as edit_mode;
use crate::editor::architect::modes::edit::windows::{adjacency as adjacency_window, graph as graph_window, register as register_window, report as report_window, trace as trace_window};
use crate::editor::architect::modes::{report as report_mode, review as review_mode};
use crate::editor::architect::panels::{catalogue as catalogue_panel, document as document_panel, inspection as inspection_panel};
use crate::editor::architect::presence::{ArchitectPresence, ArchitectPresenceMutation};
use crate::standards::v1::subsets::any::schema::mutations::ProgramMutation;
use crate::standards::v1::subsets::any::schema::registers::catalog::RegisterRow;
use crate::standards::v1::subsets::any::schema::{snapshot::{sample_plugin, ProgramSnapshot, ARCHITECT_PROGRAM_SCHEMA}};
// 🚧️ `Dialect`/`InteractionView` are only reachable through `app`, not yet in the crate-root
// re-export list (see the identical note in the sibling viewer surface's root `🦀️.rs`).
use semio_framework_value::DslValue as Value;
use semio_plugin::app::{ArtifactOwnedToolJobContext, ArtifactOwnedToolJobRequest, Dialect, InteractionView};
use semio_plugin::retained_command::{ArtifactCommandWork, ArtifactRetainedCommandInputs, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionKind;
use semio_plugin::CommandDefinition;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HistoryView;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::InteractionRef;
use semio_plugin::InteractiveJobClassification;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MergeMode;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::ToolExecutionContract;
use semio_plugin::ToolFactoryKey;
use semio_plugin::ToolJobFactory;
use semio_plugin::ToolJobFactoryError;
use semio_framework_2d_compute::EngineHandles;

pub use semio_s_artifact_architect_program_snapshot::editor::architect::editor_vocabulary;
pub use editor_vocabulary::*;

//#region 🔧️Behavior
pub use semio_s_artifact_architect_program_panels::editor::architect::behavior;
pub use behavior::*;
//#endregion 🔧️Behavior

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ B1: `ArchitectPlayApp::Command` — the sole typed dispatch surface, one row per action declared
    /// on `create_architect_app`'s `AppBuilder`. Row order IS the binary variant ordinal: appending is
    /// safe, reordering is a wire-format break. Each row's first literal is the camelCase manifest action
    /// id (`command_id()`); the second is the kebab `#[dsl(key)]` wire keyword the codec uses — both are
    /// copied verbatim off the pre-migration `ArchitectCommand` enum, never derived from one another.
    ///
    /// JSON blob arguments (patches, CSV, DSL payloads, and node-graph edit lists) stay
    /// `String`-typed and are parsed inside each handler. The shared `Viewport2d` record has its own
    /// `dsl::DslField` binding and therefore crosses this boundary as a nested typed value.
    pub enum ArchitectCommand for ProgramSnapshot, ProgramMutation, ArchitectConfig, ArchitectConfigMutation {
        "selectRegister" as "select-register" => select_register::SelectRegister,
        "addRegisterItem" as "add-register-item" => add_register_item::AddRegisterItem,
        "removeRegisterItem" as "remove-register-item" => remove_register_item::RemoveRegisterItem,
        "patchRegisterItem" as "patch-register-item" => patch_register_item::PatchRegisterItem,
        "setAdjacencyField" as "set-adjacency-field" => set_adjacency_field::SetAdjacencyField,
        "applyTemplate" as "apply-template" => apply::ApplyTemplate,
        "addElement" as "add-element" => add_element::AddElement,
        "removeElement" as "remove-element" => remove_element::RemoveElement,
        "runValidation" as "run-validation" => run_validation::RunValidation,
        "runAnalysis" as "run-analysis" => run_analysis::RunAnalysis,
        "runReport" as "run-report" => run_report::RunReport,
        "exportProgram" as "export-program" => export_program::ExportProgram,
        "importProgramRequest" as "import-program-request" => import_program_request::ImportProgramRequest,
        "importProgram" as "import-program" => import_program::ImportProgram,
        "nodeGraphEdit" as "node-graph-edit" => node_graph_edit::NodeGraphEdit,
        "nodeGraphViewport" as "node-graph-viewport" => node_graph_viewport::NodeGraphViewport,
        "setAdjacencyKind" as "set-adjacency-kind" => set_adjacency_kind::SetAdjacencyKind,
        "search" as "search" => query::Search,
        "setAdjacencyFilter" as "set-adjacency-filter" => set_adjacency_filter::SetAdjacencyFilter,
        "setActiveExample" as "set-active-example" => set_active_example::SetActiveExample,
        "removeStep" as "remove-step" => remove_step::RemoveStep,
        "renameStep" as "rename-step" => rename_step::RenameStep,
        "addStep" as "add-step" => add_step::AddStep,
    }
}
//#endregion 🔖️Commands

//#region 🧵️RetainedWindowCommands
/// 🧵️ The document verbs that reach the shell. `validate_ui_dispatch_classification` admits ONLY
/// `Migrated`, so every id here has to carry the full retained catalogue — a `TOOL_IDS` row, a
/// `PUBLICATION_CONTRACTS` row naming exactly the lane its handler emits (`Artifact`, since each of
/// these returns `Emit::mutations`), an extent arm and a `bounded_first_step_tool_proofs!` `tools:`
/// entry — or the guest fails its own `interactive-job.catalog-incomplete` boot check instead.
pub(crate) const ARCHITECT_DOCUMENT_TOOL_IDS: &[&str] =
    &["addElement", "removeElement", "addRegisterItem", "removeRegisterItem", "patchRegisterItem", "applyTemplate", "setAdjacencyKind", "setAdjacencyField", "nodeGraphEdit", "setActiveExample", "removeStep", "renameStep", "addStep"];
pub(crate) const ARCHITECT_RETAINED_TOOL_IDS: &[&str] = &[
    "selectRegister",
    "setAdjacencyFilter",
    "nodeGraphViewport",
    "addElement",
    "removeElement",
    "addRegisterItem",
    "removeRegisterItem",
    "patchRegisterItem",
    "applyTemplate",
    "setAdjacencyKind",
    "setAdjacencyField",
    "nodeGraphEdit",
    "setActiveExample",
    "removeStep",
    "renameStep",
    "addStep",
];
const ARCHITECT_WINDOW_PAYLOAD_SCHEMA: &str = "architect.program.window-command.v1";
const ARCHITECT_WINDOW_RAW_BYTES: usize = 4_096;

fn architect_window_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(ARCHITECT_WINDOW_RAW_BYTES, 32, 1, 4_096, 7_500)
}

fn architect_window_extent(command: &ArchitectCommand, _snapshot: &ProgramSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    match command {
        ArchitectCommand::SelectRegister(payload) if payload.register_id.len() <= 256 => Some(1),
        ArchitectCommand::SetAdjacencyFilter(payload) if payload.kind.as_ref().is_none_or(|kind| kind.len() <= 256) => Some(1),
        ArchitectCommand::NodeGraphViewport(payload) if payload.viewport.validate().is_ok() => Some(1),
        _ => None,
    }
}

/// 🧵️ One-shot extent for the document verbs — each is a single bounded edit, so the retained job
/// is always exactly one step. `nodeGraphEdit`'s operation payload is the only unbounded input, and
/// it is capped at the same raw-wire budget the factory admits.
fn architect_document_extent(command: &ArchitectCommand, _snapshot: &ProgramSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    match command {
        ArchitectCommand::AddElement(_)
        | ArchitectCommand::RemoveElement(_)
        | ArchitectCommand::AddRegisterItem(_)
        | ArchitectCommand::RemoveRegisterItem(_)
        | ArchitectCommand::PatchRegisterItem(_)
        | ArchitectCommand::ApplyTemplate(_)
        | ArchitectCommand::SetAdjacencyKind(_)
        | ArchitectCommand::SetAdjacencyField(_)
        | ArchitectCommand::AddStep(_) => Some(1),
        ArchitectCommand::RemoveStep(payload) if payload.step_id.len() <= 256 => Some(1),
        ArchitectCommand::RenameStep(payload) if payload.step_id.len() <= 256 && payload.title.len() <= 1_024 => Some(1),
        ArchitectCommand::SetActiveExample(payload) if payload.example_id.len() <= 256 => Some(1),
        ArchitectCommand::NodeGraphEdit(payload) if payload.operations_json.len() <= ARCHITECT_WINDOW_RAW_BYTES => Some(1),
        _ => None,
    }
}

/// 🧵️ One-shot reducer for the document verbs — the retained-tool shape of the very dispatch the
/// app already performs in `handle`, so the bounded job and the batch path stay the same code. The
/// invoking window's configuration names the register the Register window verbs act on.
#[expect(clippy::too_many_arguments, reason = "Implements the framework retained command reducer callback signature.")]
fn architect_document_reduce(
    command: &ArchitectCommand,
    snapshot: &ProgramSnapshot,
    config: &ArchitectConfig,
    history: &HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&ArtifactOwnedToolJobContext<EditorApp<ArchitectPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<ProgramMutation, ArchitectConfigMutation, NoDraftMutation>, Fault> {
    let doc = ArtifactView::with_operation(snapshot, history, operation.clone());
    let cfg = ConfigView { snapshot: config, window: context.and_then(|context| context.window_config.as_ref()) };
    match command {
        ArchitectCommand::AddStep(payload) => add_step::handle_with_view(payload, &doc, &cfg, context.and_then(|context| context.view_state.as_deref())),
        _ => command.dispatch(&doc, &cfg),
    }
}

/// 🎯️ The attached window of `kind` that a verb sent from another window or a panel addresses (the focused one, else the first); `None` keeps the calling window.
fn architect_remote_window<'a>(view: &'a semio_plugin::ViewModel, kind: &str) -> Option<&'a str> {
    let of_kind = |id: &str| view.window_instances.iter().any(|window| window.id == id && window.window_kind_id == kind);
    if view.window_id.as_deref().is_some_and(of_kind) {
        return None;
    }
    view.focused_window_id.as_deref().filter(|id| of_kind(id)).or_else(|| view.window_instances.iter().find(|window| window.window_kind_id == kind).map(|window| window.id.as_str()))
}

/// 🪟️ Runs `emit` on the view projected onto the window [`architect_remote_window`] names. The projection only borrows the maps of the view, because an owned copy may not be dropped.
fn architect_with_addressed_view<R>(view: &semio_plugin::ViewModel, kind: &str, emit: impl FnOnce(&semio_plugin::ViewModel) -> R) -> R {
    match architect_remote_window(view, kind).and_then(|id| view.scope_window_instance(id)) {
        Some(addressed) => emit(&addressed),
        None => emit(view),
    }
}

fn architect_window_emit(command: &ArchitectCommand, view: Option<&semio_plugin::ViewModel>) -> Result<Option<Emit<ProgramMutation, ArchitectConfigMutation, NoDraftMutation>>, Fault> {
    let emit = match command {
        ArchitectCommand::SelectRegister(payload) => {
            let view = view.ok_or_else(|| Fault::from("architect-register-window-context-required"))?;
            let mutation = architect_with_addressed_view(view, register_window::ARCHITECT_WINDOW_REGISTER, |view| register_window::config::addressed(view, payload.register_id.clone()))?;
            Emit { window_config_mutations: vec![mutation], ..Default::default() }
        }
        ArchitectCommand::SetAdjacencyFilter(payload) => {
            let view = view.ok_or_else(|| Fault::from("architect-adjacency-window-context-required"))?;
            let filter = payload.kind.as_deref().and_then(adjacency_kind_from_id);
            Emit { window_config_mutations: vec![adjacency_window::config::addressed(view, filter)?], ..Default::default() }
        }
        ArchitectCommand::NodeGraphViewport(payload) => {
            let view = view.ok_or_else(|| Fault::from("architect-graph-window-context-required"))?;
            Emit { window_config_mutations: vec![graph_window::config::addressed(view, payload.viewport)?], ..Default::default() }
        }
        _ => return Ok(None),
    };
    Ok(Some(emit))
}

#[expect(clippy::too_many_arguments, reason = "Implements the framework retained command reducer callback signature.")]
fn architect_window_reduce(
    command: &ArchitectCommand,
    _snapshot: &ProgramSnapshot,
    _config: &ArchitectConfig,
    _history: &HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&ArtifactOwnedToolJobContext<EditorApp<ArchitectPlayApp>>>,
    _operation: &AppOperationContext,
) -> Result<Emit<ProgramMutation, ArchitectConfigMutation, NoDraftMutation>, Fault> {
    architect_window_emit(command, context.and_then(|context| context.view_state.as_deref()))?.ok_or_else(|| Fault::from("architect-window-command-route-mismatch"))
}

pub(crate) struct ArchitectWindowCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl ArchitectWindowCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: ARCHITECT_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for ArchitectWindowCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<ArchitectPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<ArchitectPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        ARCHITECT_WINDOW_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        architect_window_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: ARCHITECT_WINDOW_RAW_BYTES, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for ArchitectWindowCommandJobFactory {
    type Owner = EditorApp<ArchitectPlayApp>;
    const TOOL_IDS: &'static [&'static str] = ARCHITECT_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = ARCHITECT_PROGRAM_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "selectRegister", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "setAdjacencyFilter", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "nodeGraphViewport", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "addElement", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "removeElement", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "addRegisterItem", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "removeRegisterItem", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "patchRegisterItem", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "applyTemplate", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setAdjacencyKind", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setAdjacencyField", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "nodeGraphEdit", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "removeStep", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "renameStep", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "addStep", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ];
}

struct ArchitectWindowCommandJobFactoryProofs;

impl ArchitectWindowCommandJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<ArchitectPlayApp>,
        owner_file: "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.architect.program@1/*#editor",
        artifact_schema: "architect.program",
        factory: "ArchitectWindowCommandJobFactory",
        factory_type: ArchitectWindowCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(4_096, 32, 1, 4_096, 7_500),
        tools: [
            "selectRegister",
            "setAdjacencyFilter",
            "nodeGraphViewport",
            "addElement",
            "removeElement",
            "addRegisterItem",
            "removeRegisterItem",
            "patchRegisterItem",
            "applyTemplate",
            "setAdjacencyKind",
            "setAdjacencyField",
            "nodeGraphEdit",
            "setActiveExample",
            "removeStep",
            "renameStep",
            "addStep"
        ]
    }
}
//#endregion 🧵️RetainedWindowCommands

//#region 🧵️RetainedExchangeCommands
/// 🧵️ The analysis and exchange verbs. Imports carry a whole CSV or ProgramSnapshot DSL body and exports,
/// analyses and reports publish whole records, so they run on their own factory with the public
/// invocation wire budget instead of the 4 KiB window budget. Every verb here is one bounded step.
pub(crate) const ARCHITECT_EXCHANGE_TOOL_IDS: &[&str] = &["runValidation", "runAnalysis", "runReport", "search", "exportProgram", "importProgramRequest", "importProgram"];
const ARCHITECT_EXCHANGE_PAYLOAD_SCHEMA: &str = "architect.program.exchange-command.v1";
const ARCHITECT_EXCHANGE_RAW_BYTES: usize = ARCHITECT_TABLE_FILE_BYTES;

fn architect_exchange_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(ARCHITECT_EXCHANGE_RAW_BYTES, 32, 1, ARCHITECT_EXCHANGE_RAW_BYTES, 7_500)
}

fn architect_exchange_extent(command: &ArchitectCommand, _snapshot: &ProgramSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    match command {
        ArchitectCommand::RunValidation(_)
        | ArchitectCommand::RunAnalysis(_)
        | ArchitectCommand::RunReport(_)
        | ArchitectCommand::Search(_)
        | ArchitectCommand::ExportProgram(_)
        | ArchitectCommand::ImportProgramRequest(_) => Some(1),
        ArchitectCommand::ImportProgram(payload) if payload.name.len() + payload.payload.len() <= ARCHITECT_EXCHANGE_RAW_BYTES => Some(1),
        _ => None,
    }
}

/// 🧵️ One-shot reducer for the exchange verbs — the same dispatch `handle` performs, with the invoking
/// window handed to `runReport` so it opens the report it authored in that exact window.
#[expect(clippy::too_many_arguments, reason = "Implements the framework retained command reducer callback signature.")]
fn architect_exchange_reduce(
    command: &ArchitectCommand,
    snapshot: &ProgramSnapshot,
    config: &ArchitectConfig,
    history: &HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&ArtifactOwnedToolJobContext<EditorApp<ArchitectPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<ProgramMutation, ArchitectConfigMutation, NoDraftMutation>, Fault> {
    let doc = ArtifactView::with_operation(snapshot, history, operation.clone());
    match command {
        ArchitectCommand::RunReport(payload) => {
            match context.and_then(|context| context.view_state.as_deref()) {
                Some(view) => architect_with_addressed_view(view, report_window::ARCHITECT_WINDOW_REPORT, |view| run_report::handle_with_view(payload, &doc, Some(view))),
                None => run_report::handle_with_view(payload, &doc, None),
            }
        }
        ArchitectCommand::ExportProgram(payload) => export_program::handle_with_view(payload, &doc, context.and_then(|context| context.view_state.as_deref())),
        ArchitectCommand::ImportProgram(payload) => import_program::handle_with_view(payload, &doc, context.and_then(|context| context.view_state.as_deref())),
        _ => command.dispatch(&doc, &ConfigView { snapshot: config, window: None }),
    }
}

pub(crate) struct ArchitectExchangeCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl ArchitectExchangeCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: ARCHITECT_EXCHANGE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for ArchitectExchangeCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<ArchitectPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<ArchitectPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        ARCHITECT_EXCHANGE_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        architect_exchange_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: ARCHITECT_EXCHANGE_RAW_BYTES, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for ArchitectExchangeCommandJobFactory {
    type Owner = EditorApp<ArchitectPlayApp>;
    const TOOL_IDS: &'static [&'static str] = ARCHITECT_EXCHANGE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = ARCHITECT_PROGRAM_SCHEMA;
    /// 📤️ Validation and search publish their result on the Config lane; an analysis stores its record
    /// in the program and its result in the config; a report stores its record and opens it in the
    /// invoking report window; the exports, the file request and the imports hand the host a download
    /// or a file picker, and the file import publishes its mutations as one edit.
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "runValidation", lanes: &[ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "runAnalysis", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "runReport", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "search", lanes: &[ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "exportProgram", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "importProgramRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "importProgram", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ];
}

struct ArchitectExchangeCommandJobFactoryProofs;

impl ArchitectExchangeCommandJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<ArchitectPlayApp>,
        owner_file: "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.architect.program@1/*#editor",
        artifact_schema: "architect.program",
        factory: "ArchitectExchangeCommandJobFactory",
        factory_type: ArchitectExchangeCommandJobFactory,
        contract: architect_exchange_contract(),
        tools: ["runValidation", "runAnalysis", "runReport", "search", "exportProgram", "importProgramRequest", "importProgram"]
    }
}
//#endregion 🧵️RetainedExchangeCommands

//#region 🔖️ArchitectPlayApp
/// 🧪️ B1: unit struct — every former `RefCell<ArchitectPlayRuntime>` field now lives in
/// `crate::editor::architect::config::ArchitectConfig`, written through `ArchitectConfigMutation`s.
#[derive(Default)]
pub struct ArchitectPlayApp;

impl ArtifactEditor for ArchitectPlayApp {
    /// 📏️ A program file arrives as one base64 payload, larger than the framework's default import extent.
    fn import_maximum_bytes(action: &str) -> usize {
        if action == "importProgram" { ARCHITECT_TABLE_FILE_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![crate::examples::demo::source()]
    }
    /// 🧩️ Composes `s.stdio.semio@v1/table` children, so every bundle of this surface opens them through the same roster.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;
    /// 🧬️ The loaded-parent child projection, read straight off the snapshot's own `#[child]` fields.
    /// Without it every live envelope load faults with `editor did not declare a loaded-parent child
    /// projection` before the decoded document can replace the store.
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("architect.child-projection"), error.to_string()))
    }

    type Snapshot = ProgramSnapshot;
    type Mutation = ProgramMutation;
    type Config = ArchitectConfig;
    type ConfigMutation = ArchitectConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = ArchitectPresence;
    type PresenceMutation = ArchitectPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = ArchitectCommand;

    const DIALECT: Dialect = crate::standards::v1::subsets::any::schema::ARCHITECT_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = ARCHITECT_PROGRAM_SCHEMA;

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::standards::v1::subsets::any::schema::snapshot::genesis_program_child_pack(snapshot, slot, child_id)
    
})())
}

    /// 🧊️ A saved document carries its edit history, which only a catalog with the cold replay issuer reopens; the framework default installs none.
    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_framework_value::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant))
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

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(Box::new(
            semio_plugin::PresenceStoreOwnedDisposer::new(std::sync::Arc::new(Self::Presence::default()), |value| value == &Self::Presence::default())
                .expect("default Architect presence is the exact empty terminal"),
        ))
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    /// 🧾️ BOTH factories' proofs, in registration order — `validate_tool_job_rows` matches this
    /// catalogue against the registered factories exactly.
    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        let mut proofs = ArchitectWindowCommandJobFactoryProofs::bounded_first_step_tool_proofs();
        proofs.extend(ArchitectExchangeCommandJobFactoryProofs::bounded_first_step_tool_proofs());
        proofs
    }

    /// 🗃️ The `Artifact` publication lane every document verb above declares is only SUPPORTED when
    /// the app owns a one-item artifact-store preparation factory; without it the guest classifies
    /// each of those tools `unsupported-publication-contract` and refuses the dispatch. The generic
    /// bounded factory is the dag/trinity precedent for an app whose mutations are plain bounded
    /// records (`✏️s/🔌️plugins/🕸️dag/…/✏️editor/🦀️.rs`).
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    /// 🎚️ The `Config` lane validation, analysis and search publish their result on — supported only
    /// when the app owns a one-item config-store preparation factory. The config is one whole record
    /// carrying the last result text, so its bound is the exchange wire budget.
    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(store::snapshot_clone_preparation::config_apply_preparation_factory::<Self::Config, Self::ConfigMutation>())
    }

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(ArchitectWindowCommandJobFactory::new(&controller))?;
        registry.register(ArchitectExchangeCommandJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        let exchange_verb = ARCHITECT_EXCHANGE_TOOL_IDS.contains(&original.tool_id.as_str());
        if !ARCHITECT_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) && !exchange_verb {
            return Ok(false);
        }
        let document_verb = ARCHITECT_DOCUMENT_TOOL_IDS.contains(&original.tool_id.as_str());
        let extent = if exchange_verb {
            architect_exchange_extent
        } else if document_verb {
            architect_document_extent
        } else {
            architect_window_extent
        };
        if Self::command_id(&original.command) != original.tool_id || extent(&original.command, &original.snapshot, &original.interaction_state) != Some(1) {
            return Err(Fault::from("architect-window-command-mismatch-or-capacity").into());
        }
        let reduce = if exchange_verb {
            architect_exchange_reduce
        } else if document_verb {
            architect_document_reduce
        } else {
            architect_window_reduce
        };
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, Self::command_id, if exchange_verb { ARCHITECT_EXCHANGE_RAW_BYTES } else { ARCHITECT_WINDOW_RAW_BYTES }, 1, false, |request| BoundedArtifactCommandWork::new(Self::command_id(&request.command), reduce, extent))
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(crate::editor::architect::config::schema::app_schema_descriptor())
    }

    /// 🎯️ Register selection and reports publish into one window's config, also when a panel or another window asked.
    fn retained_typed_window_config_target<'a>(_verb: &str, command: &'a ArchitectCommand, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        let kind = match command {
            ArchitectCommand::SelectRegister(_) => register_window::ARCHITECT_WINDOW_REGISTER,
            ArchitectCommand::RunReport(_) => report_window::ARCHITECT_WINDOW_REPORT,
            _ => return Ok(None),
        };
        Ok(view.and_then(|view| architect_remote_window(view, kind)).map(|id| (id, kind)))
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<register_window::config::ArchitectRegisterWindowConfigOwner>()?;
        registry.register::<adjacency_window::config::ArchitectAdjacencyWindowConfigOwner>()?;
        registry.register::<graph_window::config::ArchitectGraphWindowConfigOwner>()?;
        registry.register::<report_window::config::ArchitectReportWindowConfigOwner>()
    }

    fn reference_birth()->Option<fn()->Result<ProgramSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(sample_plugin())
    })}

    fn initial_config() -> ArchitectConfig {
        ArchitectConfig::default()
    }

    fn command_id(command: &ArchitectCommand) -> &'static str {
        command.command_id()
    }

    /// 🎯️ Maps host action id + JSON args onto `ArchitectCommand` — React/wgpu still speak the
    /// stringly `{action,args}` wire; this is the typed-command bridge until those call sites send
    /// `OpBinary` bytes directly (mirrors `gis2d`'s `command_from_action`).
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<ArchitectCommand, Fault> {
        if let Some(fault) = original_fault.take() {
            return Err(fault);
        }
        let args = args.as_ref();
        let str_field = |key: &str| args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_str).map(str::to_string);
        let bool_field = |key: &str| args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_bool);
        match action {
            "selectRegister" => Ok(ArchitectCommand::SelectRegister(select_register::SelectRegister { register_id: parse_register_id(args).unwrap_or_default() })),
            "addRegisterItem" => {
                Ok(ArchitectCommand::AddRegisterItem(add_register_item::AddRegisterItem { register_id: parse_register_id(args).unwrap_or_default(), name: str_field("name").unwrap_or_else(|| "New Item".into()), template_id: str_field("templateId") }))
            }
            "removeRegisterItem" => {
                Ok(ArchitectCommand::RemoveRegisterItem(remove_register_item::RemoveRegisterItem { register_id: parse_register_id(args).unwrap_or_default(), entity_id: parse_entity_id_from_args(args, "entityId").map(|id| id.0).unwrap_or_default() }))
            }
            "patchRegisterItem" => Ok(ArchitectCommand::PatchRegisterItem(patch_register_item::PatchRegisterItem {
                register_id: parse_register_id(args).unwrap_or_default(),
                entity_id: parse_entity_id_from_args(args, "entityId").map(|id| id.0).unwrap_or_default(),
                patch_json: args.and_then(|value| value.get("patch")).map_or_else(|| "null".into(), semio_framework_pack_json::to_json_string),
            })),
            "setAdjacencyField" => Ok(ArchitectCommand::SetAdjacencyField(set_adjacency_field::SetAdjacencyField {
                entity_id: parse_entity_id_from_args(args, "entityId").map(|id| id.0).unwrap_or_default(),
                field: str_field("field").unwrap_or_default(),
                value_json: args.and_then(|value| value.get("value")).map_or_else(|| "null".into(), semio_framework_pack_json::to_json_string),
            })),
            "applyTemplate" => Ok(ArchitectCommand::ApplyTemplate(apply::ApplyTemplate { template_id: parse_entity_id_from_args(args, "templateId").map(|id| id.0).unwrap_or_default() })),
            "addElement" => Ok(ArchitectCommand::AddElement(add_element::AddElement { name: str_field("name").unwrap_or_else(|| "New Room".into()) })),
            "removeElement" => Ok(ArchitectCommand::RemoveElement(remove_element::RemoveElement { element_id: str_field("elementId").or_else(|| str_field("id")).unwrap_or_default() })),
            "runValidation" => Ok(ArchitectCommand::RunValidation(run_validation::RunValidation {})),
            "runAnalysis" => Ok(ArchitectCommand::RunAnalysis(run_analysis::RunAnalysis { analysis_kind: str_field("analysisKind").unwrap_or_default() })),
            "runReport" => Ok(ArchitectCommand::RunReport(run_report::RunReport { report_kind: str_field("reportKind").unwrap_or_default() })),
            "exportProgram" => Ok(ArchitectCommand::ExportProgram(export_program::ExportProgram { format: str_field("format").unwrap_or_else(|| "xlsx".into()) })),
            "importProgramRequest" => Ok(ArchitectCommand::ImportProgramRequest(import_program_request::ImportProgramRequest {})),
            "importProgram" => Ok(ArchitectCommand::ImportProgram(import_program::ImportProgram { name: str_field("name").or_else(|| str_field("filename")).unwrap_or_default(), payload: str_field("payload").or_else(|| str_field("contents")).unwrap_or_default() })),
            "nodeGraphEdit" => {
                let args = args.ok_or_else(|| Fault::from("nodeGraphEdit needs its operation rows"))?;
                semio_framework_tool_machine::node_graph_edit_rows(args).map_err(Fault::from)?;
                Ok(ArchitectCommand::NodeGraphEdit(node_graph_edit::NodeGraphEdit { operations_json: semio_framework_pack_json::to_json_string(args.get("operations").expect("the row decoder requires operations")) }))
            },
            "nodeGraphViewport" => {
                let viewport = match args.and_then(|value| value.get("viewport")).cloned() {
                    Some(value) => <semio_os_kernel::Viewport2d as semio_framework_value::FromValue>::from_value(value).map_err(|error| Fault::from(format!("invalid nodeGraphViewport viewport: {error}")))?,
                    None => graph_window::config::ArchitectGraphWindowConfig::default().viewport,
                };
                Ok(ArchitectCommand::NodeGraphViewport(node_graph_viewport::NodeGraphViewport { viewport }))
            }
            "setAdjacencyKind" => Ok(ArchitectCommand::SetAdjacencyKind(set_adjacency_kind::SetAdjacencyKind {
                element_a_id: parse_entity_id(args, "elementAId").map(|id| id.0).unwrap_or_default(),
                element_b_id: parse_entity_id(args, "elementBId").map(|id| id.0).unwrap_or_default(),
                kind: str_field("kind"),
                cycle: bool_field("cycle").unwrap_or(false),
            })),
            "search" => Ok(ArchitectCommand::Search(query::Search { query: str_field("query").unwrap_or_default() })),
            "setAdjacencyFilter" => Ok(ArchitectCommand::SetAdjacencyFilter(set_adjacency_filter::SetAdjacencyFilter { kind: str_field("kind") })),
            "removeStep" => Ok(ArchitectCommand::RemoveStep(remove_step::RemoveStep { step_id: str_field("stepId").unwrap_or_default() })),
            "renameStep" => Ok(ArchitectCommand::RenameStep(rename_step::RenameStep { step_id: str_field("stepId").unwrap_or_default(), title: str_field("title").unwrap_or_default() })),
            "addStep" => Ok(ArchitectCommand::AddStep(add_step::AddStep {})),
            "setActiveExample" => Ok(ArchitectCommand::SetActiveExample(set_active_example::SetActiveExample {
                example_id: str_field("exampleId").or_else(|| str_field("example_id")).or_else(|| str_field("id")).or_else(|| str_field("value")).unwrap_or_else(|| crate::examples::demo::ID.into()),
            })),
            other => Err(Fault::from(format!("architect: unhandled action id {other}"))),
        }
    }

    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: no `ArchitectCommand` row reads
    /// the "program" domain's selection — the document panel's own tree click (its sole real pick
    /// surface) is intercepted by the framework's injected `interactionSelect` before it ever
    /// reaches `handle` (see `dispatch_action`'s reserved-verb interception), and every remaining
    /// command derives its ids from explicit args, not the live selection (mirrors `note`'s
    /// `app_commands!`-dispatched leaves that never needed `InteractionView` either).
    fn handle(
        command: &ArchitectCommand,
        doc: &ArtifactView<'_, ProgramSnapshot>,
        cfg: &ConfigView<'_, ArchitectConfig>,
        _interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<ProgramMutation, ArchitectConfigMutation, Self::DraftMutation>, Fault> {
        if let Some(emit) = architect_window_emit(command, view_state)? {
            return Ok(emit);
        }
        match command {
            ArchitectCommand::RunReport(payload) => {
                match view_state {
                    Some(view) => architect_with_addressed_view(view, report_window::ARCHITECT_WINDOW_REPORT, |view| run_report::handle_with_view(payload, doc, Some(view))),
                    None => run_report::handle_with_view(payload, doc, None),
                }
            }
            ArchitectCommand::AddStep(payload) => add_step::handle_with_view(payload, doc, cfg, view_state),
            ArchitectCommand::ExportProgram(payload) => export_program::handle_with_view(payload, doc, view_state),
            ArchitectCommand::ImportProgram(payload) => import_program::handle_with_view(payload, doc, view_state),
            _ => command.dispatch(doc, cfg),
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, ProgramSnapshot>, cfg: &ConfigView<'_, ArchitectConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let program = doc.snapshot;
        match body_key {
            adjacency_window::ARCHITECT_BODY_ADJACENCY => adjacency_window::render(program, &adjacency_window::config::current(cfg), &semio_plugin::TreeWindows::for_body(view_state, adjacency_window::ARCHITECT_BODY_ADJACENCY)),
            graph_window::ARCHITECT_BODY_GRAPH => graph_window::render(program, &graph_window::config::current(cfg), view_state.locale),
            register_window::ARCHITECT_BODY_REGISTER => register_window::render(program, &register_window::config::current(cfg), view_state.locale),
            report_window::ARCHITECT_BODY_REPORT => report_window::render(program, &report_window::config::current(cfg), view_state, &semio_plugin::TreeWindows::for_body(view_state, report_window::ARCHITECT_BODY_REPORT)),
            trace_window::ARCHITECT_BODY_TRACE => trace_window::render(program, &semio_plugin::TreeWindows::for_body(view_state, trace_window::ARCHITECT_BODY_TRACE), view_state.locale),
            document_panel::ARCHITECT_BODY_ARTIFACT => document_panel::render(program, &semio_plugin::TreeWindows::for_body(view_state, document_panel::ARCHITECT_BODY_ARTIFACT), view_state.locale),
            catalogue_panel::ARCHITECT_BODY_CATALOGUE => catalogue_panel::render(&semio_plugin::TreeWindows::for_body(view_state, catalogue_panel::ARCHITECT_BODY_CATALOGUE), view_state.locale),
            inspection_panel::ARCHITECT_BODY_INSPECTION => inspection_panel::render(program),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| ui_capacity_error()),
        }
        .map(semio_plugin::built_to_component_tree)
    }
}
//#endregion 🔖️ArchitectPlayApp

//#region 🔖️Manifest
/// 🏷️ How one export format reads in the format picker.
fn export_format_label(format: &str) -> LocalizedLabel {
    match format {
        "csv" => LocalizedLabel::native("CSV register sheet", "CSV-Registertabelle"),
        "tsv" => LocalizedLabel::native("TSV register sheet", "TSV-Registertabelle"),
        "xlsx" => LocalizedLabel::native("Excel workbook", "Excel-Arbeitsmappe"),
        "json" => LocalizedLabel::native("JSON program", "JSON-Programm"),
        "zip" => LocalizedLabel::native("ZIP of tables", "ZIP mit Tabellen"),
        _ => LocalizedLabel::native("Architect text", "Architect-Text"),
    }
}

pub fn create_architect_app() -> semio_plugin::AppDefinition {
    Editor::builder(crate::standards::v1::subsets::any::schema::ARCHITECT_DIALECT)
            .document(["semio", "architect"])
            .artifact_kind(crate::standards::v1::subsets::any::schema::artifact_kind())
            .icon_id("architect")
            .mode_def(edit_mode::definition())
            .mode_def(review_mode::definition())
            .mode_def(report_mode::definition())
            .default_mode_id(edit_mode::ARCHITECT_MODE_EDIT)
            .window_kind_def(adjacency_window::definition())
            .window_kind_def(graph_window::definition())
            .window_kind_def(register_window::definition())
            .window_kind_def(report_window::definition())
            .window_kind_def(trace_window::definition())
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(catalogue_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .app_command("setAdjacencyKind", LocalizedLabel::native("Set Adjacency Kind", "Adjazenzart festlegen"), "document", ActionKind::Mutation)
            .app_command("addRegisterItem", LocalizedLabel::native("Add Register Item", "Registereintrag hinzufügen"), "document", ActionKind::Mutation)
            .app_command("removeRegisterItem", LocalizedLabel::native("Remove Register Item", "Registereintrag entfernen"), "document", ActionKind::Mutation)
            .action_destructive("removeRegisterItem")
            .app_command("patchRegisterItem", LocalizedLabel::native("Patch Register Item", "Registereintrag patchen"), "document", ActionKind::Mutation)
            .app_command("importProgram", LocalizedLabel::native("Import Program", "Programm importieren"), "document", ActionKind::Mutation)
            .app_command("applyTemplate", LocalizedLabel::native("Apply Template", "Vorlage anwenden"), "document", ActionKind::Mutation)
            .mutation("nodeGraphEdit", LocalizedLabel::native("Node Graph Edit", "Knotengraph bearbeiten"))
            .action_with(ActionDefinition::new("nodeGraphViewport", LocalizedLabel::native("Node Graph Viewport", "Knotengraph-Ansicht"), ActionKind::View, "camera"))
            .view_action("selectRegister", LocalizedLabel::native("Select Register", "Register wählen"))
            .app_command("addElement", LocalizedLabel::native("Add Element", "Element hinzufügen"), "document", ActionKind::Mutation)
            .app_command("removeElement", LocalizedLabel::native("Remove Element", "Element entfernen"), "document", ActionKind::Mutation)
            .action_destructive("removeElement")
            .app_command("setAdjacencyField", LocalizedLabel::native("Set Adjacency Field", "Adjazenzfeld setzen"), "document", ActionKind::Mutation)
            .app_command("runValidation", LocalizedLabel::native("Run Validation", "Validierung ausführen"), "document", ActionKind::View)
            .app_command("runAnalysis", LocalizedLabel::native("Run Analysis", "Analyse ausführen"), "document", ActionKind::Mutation)
            .mutation("runReport", LocalizedLabel::native("Run Report", "Bericht erzeugen"))
            .command(CommandDefinition::new("search", LocalizedLabel::native("Search", "Suchen"), "document", "search", ActionKind::View))
            .command(CommandDefinition::new("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document", "panel-left", ActionKind::Mutation))
            .action_destructive("setActiveExample")
            .command(CommandDefinition::new("exportProgram", LocalizedLabel::native("Export Program", "Programm exportieren"), "transfer", "download", ActionKind::Shell))
            .command(CommandDefinition::new("importProgramRequest", LocalizedLabel::native("Import Program File", "Programmdatei importieren"), "transfer", "upload", ActionKind::Shell))
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("setAdjacencyFilter", LocalizedLabel::native("Set Adjacency Filter", "Adjazenzfilter setzen"), ActionKind::View) })
            .action_interactive_job("addElement", InteractiveJobClassification::Migrated)
            .action_interactive_job("addStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeStep", InteractiveJobClassification::Migrated)
            .action_destructive("removeStep")
            .action_interactive_job("renameStep", InteractiveJobClassification::Migrated)
            .action_interactive_job("addRegisterItem", InteractiveJobClassification::Migrated)
            .action_interactive_job("applyTemplate", InteractiveJobClassification::Migrated)
            .action_interactive_job("exportProgram", InteractiveJobClassification::Migrated)
            .action_destructive("exportProgram")
            .action_interactive_job("importProgram", InteractiveJobClassification::Migrated)
            .action_destructive("importProgram")
            .action_interactive_job("importProgramRequest", InteractiveJobClassification::Migrated)
            .action_interactive_job("nodeGraphEdit", InteractiveJobClassification::Migrated)
            .action_interactive_job("nodeGraphViewport", InteractiveJobClassification::Migrated)
            .action_interactive_job("patchRegisterItem", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeElement", InteractiveJobClassification::Migrated)
            .action_interactive_job("removeRegisterItem", InteractiveJobClassification::Migrated)
            .action_interactive_job("runAnalysis", InteractiveJobClassification::Migrated)
            .action_interactive_job("runReport", InteractiveJobClassification::Migrated)
            .action_interactive_job("runValidation", InteractiveJobClassification::Migrated)
            .action_interactive_job("search", InteractiveJobClassification::Migrated)
            .action_interactive_job("selectRegister", InteractiveJobClassification::Migrated)
            .action_interactive_job("setAdjacencyField", InteractiveJobClassification::Migrated)
            .action_interactive_job("setAdjacencyFilter", InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
            .action_interactive_job("setAdjacencyKind", InteractiveJobClassification::Migrated)
            .action_args("selectRegister", vec![ActionArgDef::select("registerId", LocalizedLabel::native("Register", "Register"), REGISTER_IDS.iter().map(|register| ActionArgOption::new(*register, LocalizedLabel::data(*register))).collect())])
            .command_args(
                "addRegisterItem",
                vec![
                    ActionArgDef::select("registerId", LocalizedLabel::native("Register", "Register"), REGISTER_IDS.iter().map(|register| ActionArgOption::new(*register, LocalizedLabel::data(*register))).collect()),
                    ActionArgDef::text("name", LocalizedLabel::native("Name", "Name")),
                    ActionArgDef::text("templateId", LocalizedLabel::native("Template Id", "Vorlagen-ID")),
                ],
            )
            .command_args(
                "removeRegisterItem",
                vec![
                    ActionArgDef::select("registerId", LocalizedLabel::native("Register", "Register"), REGISTER_IDS.iter().map(|register| ActionArgOption::new(*register, LocalizedLabel::data(*register))).collect()),
                    ActionArgDef::text("entityId", LocalizedLabel::native("Entity Id", "Entitäts-ID")),
                ],
            )
            .command_args(
                "patchRegisterItem",
                vec![
                    ActionArgDef::select("registerId", LocalizedLabel::native("Register", "Register"), REGISTER_IDS.iter().map(|register| ActionArgOption::new(*register, LocalizedLabel::data(*register))).collect()),
                    ActionArgDef::text("entityId", LocalizedLabel::native("Entity Id", "Entitäts-ID")),
                    ActionArgDef::text("patch", LocalizedLabel::native("Patch JSON", "Patch-JSON")),
                ],
            )
            .command_args("applyTemplate", vec![ActionArgDef::text("templateId", LocalizedLabel::native("Template Id", "Vorlagen-ID"))])
            .command_args("removeElement", vec![ActionArgDef::text("elementId", LocalizedLabel::native("Element Id", "Element-ID"))])
            .command_args("addElement", vec![ActionArgDef::text("name", LocalizedLabel::native("Name", "Name"))])
            .command_args(
                "setAdjacencyField",
                vec![
                    ActionArgDef::text("entityId", LocalizedLabel::native("Adjacency Id", "Adjazenz-ID")),
                    ActionArgDef::text("field", LocalizedLabel::native("Field", "Feld")),
                    ActionArgDef::json_text("value", LocalizedLabel::native("Value JSON", "Wert-JSON")),
                ],
            )
            .command_args(
                "setAdjacencyKind",
                vec![
                    ActionArgDef::text("elementAId", LocalizedLabel::native("First Element Id", "Erste Element-ID")),
                    ActionArgDef::text("elementBId", LocalizedLabel::native("Second Element Id", "Zweite Element-ID")),
                    ActionArgDef::toggle("cycle", LocalizedLabel::native("Cycle Kind", "Art weiterschalten")),
                    ActionArgDef::select(
                    "kind",
                    LocalizedLabel::native("Kind", "Art"),
                    vec![
                        ActionArgOption::new("required", LocalizedLabel::native("Required", "Erforderlich")),
                        ActionArgOption::new("preferred", LocalizedLabel::native("Preferred", "Bevorzugt")),
                        ActionArgOption::new("optional", LocalizedLabel::native("Optional", "Optional")),
                        ActionArgOption::new("prohibited", LocalizedLabel::native("Prohibited", "Verboten")),
                    ],
                ),
                ],
            )
            .command_args("runAnalysis", vec![ActionArgDef::select("analysisKind", LocalizedLabel::native("Analysis", "Analyse"), analysis_kind_picker_options()).required()])
            .action_args("runReport", vec![ActionArgDef::select("reportKind", LocalizedLabel::native("Report", "Bericht"), report_kind_picker_options()).required()])
            .command_args("search", vec![ActionArgDef::text("query", LocalizedLabel::native("Query", "Suchanfrage"))])
            .command_args("setActiveExample", vec![ActionArgDef::select("exampleId", LocalizedLabel::native("Example", "Beispiel"), vec![ActionArgOption::new(crate::examples::demo::ID, crate::examples::demo::label())])])
            .command_args("importProgram", ActionArgDef::file_drop(&ARCHITECT_IMPORT_EXTENSIONS, ARCHITECT_TABLE_FILE_RAW_BYTES))
            .command_args("exportProgram", vec![ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), ARCHITECT_EXPORT_FORMATS.iter().map(|format| ActionArgOption::new(*format, export_format_label(format))).collect()).required()])
            .interaction(InteractionDefinition {
                id: ARCHITECT_INTERACTION_PROGRAM.into(),
                label: LocalizedLabel::native("Program", "Programm"),
                granularities: vec![GranularityDefinition { id: ARCHITECT_INTERACTION_GRANULARITY_ENTITY.into(), label: LocalizedLabel::native("Entity", "Entität"), icon_id: "circle".into() }],
                hierarchy: HierarchyProvider::Flat,
                hover: HoverSpec::default(),
                selection: SelectionSpec { modes: vec![SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace], transitive: false, broadcast: true },
            })
            .window_kind_interactions(graph_window::ARCHITECT_WINDOW_GRAPH, vec![InteractionRef::new(ARCHITECT_INTERACTION_PROGRAM)])
            .default_layout(edit_mode::layout())
            .action_describe("setAdjacencyKind", LocalizedLabel::native("Sets how two program elements must relate (required, preferred, optional or prohibited); without a kind it cycles to the next one, and cycling past prohibited removes the adjacency.", "Legt fest, wie zwei Programmelemente zueinander stehen (erforderlich, bevorzugt, optional oder verboten); ohne Art wird zur nächsten gewechselt, nach verboten entfällt die Adjazenz."))
            .action_describe("addRegisterItem", LocalizedLabel::native("Adds a new row with the given name to one register of the program (such as users, activities or elements), or applies the named template instead.", "Fügt einem Register des Programms (etwa Nutzer, Aktivitäten oder Elemente) eine neue Zeile mit dem angegebenen Namen hinzu oder wendet stattdessen die genannte Vorlage an."))
            .action_describe("removeRegisterItem", LocalizedLabel::native("Deletes one row by id from a register of the program; its data is gone unless the edit is undone.", "Löscht eine Zeile anhand ihrer Id aus einem Register des Programms; ihre Daten sind fort, sofern die Änderung nicht rückgängig gemacht wird."))
            .action_describe("patchRegisterItem", LocalizedLabel::native("Merges the fields of a JSON patch into one row of a register, leaving fields the patch does not name unchanged.", "Übernimmt die Felder eines JSON-Patches in eine Registerzeile; nicht genannte Felder bleiben unverändert."))
            .action_describe("importProgram", LocalizedLabel::native("Merges a csv, tsv, xlsx, json, zip or .architect file into the program by id as one undoable edit and reports every skipped row.", "Führt eine csv-, tsv-, xlsx-, json-, zip- oder .architect-Datei anhand der Kennungen als eine rückgängig machbare Änderung in das Programm ein und meldet jede übersprungene Zeile."))
            .action_describe("applyTemplate", LocalizedLabel::native("Applies one of the program's sector or project templates by id, adding the rows the template defines to the registers.", "Wendet eine Branchen- oder Projektvorlage des Programms anhand ihrer Id an und fügt die von ihr definierten Zeilen den Registern hinzu."))
            .action_describe("selectRegister", LocalizedLabel::native("Shows the given register (for example stakeholders, users or activities) in the register window; only that window's view changes.", "Zeigt das angegebene Register (etwa Beteiligte, Nutzer oder Aktivitäten) im Registerfenster an; nur die Ansicht dieses Fensters ändert sich."))
            .action_describe("addElement", LocalizedLabel::native("Adds a new room-like program element with the given name to the program's elements register.", "Fügt dem Elementregister des Programms ein neues raumartiges Programmelement mit dem angegebenen Namen hinzu."))
            .action_describe("removeElement", LocalizedLabel::native("Deletes one program element by id together with every adjacency that touches it; an unknown id is refused.", "Löscht ein Programmelement anhand seiner Id samt aller Adjazenzen, die es berühren."))
            .action_describe("setAdjacencyField", LocalizedLabel::native("Sets one named field of one adjacency row to a JSON value, for example its rationale or strength.", "Setzt ein benanntes Feld einer Adjazenzzeile auf einen JSON-Wert, etwa ihre Begründung oder Stärke."))
            .action_describe("runValidation", LocalizedLabel::native("Checks the whole program against its validation rules and lists the issues in the review view; the program itself is not changed.", "Prüft das gesamte Programm gegen seine Validierungsregeln und listet die Befunde in der Prüfansicht; das Programm selbst ändert sich nicht."))
            .action_describe("runAnalysis", LocalizedLabel::native("Runs one program analysis (such as gap, conflict, capacity, cost or risk) and stores its result as a new analysis record in the program.", "Führt eine Programmanalyse aus (etwa Lücken, Konflikte, Kapazität, Kosten oder Risiko) und speichert ihr Ergebnis als neuen Analyseeintrag im Programm."))
            .action_describe("runReport", LocalizedLabel::native("Builds one report (such as executive summary, requirements matrix or adjacency matrix) from the current program, stores it as a report record and opens it in the report window.", "Erstellt einen Bericht (etwa Management-Zusammenfassung, Anforderungsmatrix oder Adjazenzmatrix) aus dem aktuellen Programm, speichert ihn als Berichtseintrag und öffnet ihn im Berichtsfenster."))
            .action_describe("search", LocalizedLabel::native("Searches every register of the program for a keyword, selects the best matches and remembers the query in the search history.", "Durchsucht alle Register des Programms nach einem Stichwort, wählt die besten Treffer aus und merkt sich die Anfrage im Suchverlauf."))
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole program with one of the plugin's bundled example programs, by example id.", "Ersetzt das gesamte Programm durch eines der mitgelieferten Beispielprogramme, anhand der Beispiel-Id."))
            .action_describe("exportProgram", LocalizedLabel::native("Downloads the program as csv or tsv register sheet, xlsx, json, zip or .architect text and reports what the format cannot hold.", "Lädt das Programm als csv- oder tsv-Registertabelle, xlsx, json, zip oder .architect-Text herunter und meldet, was das Format nicht aufnehmen kann."))
            .action_describe("importProgramRequest", LocalizedLabel::native("Asks the user to pick a program file and then imports it with Import Program.", "Lässt den Nutzer eine Programmdatei wählen und importiert sie dann mit Programm importieren."))
            .action_describe("removeStep", LocalizedLabel::native("Deletes one row of the register shown in the calling Register window; a program element takes its adjacencies with it.", "Löscht eine Zeile des Registers, das im aufrufenden Registerfenster angezeigt wird; ein Programmelement nimmt seine Adjazenzen mit."))
            .action_describe("renameStep", LocalizedLabel::native("Renames one row of the register shown in the calling Register window.", "Benennt eine Zeile des Registers um, das im aufrufenden Registerfenster angezeigt wird."))
            .action_describe("addStep", LocalizedLabel::native("Adds a new entry to the register shown in the calling Register window.", "Fügt dem Register, das im aufrufenden Registerfenster angezeigt wird, einen neuen Eintrag hinzu."))
            .action_audience("removeStep", semio_plugin::CapabilityAudience::Input)
            .action_audience("renameStep", semio_plugin::CapabilityAudience::Input)
            .action_audience("addStep", semio_plugin::CapabilityAudience::Input)
            .action_audience("nodeGraphEdit", semio_plugin::CapabilityAudience::Input)
            .action_audience("nodeGraphViewport", semio_plugin::CapabilityAudience::Chrome)
            .action_audience("selectRegister", semio_plugin::CapabilityAudience::Chrome)
            .action_destructive("importProgram")
            .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️UnitTests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub(crate) mod unit_tests;

#[cfg(test)]
#[path = "🧪️tests/⚖️declared-verbs/🦀️.rs"]
mod declared_verb_laws;

#[cfg(test)]
#[path = "🧪️tests/🔬️window-ownership/🦀️.rs"]
mod window_ownership_tests;
//#endregion 🧪️UnitTests

//#region 🪢️TaxonomyMounts


//#endregion 🪢️TaxonomyMounts
