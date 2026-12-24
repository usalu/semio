//! 🧵️ Rewriting retained commands: the tool ids and limits, the one bounded work of every document and preview verb, its job
//! factory and the document tool job builder.

use super::*;
use crate::editor::rewriting::commands;
use crate::editor::rewriting::commands::graph_files::{REWRITING_GRAPH_FILE_BYTES, REWRITING_GRAPH_FILE_NAME_BYTES};
use crate::editor::rewriting::preview::owner::RewritingInstanceOwner;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};

//#region 🧵️RetainedDocumentCommands
/// 🧾️ Every verb that edits the document or moves through the preview, as bounded first-step tools.
pub const REWRITING_DOCUMENT_TOOL_IDS: &[&str] = &["resetRule", "setActiveExample", "reorganize", "patchNodes", "nodeGraphEdit", "addWorkingNode", "addRuleNode", "addConnectedNode", "connectSelected", "setRole", "deleteRuleElements", "renameVariable", "changeKind", "toggleDirected", "toggleEnsure", "addPort", "removePort", "setAssignment", "removeAssignment", "setCondition", "setStrategy", "setParameter", "addParameter", "removeParameter", "ruleFromSelection", "selectMatch", "scrubStep", "cancelPreview", "restartPreview", "applyRewrite", "exportGraph", "importGraphRequest"];

/// 📥️ The verb whose payload is a whole file, run by its own factory under a larger wire ceiling.
pub const REWRITING_IMPORT_TOOL_IDS: &[&str] = &["importGraph"];

/// 📏️ The wire ceiling of `importGraph`: the file payload, its name and the framing.
pub const REWRITING_IMPORT_RAW_BYTES: usize = REWRITING_GRAPH_FILE_BYTES + REWRITING_DOCUMENT_RAW_BYTES;

const REWRITING_DOCUMENT_PAYLOAD_SCHEMA: &str = "trinity.rewriting.document-command.v1";

const REWRITING_DOCUMENT_RAW_BYTES: usize = 32_768;

fn rewriting_document_contract() -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::bounded_first_step(REWRITING_DOCUMENT_RAW_BYTES, 64, 1, 262_144, 7_500)
}

pub(super) fn rewriting_import_contract() -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::bounded_first_step(REWRITING_IMPORT_RAW_BYTES, 64, 1, 262_144, 7_500)
}

/// 📏️ The wire ceiling one command is admitted under.
pub(super) fn rewriting_command_maximum_raw_bytes(command: &TrinityRewritingCommand) -> usize {
    match command {
        TrinityRewritingCommand::ImportGraph { .. } => REWRITING_IMPORT_RAW_BYTES,
        _ => REWRITING_DOCUMENT_RAW_BYTES,
    }
}

fn rewriting_document_extent(command: &TrinityRewritingCommand, _snapshot: &RewritingSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    if let TrinityRewritingCommand::ImportGraph { name, payload } = command {
        return (name.len() <= REWRITING_GRAPH_FILE_NAME_BYTES && payload.len() <= REWRITING_GRAPH_FILE_BYTES).then_some(1);
    }
    let bytes = <TrinityRewritingCommand as protocol::OpText>::print_op(command).len();
    (bytes <= REWRITING_DOCUMENT_RAW_BYTES).then_some(1)
}

fn selection<'a>(interaction: &'a protocol::InteractionState, domain: &str) -> &'a [String] {
    interaction.selection.get(domain).map_or(&[], |selection| selection.ids.as_slice())
}

