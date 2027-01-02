//! 🧵️ Rewriting retained commands: the tool ids and limits, the one bounded work of every document and preview verb, its job
//! factory and the document tool job builder.

use super::*;
use crate::editor::rewriting::child_edit::WorkingChildEdit;
use crate::editor::rewriting::commands;
use crate::editor::rewriting::commands::graph_files::{REWRITING_GRAPH_FILE_BYTES, REWRITING_GRAPH_FILE_NAME_BYTES};
use crate::editor::rewriting::preview::owner::RewritingInstanceOwner;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};

//#region 🧵️RetainedDocumentCommands
/// 🧾️ Every verb that edits the document or moves through the preview, as bounded first-step tools.
pub const REWRITING_DOCUMENT_TOOL_IDS: &[&str] = &["resetRule", "setActiveExample", "reorganize", "addRuleNode", "addConnectedNode", "connectSelected", "setRole", "deleteRuleElements", "renameVariable", "changeKind", "toggleDirected", "toggleEnsure", "addPort", "removePort", "setPort", "setAssignment", "removeAssignment", "setCondition", "editExpression", "textEdit", "textSelect", "submit", "revertExpression", "setStrategy", "setParameter", "addParameter", "removeParameter", "ruleFromSelection", "selectMatch", "scrubStep", "cancelPreview", "restartPreview", "exportGraph", "importGraphRequest"];

/// 🪆️ The verbs that edit the working graph child; proving the child takes several steps, so they run resumably.
pub const REWRITING_CHILD_EDIT_TOOL_IDS: &[&str] = &["patchNodes", "applyBoardEvents", "addNode", "addWorkingNode", "applyRewrite"];

/// ✂️ The exact Board selections share a compact ordinal payload budget.
const DELETE_WORKING_SELECTION_TOOL_ID: &str = "deleteWorkingSelection";
pub const REWRITING_ORDINAL_SELECTION_TOOL_IDS: &[&str] = &[DELETE_WORKING_SELECTION_TOOL_ID, "deleteRuleSelection"];

pub(super) const REWRITING_ORDINAL_SELECTION_RAW_BYTES: usize = 64 * 1024;

/// 📬️ The structured gesture fits inside the mounted owner's Pack ingress envelope.
pub const REWRITING_BOARD_SELECTION_TOOL_IDS: &[&str] = &["applyBoardSelection"];
pub(super) const REWRITING_BOARD_SELECTION_RAW_BYTES: usize = 512 * 1024;

/// 📣️ What a working-graph edit reports while its child is proven.
const CHILD_EDIT_PREVIEW: &[u8] = r#"{"en":"Confirming the graph edit","de":"Graphänderung wird bestätigt"}"#.as_bytes();

/// 📥️ The verb whose payload is a whole file, run by its own factory under a larger wire ceiling.
pub const REWRITING_IMPORT_TOOL_IDS: &[&str] = &["importGraph"];

/// ⏳️ What an apply reports while the preview still computes the result it applies.
const CATCH_UP_PREVIEW: &[u8] = r#"{"en":"Finishing the preview","de":"Vorschau wird fertiggestellt"}"#.as_bytes();

/// 📏️ The wire ceiling of `importGraph`: the file payload, its name and the framing.
pub const REWRITING_IMPORT_RAW_BYTES: usize = REWRITING_GRAPH_FILE_BYTES + REWRITING_DOCUMENT_RAW_BYTES;

const REWRITING_DOCUMENT_PAYLOAD_SCHEMA: &str = "trinity.rewriting.document-command.v1";

pub(super) const REWRITING_DOCUMENT_RAW_BYTES: usize = 32_768;

fn rewriting_document_contract() -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::bounded_first_step(REWRITING_DOCUMENT_RAW_BYTES, 64, 1, 262_144, 7_500)
}

/// 🧮️ The work units one step of a working-graph edit may spend on proving its child.
const CHILD_EDIT_WORK_UNITS: u64 = 1_030;

/// ⏩️ The engine units one step of an apply may spend on a preview that is still behind, below the contract's work units.
const CATCH_UP_UNITS: u32 = 1_000;

/// 🍰️ The engine units between two looks at the clock.
const CATCH_UP_SLICE: u32 = 125;

pub(super) fn rewriting_child_edit_contract(raw_bytes: usize) -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::resumable(raw_bytes, 64, CHILD_EDIT_WORK_UNITS, 262_144, 7_500, 64, 1)
}

