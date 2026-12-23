//! 📤️ Graph file route: the reducer, job factory and proofs of `exportGraph`, `importGraphRequest` and `importGraph`. See [`super`].

use super::*;
use crate::editor::flow::commands::graph_exchange::{export_effects, import_leaves, import_request_effect, FLOW_GRAPH_EXCHANGE_RAW_BYTES, FLOW_GRAPH_EXCHANGE_TOOL_IDS};

//#region 🧵️GraphExchangeRetainedRoute
/// 🧮️ The reducer of the graph file commands over the composed content child.
#[allow(clippy::too_many_arguments)]
pub(super) fn flow_graph_exchange_reduce(
    command: &FlowCommand,
    snapshot: &FlowSnapshot,
    _config: &NoConfig,
    _history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &std::collections::BTreeMap<String, protocol::DomainHover>,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<semio_plugin::EditorApp<FlowPlayApp>>>,
    operation: &semio_plugin::AppOperationContext,
) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    if matches!(command, FlowCommand::ImportGraphRequest(_)) {
        return Ok(Emit::effect(import_request_effect()));
    }
    let context = context.ok_or_else(|| Fault::from("flow-retained-graph-context-required"))?;
    let child = flow_content_child(snapshot, &context.children).ok_or_else(|| Fault::from("flow-retained-content-child-required"))?;
    let locale = context.view_state.as_ref().map(|view| view.locale);
    match command {
        FlowCommand::ExportGraph(payload) => Ok(Emit { effects: export_effects(&snapshot.schema, &child, &operation.parent_document_id, &payload.format, locale)?, ..Default::default() }),
        FlowCommand::ImportGraph(payload) => {
            let node_ids: Vec<String> = child.nodes.iter().map(|node| node.id.clone()).collect();
            let edge_ids: Vec<String> = child.edges.iter().map(|edge| edge.id.clone()).collect();
            let (leaves, notice) = import_leaves(flow_removal_leaves(&child, &node_ids, &edge_ids), &payload.name, &payload.payload, FLOW_STORE_MAX_SCENE_ITEMS, FLOW_STORE_MAX_MUTATION_ITEMS, locale)?;
            let mut emit = flow_content_leaves_emit(&snapshot.content.child_id, leaves);
            emit.effects.extend(notice);
            Ok(emit)
        }
        _ => Err(Fault::from("flow-retained-graph-route-mismatch")),
    }
}

/// 📏️ One bounded step per graph file command.
pub(super) fn flow_graph_exchange_extent(command: &FlowCommand, _snapshot: &FlowSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    FLOW_GRAPH_EXCHANGE_TOOL_IDS.contains(&command.command_id()).then_some(1)
}

pub fn flow_graph_exchange_contract() -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::resumable(FLOW_GRAPH_EXCHANGE_RAW_BYTES, 256, 1, 8 * 1024 * 1024, 7_500, 1, 1)
}

pub struct FlowGraphExchangeJobFactory {
    keys: Vec<semio_framework::ToolFactoryKey>,
}

impl FlowGraphExchangeJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: FLOW_GRAPH_EXCHANGE_TOOL_IDS.iter().map(|tool_id| semio_framework::ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for FlowGraphExchangeJobFactory {
    type Payload = ArtifactRetainedCommandPayload<semio_plugin::EditorApp<FlowPlayApp>>;
    type Job = ArtifactRetainedCommandJob<semio_plugin::EditorApp<FlowPlayApp>>;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        FLOW_DOCUMENT_SCHEMA
    }

    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        flow_graph_exchange_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: FLOW_GRAPH_EXCHANGE_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for FlowGraphExchangeJobFactory {
    type Owner = semio_plugin::EditorApp<FlowPlayApp>;
    const TOOL_IDS: &'static [&'static str] = FLOW_GRAPH_EXCHANGE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = FLOW_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[
        semio_plugin::ArtifactToolPublicationContract { tool_id: "exportGraph", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "importGraphRequest", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "importGraph", lanes: &[semio_plugin::ArtifactToolPublicationLane::Child] },
    ];
}

pub(super) struct FlowGraphExchangeJobFactoryProofs;

impl FlowGraphExchangeJobFactoryProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<FlowPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.flow.flow@1/*#editor",
        artifact_schema: "s.flow.flow",
        factory: "FlowGraphExchangeJobFactory",
        factory_type: FlowGraphExchangeJobFactory,
        contract: flow_graph_exchange_contract(),
        tools: ["exportGraph", "importGraphRequest", "importGraph"]
    }

    pub(super) fn proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        Self::bounded_first_step_tool_proofs()
    }
}
//#endregion 🧵️GraphExchangeRetainedRoute