/// 🧮️ What a command edits; preview verbs change the instance's preview state and emit nothing, except `applyRewrite`.
pub fn reduce(
    command: &TrinityRewritingCommand,
    state: &RewritingSnapshot,
    interaction: &protocol::InteractionState,
    children: Option<&semio_plugin::app::ChildContentView>,
    owner: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>,
    authoring_seed: &str,
    view: Option<&semio_plugin::ViewModel>,
) -> Result<Emit<RewriteRuleMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    use TrinityRewritingCommand as Command;
    let children = || children.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("trinity.rewriting.child-refused"), "the retained command carries no child view"));
    let instance = || owner.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("trinity.rewriting.child-refused"), "the preview verb carries no instance owner"));
    let rules = selection(interaction, RULE_DOMAIN);
    let graph = selection(interaction, GRAPH_DOMAIN);
    Ok(match command {
        Command::NodeGraphEdit { surface_id, operations_json } => commands::node_graph_edit::node_graph_edit(state, children()?, surface_id, operations_json, authoring_seed)?,
        Command::ResetRule => commands::reset_rule::reset_rule(state),
        Command::SetActiveExample { example_id } => commands::set_active_example::set_active_example(example_id),
        Command::PatchNodes { node_ids, field, value } => commands::patch_nodes::patch_nodes(state, children()?, node_ids, graph, field, value)?,
        Command::Reorganize => commands::reorganize::reorganize(state),
        Command::AddWorkingNode { kind, name, x, y } => commands::add_working_node_command::add_working_node_command(state, children()?, kind.as_deref(), name.as_deref(), *x, *y)?,
        Command::RuleFromSelection { ids } => commands::rule_edits::rule_from_selection(state, children()?, ids, graph)?,
        Command::SelectMatch { .. } | Command::ScrubStep { .. } | Command::CancelPreview | Command::RestartPreview | Command::SetParameter { commit: false, .. } => {
            instance()?.with_mut::<RewritingInstanceOwner, _>(|held| {
                commands::preview_controls::navigate(&mut held.preview, command);
                held.wake();
                Ok(())
            })?;
            Emit::default()
        }
        Command::ApplyRewrite { confirmed } => {
            let children = children()?;
            instance()?.with_mut::<RewritingInstanceOwner, _>(|held| commands::preview_controls::apply(&held.preview, state, children, *confirmed))?
        }
        Command::ExportGraph { format } => commands::graph_files::export_graph(format, state, children()?, view)?,
        Command::ImportGraphRequest => commands::graph_files::import_graph_request(),
        Command::ImportGraph { name, payload } => commands::graph_files::import_graph(name, payload, state, children()?, view)?,
        _ => commands::rule_edits::emit(state, command, rules)?,
    })
}

struct RewritingWork {
    tool_id: &'static str,
    consumed: bool,
}

impl ArtifactCommandWork<EditorApp<TrinityRewritingPlayApp>> for RewritingWork {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &TrinityRewritingCommand, snapshot: &RewritingSnapshot, interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<TrinityRewritingPlayApp>>>) -> Option<usize> {
        rewriting_document_extent(command, snapshot, interaction)
    }

    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<TrinityRewritingPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() })
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn reports_progress(&self) -> bool {
        false
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<TrinityRewritingPlayApp>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<TrinityRewritingPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        self.step_with_instance_owner(input, None, cx)
    }

    fn step_with_instance_owner(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<TrinityRewritingPlayApp>>, owner: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<TrinityRewritingPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        if std::mem::replace(&mut self.consumed, true) {
            return Err(Fault::from("retained-command-bounded-work-repeated").into());
        }
        let children = input.context.map(|context| context.children.as_ref());
        let view = input.context.and_then(|context| context.view_state.as_deref());
        reduce(input.command, input.snapshot, input.interaction, children, owner, &input.operation.authoring_seed, view).map(ArtifactCommandWorkStep::Complete).map_err(Into::into)
    }
}

pub(super) struct RewritingDocumentJobFactory {
    pub(super) keys: Vec<semio_framework::ToolFactoryKey>,
}

impl RewritingDocumentJobFactory {
    pub(super) fn new(controller: &str) -> Self {
        Self { keys: REWRITING_DOCUMENT_TOOL_IDS.iter().map(|tool| semio_framework::ToolFactoryKey::new(controller, *tool)).collect() }
    }
}

impl semio_framework::ToolJobFactory for RewritingDocumentJobFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<EditorApp<TrinityRewritingPlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<EditorApp<TrinityRewritingPlayApp>>;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        REWRITING_DOCUMENT_PAYLOAD_SCHEMA
    }
    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        rewriting_document_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: REWRITING_DOCUMENT_RAW_BYTES, checkpoint_resume: false);
}