/// 📏️ The wire ceiling one command is admitted under.
pub(super) fn rewriting_command_maximum_raw_bytes(command: &TrinityRewritingCommand) -> usize {
    match command {
        TrinityRewritingCommand::ImportGraph { .. } => REWRITING_IMPORT_RAW_BYTES,
        TrinityRewritingCommand::DeleteWorkingSelection { .. } | TrinityRewritingCommand::DeleteRuleSelection { .. } => REWRITING_ORDINAL_SELECTION_RAW_BYTES,
        TrinityRewritingCommand::ApplyBoardSelection { .. } => REWRITING_BOARD_SELECTION_RAW_BYTES,
        _ => REWRITING_DOCUMENT_RAW_BYTES,
    }
}

fn rewriting_document_extent(command: &TrinityRewritingCommand, _snapshot: &RewritingSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    if let TrinityRewritingCommand::ImportGraph { name, payload } = command {
        return (name.len() <= REWRITING_GRAPH_FILE_NAME_BYTES && payload.len() <= REWRITING_GRAPH_FILE_BYTES).then_some(1);
    }
    let bytes = if matches!(command, TrinityRewritingCommand::ApplyBoardSelection { .. }) {
        <TrinityRewritingCommand as protocol::OpBinary>::encode_op(command).ok()?.len()
    } else {
        <TrinityRewritingCommand as protocol::OpText>::print_op(command).len()
    };
    (bytes <= rewriting_command_maximum_raw_bytes(command)).then_some(1)
}

fn selection(interaction: &protocol::InteractionState, domain: &str) -> Vec<String> {
    interaction.selection.get(domain).map_or_else(Vec::new, |selection| elements_of_targets(&selection.ids))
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
    reduce_with_window(command, state, interaction, children, owner, authoring_seed, view, None)
}

fn reduce_with_window(
    command: &TrinityRewritingCommand,
    state: &RewritingSnapshot,
    interaction: &protocol::InteractionState,
    children: Option<&semio_plugin::app::ChildContentView>,
    owner: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>,
    authoring_seed: &str,
    view: Option<&semio_plugin::ViewModel>,
    window_selection: Option<&[String]>,
) -> Result<Emit<RewriteRuleMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    use TrinityRewritingCommand as Command;
    let children = || children.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("trinity.rewriting.child-refused"), "the retained command carries no child view"));
    let instance = || owner.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("trinity.rewriting.child-refused"), "the preview verb carries no instance owner"));
    let scoped_selection = |domain| window_selection.map_or_else(
        || std::borrow::Cow::Owned(selection(interaction, domain)),
        std::borrow::Cow::Borrowed,
    );
    let board_selection = |surface_id: &str| match canvas_surface(surface_id) {
        TRINITY_REWRITING_PLAY_SURFACE_LHS | TRINITY_REWRITING_PLAY_SURFACE_RHS => scoped_selection(RULE_DOMAIN),
        TRINITY_REWRITING_PLAY_SURFACE_BEFORE => scoped_selection(GRAPH_DOMAIN),
        _ => std::borrow::Cow::Owned(selection(interaction, GRAPH_DOMAIN)),
    };
    Ok(match command {
        Command::ApplyBoardEvents { surface_id, events_json, .. } => {
            let retained = board_selection(surface_id);
            commands::apply_board_events::apply_board_events_with_selection(state, children()?, surface_id, events_json, authoring_seed, &retained)?
        },
        Command::ApplyBoardSelection { surface_id, merge, ids, removed_ids, anchor_ordinals, .. } => {
            let retained = board_selection(surface_id);
            commands::apply_board_events::apply_ordered_board_selection(state, children()?, surface_id, ids, removed_ids, anchor_ordinals, *merge, &retained)?
        },
        Command::DeleteRuleSelection { .. } => return Err(Fault::from("rule Delete requires a retained Board operation")),
        Command::DeleteWorkingSelection { revision, nodes, edges } => commands::apply_board_events::delete_working_selection(state, children()?, revision, nodes, edges)?,
        Command::ResetRule => commands::reset_rule::reset_rule(state),
        Command::SetActiveExample { example_id } => commands::set_active_example::set_active_example(example_id)?,
        Command::PatchNodes { node_ids, field, value } => commands::patch_nodes::patch_nodes(state, children()?, node_ids, &selection(interaction, GRAPH_DOMAIN), field, value)?,
        Command::Reorganize => commands::reorganize::reorganize(state),
        Command::AddBoardNode { surface_id, kind, x, y } => commands::apply_board_events::add_board_node(state, children()?, surface_id, kind, *x, *y)?,
        Command::AddWorkingNode { kind, name, x, y } => commands::add_working_node_command::add_working_node_command(state, children()?, kind.as_deref(), name.as_deref(), *x, *y)?,
        Command::RuleFromSelection { ids } => commands::rule_edits::rule_from_selection(state, children()?, ids, &scoped_selection(GRAPH_DOMAIN))?,
        Command::EditExpression { .. } | Command::TextEdit { .. } | Command::TextSelect { .. } | Command::RevertExpression | Command::SelectMatch { .. } | Command::ScrubStep { .. } | Command::CancelPreview | Command::RestartPreview | Command::SetParameter { commit: false, .. } => {
            instance()?.with_mut::<RewritingInstanceOwner, _>(|held| {
                commands::preview_controls::navigate(&mut held.preview, command);
                held.wake();
                Ok(())
            })?;
            Emit::default()
        }
        Command::CommitExpression => instance()?.with_mut::<RewritingInstanceOwner, _>(|held| commands::preview_controls::commit_expression(&mut held.preview, state))?,
        Command::ApplyRewrite { confirmed } => {
            let children = children()?;
            instance()?.with_mut::<RewritingInstanceOwner, _>(|held| commands::preview_controls::apply(held, state, children, view, *confirmed))?
        }
        Command::ExportGraph { format } => commands::graph_files::export_graph(format, state, children()?, view)?,
        Command::ImportGraphRequest => commands::graph_files::import_graph_request(),
        Command::ImportGraph { name, payload } => commands::graph_files::import_graph(name, payload, state, children()?, view)?,
        _ => commands::rule_edits::emit(state, command, &scoped_selection(RULE_DOMAIN))?,
    })
}