const fn lanes(tool: &'static str, lanes: &'static [semio_plugin::ArtifactToolPublicationLane]) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id: tool, lanes }
}

const RULE: &[semio_plugin::ArtifactToolPublicationLane] = &[semio_plugin::ArtifactToolPublicationLane::Artifact];
const CHILD: &[semio_plugin::ArtifactToolPublicationLane] = &[semio_plugin::ArtifactToolPublicationLane::Child];
const BOTH: &[semio_plugin::ArtifactToolPublicationLane] = &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Child];
const HOST: &[semio_plugin::ArtifactToolPublicationLane] = &[semio_plugin::ArtifactToolPublicationLane::HostOnly];

impl semio_plugin::ArtifactOwnedToolJobFactory for RewritingDocumentJobFactory {
    type Owner = EditorApp<TrinityRewritingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = REWRITING_DOCUMENT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = REWRITE_RULE_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[
        lanes("resetRule", HOST),
        lanes("setActiveExample", HOST),
        lanes("reorganize", RULE),
        lanes("patchNodes", CHILD),
        lanes("nodeGraphEdit", BOTH),
        lanes("addWorkingNode", CHILD),
        lanes("addRuleNode", RULE),
        lanes("addConnectedNode", RULE),
        lanes("connectSelected", RULE),
        lanes("setRole", RULE),
        lanes("deleteRuleElements", RULE),
        lanes("renameVariable", RULE),
        lanes("changeKind", RULE),
        lanes("toggleDirected", RULE),
        lanes("toggleEnsure", RULE),
        lanes("addPort", RULE),
        lanes("removePort", RULE),
        lanes("setAssignment", RULE),
        lanes("removeAssignment", RULE),
        lanes("setCondition", RULE),
        lanes("setStrategy", RULE),
        lanes("setParameter", RULE),
        lanes("addParameter", RULE),
        lanes("removeParameter", RULE),
        lanes("ruleFromSelection", RULE),
        lanes("selectMatch", HOST),
        lanes("scrubStep", HOST),
        lanes("cancelPreview", HOST),
        lanes("restartPreview", HOST),
        lanes("applyRewrite", CHILD),
        lanes("exportGraph", HOST),
        lanes("importGraphRequest", HOST),
    ];
}

/// 📥️ The retained factory of `importGraph`.
pub(super) struct RewritingImportJobFactory {
    pub(super) keys: Vec<semio_framework::ToolFactoryKey>,
}

impl RewritingImportJobFactory {
    pub(super) fn new(controller: &str) -> Self {
        Self { keys: REWRITING_IMPORT_TOOL_IDS.iter().map(|tool| semio_framework::ToolFactoryKey::new(controller, *tool)).collect() }
    }
}

impl semio_framework::ToolJobFactory for RewritingImportJobFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<EditorApp<TrinityRewritingPlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<EditorApp<TrinityRewritingPlayApp>>;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        REWRITING_DOCUMENT_PAYLOAD_SCHEMA
    }
    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        rewriting_import_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: REWRITING_IMPORT_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for RewritingImportJobFactory {
    type Owner = EditorApp<TrinityRewritingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = REWRITING_IMPORT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = REWRITE_RULE_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[lanes("importGraph", CHILD)];
}

pub(super) fn rewriting_build_document_tool_job(request: &mut Option<semio_plugin::app::ArtifactOwnedToolJobRequest<EditorApp<TrinityRewritingPlayApp>>>, output: &mut Option<semio_plugin::ErasedToolJob>, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
    let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
    let tool_id = TrinityRewritingPlayApp::command_id(&original.command);
    if tool_id != original.tool_id {
        return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Rewriting command does not match its exact registered tool").into());
    }
    let raw_bytes = rewriting_command_maximum_raw_bytes(&original.command);
    if rewriting_document_extent(&original.command, &original.snapshot, &original.interaction_state) != Some(1) {
        return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "the rewriting command exceeds the capacity of one bounded edit").into());
    }
    semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, TrinityRewritingPlayApp::command_id, raw_bytes, 1, false, |_| RewritingWork { tool_id, consumed: false })
}
//#endregion 🧵️RetainedDocumentCommands