fn compact_rule_delete(
    input: &ArtifactCommandInputs<'_, EditorApp<TrinityRewritingPlayApp>>,
) -> Result<Option<Emit<RewriteRuleMutation, NoConfigMutation>>, Fault> {
    let TrinityRewritingCommand::DeleteRuleSelection { surface_id, window_id, revision, window_generation, document_generation, nodes, edges } = input.command else { return Ok(None); };
    let stale = || Fault::from("rule Delete requires its exact committed Board selection");
    let context = input.context.ok_or_else(stale)?;
    let snapshot = context.window_transient.as_ref().ok_or_else(stale)?;
    let live_window = context.view_state.as_ref().and_then(|view| view.window_id.as_deref());
    if live_window != Some(window_id.as_str())
        || snapshot.window_id() != window_id.as_str()
        || board_selection_window_kind(surface_id) != Some(snapshot.window_kind_id())
        || snapshot.generation().to_string() != *window_generation
        || snapshot.document_generation().to_string() != *document_generation
        || base64_codec::base64_url_encode(input.operation.canonical_base_revision) != *revision
    {
        return Err(stale());
    }
    let selection = crate::editor::rewriting::window_selection::read(Some(snapshot)).ok_or_else(stale)?;
    commands::apply_board_events::admit_rule_selection_source(&input.snapshot.rule, &selection.ids)?;
    let (side, nodes, edges) = commands::apply_board_events::rule_selection_from_ordinals(
        &input.snapshot.rule, surface_id, nodes, edges, &selection.ids,
    )?;
    let work = crate::editor::rewriting::rule_gestures::delete_resolved(&input.snapshot.rule, side, &nodes, &edges)
        .map_err(commands::rule_edits::refused)?;
    Ok(Some(Emit::mutations(work)))
}

fn board_selection_window_kind(surface_id: &str) -> Option<&'static str> {
    match canvas_surface(surface_id) {
        TRINITY_REWRITING_PLAY_SURFACE_LHS => Some(TRINITY_REWRITING_PLAY_WINDOW_LHS),
        TRINITY_REWRITING_PLAY_SURFACE_RHS => Some(TRINITY_REWRITING_PLAY_WINDOW_RHS),
        TRINITY_REWRITING_PLAY_SURFACE_BEFORE => Some(TRINITY_REWRITING_PLAY_WINDOW_BEFORE),
        _ => None,
    }
}

fn complete_board_selection(
    input: &ArtifactCommandInputs<'_, EditorApp<TrinityRewritingPlayApp>>,
    emit: semio_plugin::Emit<RewriteRuleMutation, NoConfigMutation>,
) -> Result<ArtifactCommandWorkStep<EditorApp<TrinityRewritingPlayApp>>, semio_framework_job::OriginalTurnFailure> {
    let Some((surface_id, window_id)) = input.command.board_selection_window() else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
    let Some(kind) = board_selection_window_kind(surface_id) else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
    if kind == TRINITY_REWRITING_PLAY_WINDOW_BEFORE && window_id.is_none() { return Ok(ArtifactCommandWorkStep::Complete(emit)); }
    let Some(write) = emit.interaction_writes.last() else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
    let window_id = window_id.ok_or_else(|| Fault::from("Board selection requires a concrete window"))?;
    let snapshot = input.context.and_then(|context| context.window_transient.as_ref()).ok_or_else(|| Fault::from("Board selection requires its captured window"))?;
    if snapshot.window_id() != window_id || snapshot.window_kind_id() != kind { return Err(Fault::from("Board selection window does not match its authority").into()); }
    let ids = write.targets.iter().map(|target| target.id.clone()).collect();
    let mutation = crate::editor::rewriting::window_selection::addressed(window_id, snapshot.window_kind_id(), ids)?;
    Ok(ArtifactCommandWorkStep::CompleteWithEphemeral {
        emit,
        ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient: Vec::new(), window_transient: vec![mutation] },
    })
}

struct RewritingWork {
    tool_id: &'static str,
    consumed: bool,
    asked: bool,
    child_edit: Option<WorkingChildEdit>,
}

impl RewritingWork {
    fn new(tool_id: &'static str) -> Self {
        let edits_child = REWRITING_CHILD_EDIT_TOOL_IDS.iter().chain(REWRITING_IMPORT_TOOL_IDS).chain(std::iter::once(&DELETE_WORKING_SELECTION_TOOL_ID)).any(|id| *id == tool_id);
        Self { tool_id, consumed: false, asked: false, child_edit: edits_child.then(WorkingChildEdit::new) }
    }

    /// ⏩️ Brings the preview to the document an apply reads, a few slices per step. Answers whether it settled.
    fn catch_up(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<TrinityRewritingPlayApp>>, owner: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let (TrinityRewritingCommand::ApplyRewrite { .. }, Some(owner), Some(context)) = (input.command, owner, input.context) else { return Ok(true) };
        if cx.should_yield() || cx.is_cancelled() {
            return Ok(false);
        }
        let ask = !std::mem::replace(&mut self.asked, true);
        Ok(owner.with_mut::<RewritingInstanceOwner, _>(|held| {
            if ask {
                let graph = crate::standards::v1::subsets::any::content::read(input.snapshot, context.children.as_ref())?;
                if crate::editor::rewriting::preview::run::refresh_request(held, input.snapshot, &graph) {
                    held.wake();
                }
            }
            let mut left = CATCH_UP_UNITS;
            while left > 0 && held.preview.owes_work() && !cx.should_yield() {
                let used = held.preview.advance(CATCH_UP_SLICE.min(left)).max(1);
                left = left.saturating_sub(used);
                cx.consume_fuel(u64::from(used));
            }
            Ok(!held.preview.owes_work())
        })?)
    }

    fn close_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        self.child_edit.as_ref().map_or_else(|| Ok(Default::default()), |edit| edit.next_demand(body))
    }
}

impl ArtifactCommandWork<EditorApp<TrinityRewritingPlayApp>> for RewritingWork {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn receive_original_command(&mut self, _command: &mut TrinityRewritingCommand, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(edit) = self.child_edit.as_mut() else { return Ok(true) };
        let position = REWRITING_CHILD_EDIT_TOOL_IDS.iter().chain(REWRITING_IMPORT_TOOL_IDS).chain(std::iter::once(&DELETE_WORKING_SELECTION_TOOL_ID)).position(|id| *id == self.tool_id).ok_or_else(|| semio_framework_value::ValueError::invariant("the rewriting command has no registered tool"))?;
        edit.receive_tool(position, cx)
    }

    fn extent(&self, command: &TrinityRewritingCommand, snapshot: &RewritingSnapshot, interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<TrinityRewritingPlayApp>>>) -> Option<usize> {
        rewriting_document_extent(command, snapshot, interaction)
    }

    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<TrinityRewritingPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() })
    }

    fn reports_progress(&self) -> bool {
        self.child_edit.is_some()
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<TrinityRewritingPlayApp>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<TrinityRewritingPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        self.step_with_instance_owner(input, None, cx)
    }

    fn step_with_instance_owner(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<TrinityRewritingPlayApp>>, owner: Option<&semio_plugin::ArtifactInstanceOperationOwnerHandle>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<TrinityRewritingPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        if !self.child_edit.as_ref().is_some_and(WorkingChildEdit::has_emit) {
            if !self.consumed && !self.catch_up(input, owner, cx)? {
                return Ok(ArtifactCommandWorkStep::Pending { stage: "rewriting-apply.preview", preview: CATCH_UP_PREVIEW });
            }
            if std::mem::replace(&mut self.consumed, true) {
                return Err(Fault::from("retained-command-bounded-work-repeated").into());
            }
            if let Some(emit) = compact_rule_delete(input)? {
                return complete_board_selection(input, emit);
            }
            let children = input.context.map(|context| context.children.as_ref());
            let view = input.context.and_then(|context| context.view_state.as_deref());
            use crate::editor::rewriting::window_selection;
            let captured = input.context.and_then(|context| context.window_transient.as_ref());
            let window_selection = if let Some((id, kind)) = window_selection::toolbar_selection_target(input.command, view)? {
                let snapshot = captured.filter(|snapshot| snapshot.window_id() == id && snapshot.window_kind_id() == kind);
                let selection = window_selection::read(snapshot).ok_or_else(|| Fault::from("toolbar action requires its captured window selection"))?;
                Some(selection.ids.as_slice())
            } else {
                input.command.board_selection_window().and_then(|(surface_id, window_id)| {
                    let window_id = window_id?;
                    let snapshot = captured.filter(|snapshot| snapshot.window_id() == window_id && board_selection_window_kind(surface_id) == Some(snapshot.window_kind_id()));
                    window_selection::read(snapshot).map(|selection| selection.ids.as_slice())
                })
            };
            let emit = reduce_with_window(input.command, input.snapshot, input.interaction, children, owner, &input.operation.authoring_seed, view, window_selection)?;
            match self.child_edit.as_mut().filter(|_| WorkingChildEdit::is_needed(&emit)) {
                Some(edit) => edit.supply(emit)?,
                None => return complete_board_selection(input, emit),
            }
        }
        let edit = self.child_edit.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("the working-graph edit lost its owner"))?;
        Ok(match edit.advance(input, cx)? {
            Some(emit) => return complete_board_selection(input, emit),
            None => ArtifactCommandWorkStep::Pending { stage: edit.stage(), preview: CHILD_EDIT_PREVIEW },
        })
    }

    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        match self.child_edit.as_mut() {
            Some(edit) if !edit.terminal_is_empty() => edit.close_step(cx),
            _ => Ok(semio_framework_job::InteractiveJobCloseStep::Complete { progress: Default::default() }),
        }
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demand(0)?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demand(body)?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demand(0)?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demand(0)?.depth)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.terminal_is_empty().then_some(size_of::<Self>())
    }

    fn terminal_is_empty(&self) -> bool {
        self.child_edit.as_ref().is_none_or(WorkingChildEdit::terminal_is_empty)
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
const BOARD: &[semio_plugin::ArtifactToolPublicationLane] = &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Child, semio_plugin::ArtifactToolPublicationLane::Interaction, semio_plugin::ArtifactToolPublicationLane::WindowTransient];
const HOST: &[semio_plugin::ArtifactToolPublicationLane] = &[semio_plugin::ArtifactToolPublicationLane::HostOnly];

impl semio_plugin::ArtifactOwnedToolJobFactory for RewritingDocumentJobFactory {
    type Owner = EditorApp<TrinityRewritingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = REWRITING_DOCUMENT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = REWRITE_RULE_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[
        lanes("resetRule", HOST),
        lanes("setActiveExample", HOST),
        lanes("reorganize", RULE),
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
        lanes("setPort", RULE),
        lanes("setAssignment", RULE),
        lanes("removeAssignment", RULE),
        lanes("setCondition", RULE),
        lanes("editExpression", HOST),
        lanes("textEdit", HOST),
        lanes("textSelect", HOST),
        lanes("submit", RULE),
        lanes("revertExpression", HOST),
        lanes("setStrategy", RULE),
        lanes("setParameter", RULE),
        lanes("addParameter", RULE),
        lanes("removeParameter", RULE),
        lanes("ruleFromSelection", RULE),
        lanes("selectMatch", HOST),
        lanes("scrubStep", HOST),
        lanes("cancelPreview", HOST),
        lanes("restartPreview", HOST),
        lanes("exportGraph", HOST),
        lanes("importGraphRequest", HOST),
    ];
}

/// 🪆️ The retained factory of every verb that edits the working graph child.
pub(super) struct RewritingChildEditJobFactory {
    pub(super) keys: Vec<semio_framework::ToolFactoryKey>,
}

impl RewritingChildEditJobFactory {
    pub(super) fn new(controller: &str) -> Self {
        Self { keys: REWRITING_CHILD_EDIT_TOOL_IDS.iter().map(|tool| semio_framework::ToolFactoryKey::new(controller, *tool)).collect() }
    }
}

impl semio_framework::ToolJobFactory for RewritingChildEditJobFactory {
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
        rewriting_child_edit_contract(REWRITING_DOCUMENT_RAW_BYTES)
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: REWRITING_DOCUMENT_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for RewritingChildEditJobFactory {
    type Owner = EditorApp<TrinityRewritingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = REWRITING_CHILD_EDIT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = REWRITE_RULE_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[lanes("patchNodes", CHILD), lanes("applyBoardEvents", BOARD), lanes("addNode", BOARD), lanes("addWorkingNode", CHILD), lanes("applyRewrite", CHILD)];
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
        rewriting_child_edit_contract(REWRITING_IMPORT_RAW_BYTES)
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: REWRITING_IMPORT_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for RewritingImportJobFactory {
    type Owner = EditorApp<TrinityRewritingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = REWRITING_IMPORT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = REWRITE_RULE_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[lanes("importGraph", CHILD)];
}

/// 🗑️ The retained factory for one revision-bound working selection deletion.
pub(super) struct RewritingOrdinalSelectionJobFactory {
    keys: Vec<semio_framework::ToolFactoryKey>,
}

impl RewritingOrdinalSelectionJobFactory {
    pub(super) fn new(controller: &str) -> Self {
        Self { keys: REWRITING_ORDINAL_SELECTION_TOOL_IDS.iter().map(|tool| semio_framework::ToolFactoryKey::new(controller, *tool)).collect() }
    }
}

impl semio_framework::ToolJobFactory for RewritingOrdinalSelectionJobFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<EditorApp<TrinityRewritingPlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<EditorApp<TrinityRewritingPlayApp>>;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { REWRITING_DOCUMENT_PAYLOAD_SCHEMA }
    fn classification(&self) -> semio_framework::InteractiveJobClassification { semio_framework::InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> semio_framework::ToolExecutionContract { rewriting_child_edit_contract(REWRITING_ORDINAL_SELECTION_RAW_BYTES) }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: REWRITING_ORDINAL_SELECTION_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for RewritingOrdinalSelectionJobFactory {
    type Owner = EditorApp<TrinityRewritingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = REWRITING_ORDINAL_SELECTION_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = REWRITE_RULE_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[lanes("deleteWorkingSelection", CHILD), lanes("deleteRuleSelection", RULE)];
}

/// 📬️ The retained factory for structured selection from an editable Board.
pub(super) struct RewritingBoardSelectionJobFactory {
    keys: [semio_framework::ToolFactoryKey; 1],
}

impl RewritingBoardSelectionJobFactory {
    pub(super) fn new(controller: &str) -> Self {
        Self { keys: [semio_framework::ToolFactoryKey::new(controller, REWRITING_BOARD_SELECTION_TOOL_IDS[0])] }
    }
}

impl semio_framework::ToolJobFactory for RewritingBoardSelectionJobFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<EditorApp<TrinityRewritingPlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<EditorApp<TrinityRewritingPlayApp>>;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { REWRITING_DOCUMENT_PAYLOAD_SCHEMA }
    fn classification(&self) -> semio_framework::InteractiveJobClassification { semio_framework::InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> semio_framework::ToolExecutionContract { rewriting_child_edit_contract(REWRITING_BOARD_SELECTION_RAW_BYTES) }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: REWRITING_BOARD_SELECTION_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for RewritingBoardSelectionJobFactory {
    type Owner = EditorApp<TrinityRewritingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = REWRITING_BOARD_SELECTION_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = REWRITE_RULE_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[lanes("applyBoardSelection", &[semio_plugin::ArtifactToolPublicationLane::Interaction, semio_plugin::ArtifactToolPublicationLane::WindowTransient])];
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
    semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, TrinityRewritingPlayApp::command_id, raw_bytes, 1, false, |_| RewritingWork::new(tool_id))
}
//#endregion 🧵️RetainedDocumentCommands
