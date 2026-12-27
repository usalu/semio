//! 🎛️ Flow play app: the flow play app and its `ArtifactEditor` implementation. See [`super`].

use crate::editor::flow::commands::node_graph_edit::canvas_items::{add_comment, add_frame, add_template};
use semio_s_artifact_flow_flow_schema::is_annotation_node;
use super::*;
use semio_framework_artifact_flow_flow::FlowSnapshotSource as _;
use crate::editor::flow::commands::node_graph_edit::{level_body, level_edit_emit, without_boundaries, FlowNodeGraphEditOp};
use crate::editor::flow::edit_rules::{clipboard_fragment, clipboard_text, copy_nodes, ContentEdit, FLOW_CLIPBOARD_SCHEMA, FLOW_PASTE_STEP};
use crate::editor::flow::editor_vocabulary::{flow_level_selection, FLOW_LEVEL_SEPARATOR};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;

//#region 🔖️Levels
/// 🪜️ Registers every node and wire inside `tree` under `prefix`, clusters inside clusters included.
fn level_topology(prefix: &str, tree: &flow::neural::Tree, ordered: &mut Vec<TopologyNode>) {
    ordered.extend(tree.neurons.iter().map(|neuron| TopologyNode { id: flow_graph_node_target_id(&format!("{prefix}{}", neuron.id)), granularity: "node".into(), parent: None }));
    ordered.extend(tree.synapses.iter().map(|synapse| TopologyNode { id: flow_graph_edge_target_id(&format!("{prefix}{}", synapse.id)), granularity: "edge".into(), parent: None }));
    for neuron in &tree.neurons {
        if let Some(inner) = neuron.tree.as_deref() {
            level_topology(&format!("{prefix}{}{FLOW_LEVEL_SEPARATOR}", neuron.id), inner, ordered);
        }
    }
}
//#endregion 🔖️Levels

//#region 🔖️FlowPlayApp
/// 🧪️ Stateless app definition; the evaluation session is retained by the exact app-instance owner.
#[derive(Default)]
pub struct FlowPlayApp;

impl ArtifactEditor for FlowPlayApp {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![crate::examples::demo::source()]
    }
    /// 🧩️ Composes `s.stdio.semio@v1/*` children, so every bundle of this surface opens them through the same roster.
    type Members = semio_s_artifact_stdio_semio_flow_member::SemioFlowMember;
    /// 🛍️ Publishes the whole registered flow operator catalogue once per app instance on the reserved
    /// `framework.section.catalogue` retained surface — never on the node-graph scene, whose fixed
    /// `UI_FIXED_BYTES` admission it exceeds threefold with the real `brep`/`math` sets installed
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END §3.1).
    fn app_catalogue_json() -> String {
        flow::flow_app_catalogue_json()
    }

    type Snapshot = FlowSnapshot;
    type Mutation = FlowMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = FlowPresence;
    type PresenceMutation = FlowPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = FlowCommand;

    const DIALECT: Dialect = crate::FLOW_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = FLOW_DOCUMENT_SCHEMA;

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("flow.child-projection"), error.to_string()))
    }

    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        crate::schema::retirement::store_owners_source_demands()
    }

    fn build_document_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(crate::schema::retirement::store_owners(grant))
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(Box::new(semio_plugin::ArtifactDocumentStoreDisposer::<Self::Snapshot, Self::Mutation>::new()))
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::no_config_store_disposer())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_store_one_item_preparation_factory() -> Option<Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Presence, Self::PresenceMutation>>> {
        Some(semio_plugin::cold_transient_preparation_factory::<Self::Presence, Self::PresenceMutation>())
    }

    fn peer_overlay_fingerprint(peers: &semio_plugin::PresencePeersView<'_, Self::Presence>) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        let mut held = false;
        for (peer, presence) in peers.iter().filter(|(_, presence)| !presence.held_rows.is_empty()) {
            held = true;
            std::hash::Hash::hash(&(peer, &presence.held_rows), &mut hasher);
        }
        if held { std::hash::Hasher::finish(&hasher) } else { 0 }
    }

    fn build_presence_local_root_retirement_factory() -> Option<Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(Arc::new(crate::editor::flow::presence::retirement::FlowPresenceRetirementFactory))
    }

    fn build_presence_peer_retirement_factory() -> Option<Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(Arc::new(crate::editor::flow::presence::retirement::FlowPresenceRetirementFactory))
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(crate::editor::flow::presence::retirement::store_disposer())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<main::config::FlowMainWindowConfigOwner>()
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        main::transient::register(registry)
    }

    /// 🧭️ The leaf that names a node-drag release (design §19.1): a release that also drew a wire lands its `insert-edge`
    /// before the relative `drag-nodes`, and the history row is still labelled by the drag.
    fn tool_intent_kinds(tool: &str) -> &'static [&'static str] {
        match tool.strip_prefix(edit::tools::drag::FLOW_EDITOR_APP_ID).and_then(|verb| verb.strip_prefix('#')) {
            Some(node_graph_edit::NODE_GRAPH_EDIT_VERB | "moveMediaNode") => &["drag-nodes"],
            _ => &[],
        }
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        let mut proofs = FlowDirectStoreJobFactoryProofs::proofs();
        proofs.extend(FlowHostEffectJobFactoryProofs::proofs());
        proofs.extend(FlowEvaluationJobFactoryProofs::proofs());
        proofs.extend(FlowChildGroupJobFactoryProofs::proofs());
        proofs.extend(FlowGraphOperationJobFactoryProofs::proofs());
        proofs.extend(FlowContributionsJobFactoryProofs::proofs());
        proofs.extend(FlowTessellateJobFactoryProofs::proofs());
        proofs.extend(FlowGraphExchangeJobFactoryProofs::proofs());
        proofs
    }

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(FlowChildGroupJobFactory::new(&controller))?;
        registry.register(FlowHostEffectJobFactory::new(&controller))?;
        registry.register(FlowEvaluationJobFactory::new(&controller))?;
        registry.register(FlowGraphOperationJobFactory::new(&controller))?;
        registry.register(FlowContributionsJobFactory::new(&controller))?;
        registry.register(FlowTessellateJobFactory::new(&controller))?;
        registry.register(FlowGraphExchangeJobFactory::new(&controller))?;
        registry.register(FlowDirectStoreJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !FLOW_CHILD_GROUP_TOOL_IDS.contains(&original.tool_id.as_str())
            && !FLOW_HOST_ONLY_TOOL_IDS.contains(&original.tool_id.as_str())
            && !FLOW_EVALUATION_TOOL_IDS.contains(&original.tool_id.as_str())
            && !FLOW_GRAPH_OPERATION_TOOL_IDS.contains(&original.tool_id.as_str())
            && !FLOW_DIRECT_STORE_TOOL_IDS.contains(&original.tool_id.as_str())
            && !FLOW_CONTRIBUTIONS_TOOL_IDS.contains(&original.tool_id.as_str())
            && !FLOW_TESSELLATE_TOOL_IDS.contains(&original.tool_id.as_str())
            && !FLOW_GRAPH_EXCHANGE_TOOL_IDS.contains(&original.tool_id.as_str())
        {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Flow command does not match its exact retained tool registration").into());
        }
        if original.tool_id.as_str()!="flowEvalResolve"&&!FLOW_CONTRIBUTIONS_TOOL_IDS.contains(&original.tool_id.as_str())&&!FLOW_TESSELLATE_TOOL_IDS.contains(&original.tool_id.as_str())&&!FLOW_GRAPH_EXCHANGE_TOOL_IDS.contains(&original.tool_id.as_str())&&!original.instance_operation_owner.with_mut::<FlowInstanceOperationOwner,_>(|owner|Ok(owner.catalogue_ready()))?{return Ok(false)}
        if FLOW_CHILD_GROUP_TOOL_IDS.contains(&original.tool_id.as_str())
            || FLOW_GRAPH_OPERATION_TOOL_IDS.contains(&original.tool_id.as_str())
            || FLOW_DIRECT_STORE_TOOL_IDS.contains(&original.tool_id.as_str())
            || FLOW_CONTRIBUTIONS_TOOL_IDS.contains(&original.tool_id.as_str())
            || FLOW_TESSELLATE_TOOL_IDS.contains(&original.tool_id.as_str())
            || FLOW_GRAPH_EXCHANGE_TOOL_IDS.contains(&original.tool_id.as_str())
        {
            return flow_build_retained_job(request,output,cx);
        }
        flow_build_host_job(request, output, construction, cx)
    }

    fn build_instance_operation_owner() -> Box<dyn semio_plugin::ArtifactInstanceOperationOwner> {
        Box::new(FlowInstanceOperationOwner::new())
    }

    fn reference_birth()->Option<fn()->Result<FlowSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(FlowSnapshot::default())
    })}

    /// 🌱️ Derives the `content` child at boot and on every archive load, so a live shell composes the
    /// child that every verb edits and every window reads — see [`crate::flow_genesis_content_pack`] and
    /// [`crate::flow_composed_snapshot`].
    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::flow_genesis_content_pack(snapshot, slot, child_id)
    
})())
}

    /// 🏭️ The declared action producer prices a contributions push at its declared whole-pack ceiling and every other command at the ordinary runtime wire ceiling.
    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<FlowCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(
            <Self as ArtifactEditor>::command_from_action,
            |command| match command {
                FlowCommand::SetContributions(_) => FLOW_CONTRIBUTIONS_RAW_BYTES,
                FlowCommand::FlowTessellateResolve(_) => FLOW_TESSELLATE_RAW_BYTES,
                FlowCommand::ImportGraph(_) => FLOW_GRAPH_EXCHANGE_RAW_BYTES,
                _ => semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM,
            },
        ))
    }

    fn import_maximum_bytes(action: &str) -> usize {
        if action == "importGraph" { FLOW_GRAPH_EXCHANGE_RAW_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    /// 📣️ The localized notices of the graph file faults.
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<[(&str, semio_ui_locale::LocalizedLabel); 4]> = std::sync::LazyLock::new(|| {
            [
                ("flow.graph.format-unknown", semio_ui_locale::LocalizedLabel::native("Choose a JSON, text or GraphML file.", "Wählen Sie eine JSON-, Text- oder GraphML-Datei.")),
                ("flow.graph.import-unreadable", semio_ui_locale::LocalizedLabel::native("The file holds no graph this editor can read.", "Die Datei enthält keinen Graphen, den dieser Editor lesen kann.")),
                ("flow.graph.too-large", semio_ui_locale::LocalizedLabel::native("The graph is too large to replace this one in one step.", "Der Graph ist zu groß, um diesen in einem Schritt zu ersetzen.")),
                ("flow.graph.export-failed", semio_ui_locale::LocalizedLabel::native("The graph could not be written in this format.", "Der Graph konnte nicht in diesem Format geschrieben werden.")),
            ]
        });
        NOTICES.as_slice()
    }

    fn retained_typed_window_config_target<'a>(_verb: &str, command: &'a FlowCommand, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        let (FlowCommand::SetClusterView(_), Some(view)) = (command, view) else { return Ok(None) };
        Ok(main::config::main_window(view).map(|id| (id, crate::editor::flow::editor_vocabulary::FLOW_PLAY_WINDOW_MAIN)))
    }

    /// 🏷️ The manifest action id each command was declared under — supplied wholesale by
    /// manifest declaration (host-pushed/internally-chained, not user-facing actions).
    fn command_id(command: &FlowCommand) -> &'static str {
        command.command_id()
    }

    /// 🎯️ Maps host action id + JSON args onto `FlowCommand`, the bridge every app owes the shell's
    /// `{action, args}` wire. Without it the trait's default refuses EVERY id, and the one caller that
    /// cannot avoid this channel is the host's own re-arm: `Effect::dispatchAction` is delivered through
    /// `handle_action`, so flow's `flowEvalTick` chain died on its first hop with
    /// `action 'flowEvalTick' is not a framework-reserved action` and the node graph never evaluated
    /// (16 refusal lines per boot, measured on :6016, ticket 26/09/18 slice B3c). Mirrors
    /// `Generation2dPlayApp::command_from_action`, which is why that sibling's identical eval chain runs.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() {
            if let Some(handle)=args.as_ref().and_then(|args|args.get("drawScene")).and_then(semio_framework_value::DslValue::as_str){flow::refuse_drawing_scene(handle,&fault.message)}
            return Err(fault);
        }
        if action=="flowEvalResolve"{
            let original=args.as_ref().ok_or_else(||Fault::from("flow-eval-resolve-original-args-required"))?;
            if original.get("windowId").and_then(semio_framework_value::DslValue::as_str).is_none_or(str::is_empty){return Err(Fault::from("flow-eval-resolve-window-required"))}
            let node_hash=original.get("nodeHash").and_then(semio_framework_value::DslValue::as_u64).ok_or_else(||Fault::from("flow-eval-resolve-node-hash-required"))?;
            let Some(semio_framework_value::DslValue::Object(fields))=args.as_mut()else{return Err(Fault::from("flow-eval-resolve-object-required"))};
            let window_id=match fields.iter_mut().find(|(key,_)|key=="windowId").map(|(_,value)|value){Some(semio_framework_value::DslValue::String(value))=>std::mem::take(value),_=>unreachable!("validated original Flow resolve window")};
            let output=fields.iter_mut().find(|(key,_)|key=="output").and_then(|(_,value)|if matches!(value,semio_framework_value::DslValue::Null){None}else{Some(std::mem::replace(value,semio_framework_value::DslValue::Null))});
            return Ok(FlowCommand::FlowEvalResolve(flow_eval_resolve::FlowEvalResolve{window_id,node_hash,output}));
        }
        if action=="flowTessellateResolve"{
            let original=args.as_ref().ok_or_else(||Fault::from("flow-tessellate-resolve-original-args-required"))?;
            let text=|key:&str|original.get(key).and_then(semio_framework_value::DslValue::as_str).filter(|value|!value.is_empty()).map(str::to_string);
            let(Some(window_id),Some(window_kind_id),Some(handle))=(text("windowId"),text("windowKindId"),text("handle"))else{return Err(Fault::from("flow-tessellate-resolve-address-required"))};
            let node_hash=original.get("nodeHash").and_then(semio_framework_value::DslValue::as_u64).ok_or_else(||Fault::from("flow-tessellate-resolve-node-hash-required"))?;
            let tolerance=original.get("tolerance").and_then(semio_framework_value::DslValue::as_f64).filter(|value|value.is_finite()&&*value>0.0).ok_or_else(||Fault::from("flow-tessellate-resolve-tolerance-required"))?;
            let Some(semio_framework_value::DslValue::Object(fields))=args.as_mut()else{return Err(Fault::from("flow-tessellate-resolve-object-required"))};
            let mut take=|key:&str|fields.iter_mut().find(|(name,_)|name==key).map(|(_,value)|std::mem::replace(value,semio_framework_value::DslValue::Null)).filter(|value|!matches!(value,semio_framework_value::DslValue::Null));
            let fault=take("fault");
            let output=take("output").unwrap_or(semio_framework_value::DslValue::Null);
            return Ok(FlowCommand::FlowTessellateResolve(flow_tessellate_resolve::FlowTessellateResolve{window_id,window_kind_id,node_hash,handle,tolerance,output,fault,original_input:None,input_valid:true}));
        }
        let args = args.as_ref();
        let args = args.cloned().unwrap_or(semio_framework_value::DslValue::Null);
        let str_arg = |keys: &[&str]| -> Option<String> { keys.iter().find_map(|key| args.get(key).and_then(|value| value.as_str()).map(str::to_string)) };
        let f64_arg = |keys: &[&str]| -> Option<f64> { keys.iter().find_map(|key| args.get(key).and_then(|value| value.as_f64())) };
        let u64_arg = |keys: &[&str]| -> Option<u64> { keys.iter().find_map(|key| args.get(key).and_then(|value| value.as_u64().or_else(|| value.as_f64().map(|number| number as u64)))) };
        let bool_arg = |keys: &[&str]| -> Option<bool> { keys.iter().find_map(|key| args.get(key).and_then(semio_framework_value::DslValue::as_bool)) };
        let string_list = |keys: &[&str]| -> Vec<String> {
            keys.iter()
                .find_map(|key| args.get(key).and_then(semio_framework_value::DslValue::as_array))
                .map_or_else(Vec::new, |items| items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect())
        };
        match action {
            "addComment" => Ok(FlowCommand::AddComment(add_comment::AddComment { text: str_arg(&["text"]) })),
            "addFrame" => Ok(FlowCommand::AddFrame(add_frame::AddFrame { text: str_arg(&["text"]) })),
            "addTemplate" => Ok(FlowCommand::AddTemplate(add_template::AddTemplate { template_id: str_arg(&["templateId", "template_id"]).unwrap_or_default() })),
            "addWidget" => Ok(FlowCommand::AddWidget(add_widget::AddWidget {
                kind: str_arg(&["kind"]).unwrap_or_else(|| "inputSlider".into()),
                neuron_kind: str_arg(&["neuronKind", "neuron_kind"]),
                x: f64_arg(&["x"]),
                y: f64_arg(&["y"]),
                label: str_arg(&["label"]),
                action: str_arg(&["action"]),
                format: str_arg(&["format"]),
            })),
            "removeWidget" => Ok(FlowCommand::RemoveWidget(remove_widget::RemoveWidget { widget_id: str_arg(&["widgetId", "widget_id", "id"]).unwrap_or_default() })),
            "duplicateWidget" => Ok(FlowCommand::DuplicateWidget(duplicate_widget::DuplicateWidget { widget_id: str_arg(&["widgetId", "widget_id", "id"]).unwrap_or_default() })),
            "deleteSelection" => Ok(FlowCommand::DeleteSelection(delete_selection::DeleteSelection {})),
            "disconnect" => Ok(FlowCommand::Disconnect(disconnect::Disconnect { synapse_id: str_arg(&["synapseId", "synapse_id", "id"]).unwrap_or_default() })),
            "connectMediaPorts" => Ok(FlowCommand::ConnectMediaPorts(connect_media_ports::ConnectMediaPorts {
                source_node_id: str_arg(&["sourceNodeId", "source_node_id"]).unwrap_or_default(),
                source_port_id: str_arg(&["sourcePortId", "source_port_id"]).unwrap_or_default(),
                target_node_id: str_arg(&["targetNodeId", "target_node_id"]).unwrap_or_default(),
                target_port_id: str_arg(&["targetPortId", "target_port_id"]).unwrap_or_default(),
            })),
            "moveMediaNode" => Ok(FlowCommand::MoveMediaNode(move_media_node::MoveMediaNode { node_id: str_arg(&["nodeId", "node_id", "id"]).unwrap_or_default(), x: f64_arg(&["x"]).unwrap_or(0.0), y: f64_arg(&["y"]).unwrap_or(0.0) })),
            "reorganize" => Ok(FlowCommand::Reorganize(reorganize::Reorganize {})),
            "patchFlowWidgets" => Ok(FlowCommand::PatchFlowWidgets(patch_flow_widgets::PatchFlowWidgets {
                widget_ids: string_list(&["widgetIds", "widget_ids", "ids"]),
                field: str_arg(&["field"]).unwrap_or_default(),
                value: str_arg(&["value"]).or_else(|| f64_arg(&["value"]).map(|number| number.to_string())).unwrap_or_default(),
            })),
            "renameFlowWidget" => Ok(FlowCommand::RenameFlowWidget(rename_flow_widget::RenameFlowWidget { old_id: str_arg(&["oldId", "old_id", "id"]).unwrap_or_default(), value: str_arg(&["value", "name"]).unwrap_or_default() })),
            "nodeGraphEdit" => Ok(FlowCommand::NodeGraphEdit(node_graph_edit::NodeGraphEdit { operations: node_graph_edit::operations_from_action(&args)? })),
            "spotlightCommit" => Ok(FlowCommand::SpotlightCommit(spotlight_commit::SpotlightCommit { operations: node_graph_edit::operations_from_action(&args)? })),
            "setActiveExample" => Ok(FlowCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: str_arg(&["exampleId", "example_id"]).unwrap_or_default() })),
            "flowArtifactSync" => Ok(FlowCommand::FlowArtifactSync(artifact_access::FlowArtifactSync { run: str_arg(&["run", "widgetId"]).unwrap_or_default() })),
            "flowArtifactAnswer" => Ok(FlowCommand::FlowArtifactAnswer(artifact_access::FlowArtifactAnswer {
                request_id: str_arg(&["requestId"]).unwrap_or_default(),
                ok: bool_arg(&["ok"]).unwrap_or(false),
                value: args.get("value").map(semio_framework_pack_json::to_json_string).unwrap_or_default(),
                code: args.get("error").and_then(|error| error.get("code")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string(),
                reason: args.get("error").and_then(|error| error.get("reason")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string(),
                progress: args.get("progress").map(semio_framework_pack_json::to_json_string).unwrap_or_default(),
            })),
            "flowRunOutput" => Ok(FlowCommand::FlowRunOutput(artifact_access::FlowRunOutput { widget_id: str_arg(&["widgetId", "widget_id", "id"]).unwrap_or_default() })),
            "flowArtifactChoose" => Ok(FlowCommand::FlowArtifactChoose(artifact_access::FlowArtifactChoose {
                widget_id: str_arg(&["widgetId"]).unwrap_or_default(),
                field: str_arg(&["field"]).unwrap_or_default(),
                value: str_arg(&["value"]).or_else(|| args.get("value").map(semio_framework_pack_json::to_json_string)).unwrap_or_default(),
            })),
            "flowArtifactRelease" => Ok(FlowCommand::FlowArtifactRelease(artifact_access::FlowArtifactRelease { widget_id: str_arg(&["widgetId"]).unwrap_or_default() })),
            "evaluate" => Ok(FlowCommand::Evaluate(evaluate::Evaluate {})),
            "flowEvalCancel" => Ok(FlowCommand::FlowEvalCancel(flow_eval_cancel::FlowEvalCancel {})),
            "focusSelection" => Ok(FlowCommand::FocusSelection(focus_selection::FocusSelection {})),
            "nodeGraphViewport" => Ok(FlowCommand::NodeGraphViewport(node_graph_viewport::NodeGraphViewport {
                viewport: match args.get("viewport").cloned() {
                    None => semio_os_kernel::Viewport2d::default(),
                    Some(value) => semio_framework_value::FromValue::from_value(value).map_err(|error| Fault::from(format!("invalid nodeGraphViewport viewport: {error}")))?,
                },
            })),
            "setLodMode" => Ok(FlowCommand::SetLodMode(set_lod_mode::SetLodMode { value: str_arg(&["value", "mode"]).unwrap_or_default() })),
            "setProximityDistance" => Ok(FlowCommand::SetProximityDistance(set_proximity_distance::SetProximityDistance { value: f64_arg(&["value", "distance"]).unwrap_or_default() })),
            "setGridVisible" => Ok(FlowCommand::SetGridVisible(set_grid_visible::SetGridVisible { pressed: bool_arg(&["pressed", "value", "visible"]) })),
            "setGridSnapEnabled" => Ok(FlowCommand::SetGridSnapEnabled(set_grid_snap_enabled::SetGridSnapEnabled { pressed: bool_arg(&["pressed", "value", "enabled"]) })),
            "setGridFactor" => Ok(FlowCommand::SetGridFactor(set_grid_factor::SetGridFactor { value: f64_arg(&["value", "factor"]).unwrap_or_default() })),
            "contextMenuAt" => Ok(FlowCommand::ContextMenuAt(context_menu_at::ContextMenuAt { id: str_arg(&["id"]).unwrap_or_default() })),
            "setPreviewOff" => Ok(FlowCommand::SetPreviewOff(set_preview_off::SetPreviewOff { ids: string_list(&["ids", "widgetIds", "widget_ids"]), value: bool_arg(&["value", "off"]).unwrap_or(false) })),
            "setPreviewOutlinePage" => {
                let offset = args.get("offset").and_then(semio_framework_value::DslValue::as_f64).and_then(set_preview_outline_page::page_offset).ok_or_else(|| Fault::from("flow-preview-outline-offset-invalid"))?;
                let anchor = str_arg(&["anchor"]).filter(|anchor| anchor.len() <= FLOW_STORE_MAX_TEXT_BYTES).ok_or_else(|| Fault::from("flow-preview-outline-anchor-invalid"))?;
                Ok(FlowCommand::SetPreviewOutlinePage(set_preview_outline_page::SetPreviewOutlinePage { offset, anchor }))
            },
            "setPreviewMesh" => Ok(FlowCommand::SetPreviewMesh(set_preview_mesh::SetPreviewMesh { display: str_arg(&["display"]), quality: str_arg(&["quality"]) })),
            "openSpotlight" => Ok(FlowCommand::OpenSpotlight(open_spotlight::OpenSpotlight {})),
            "replaceImage" => Ok(FlowCommand::ReplaceImage(replace_image::ReplaceImage { id: str_arg(&["id", "widgetId", "widget_id"]).unwrap_or_default() })),
            "setCatalogueSections" => Ok(FlowCommand::SetCatalogueSections(set_catalogue_sections::SetCatalogueSections { sections_json: str_arg(&["sectionsJson", "sections_json"]).or_else(|| args.get("sections").map(semio_framework_pack_json::to_json_string)).unwrap_or_else(|| "[]".into()) })),
            "setClusterView" => Ok(FlowCommand::SetClusterView(set_cluster_view::SetClusterView { view_json: args.get("view").map(semio_framework_pack_json::to_json_string).unwrap_or_default() })),
            "addGeneration" => Ok(FlowCommand::AddGeneration(add_generation::AddGeneration {})),
            "removeGeneration" => Ok(FlowCommand::RemoveGeneration(remove_generation::RemoveGeneration { id: str_arg(&["id"]).unwrap_or_default() })),
            "selectGeneration" => Ok(FlowCommand::SelectGeneration(select_generation::SelectGeneration { id: str_arg(&["id"]).unwrap_or_default() })),
            "renameGeneration" => Ok(FlowCommand::RenameGeneration(rename_generation::RenameGeneration { id: str_arg(&["id"]).unwrap_or_default(), name: str_arg(&["name", "value"]).unwrap_or_default() })),
            "updateGenerationValues" => Ok(FlowCommand::UpdateGenerationValues(update_generation_values::UpdateGenerationValues {
                generation_id: str_arg(&["generationId", "generation_id"]),
                question_id: str_arg(&["questionId", "question_id"]).unwrap_or_default(),
                field_index: args.get("fieldIndex").filter(|value| !matches!(value, semio_framework_value::DslValue::Null))
                    .map(|value| crate::playbook::generation_field_index(value).ok_or_else(|| Fault::from("Invalid generation field index"))).transpose()?,
                value: args.get("value").cloned().unwrap_or(semio_framework_value::DslValue::Null),
            })),
            "exportGraph" => Ok(FlowCommand::ExportGraph(export_graph::ExportGraph { format: str_arg(&["format"]).unwrap_or_else(|| "json".into()) })),
            "importGraphRequest" => Ok(FlowCommand::ImportGraphRequest(import_graph_request::ImportGraphRequest {})),
            "importGraph" => Ok(FlowCommand::ImportGraph(import_graph::ImportGraph { name: str_arg(&["name", "filename"]).unwrap_or_default(), payload: str_arg(&["payload", "contents"]).unwrap_or_default() })),
            "flowEvalTick" => Ok(FlowCommand::FlowEvalTick(flow_eval_tick::FlowEvalTick {
                window_id: str_arg(&["windowId", "window_id"]).unwrap_or_else(|| FLOW_PLAY_WINDOW_MAIN.into()),
                window_kind_id: str_arg(&["windowKindId", "window_kind_id"]).unwrap_or_else(|| FLOW_PLAY_WINDOW_MAIN.into()),
            })),
            "setContributions" => Ok(FlowCommand::SetContributions(set_contributions::SetContributions {
                json: str_arg(&["json"]).unwrap_or_default(),
                page: u64_arg(&["page"]).unwrap_or_default(),
                page_count: u64_arg(&["pageCount", "page_count"]).unwrap_or(1),
            })),
            other => Err(Fault::from(format!(
                "action '{other}' is not a framework-reserved action (history/clipboard/revert/filter/noteShellCommand) — \
                 app actions are dispatched exclusively through the typed command channel now (see `dispatch_typed_command`)"
            ))),
        }
    }

    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: `deleteSelection`/`focusSelection`/
    /// `nodeGraphEdit`/`spotlightCommit` read the "graph" interaction domain directly (bypassing the
    /// `app_commands!`-generated `dispatch`, whose per-row `$module::handle(payload, doc, cfg, session)`
    /// signature is framework-fixed and has no `interaction` slot) — mirrors `space`'s equivalent routing.
    fn handle(
        command: &FlowCommand,
        doc: &ArtifactView<'_, FlowSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<FlowMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        if FLOW_CHILD_GROUP_TOOL_IDS.contains(&command.command_id())
            || FLOW_HOST_ONLY_TOOL_IDS.contains(&command.command_id())
            || FLOW_GRAPH_OPERATION_TOOL_IDS.contains(&command.command_id())
            || FLOW_DIRECT_STORE_TOOL_IDS.contains(&command.command_id())
            || FLOW_GRAPH_EXCHANGE_TOOL_IDS.contains(&command.command_id())
        {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("flow.retained.legacy-dispatch"), "Flow retained routes execute only through their exact app-owned job factory"));
        }
        let mut session = FlowEvalSession::new();
        let emitted = match command {
            FlowCommand::DeleteSelection(payload) => delete_selection::apply(payload, doc, cfg, &mut session, interaction),
            FlowCommand::FocusSelection(payload) => focus_selection::apply(payload, doc, cfg, &mut session, interaction),
            _ => command.dispatch(doc, cfg, &mut session),
        };
        session.retire_cold();
        emitted
    }

    /// 📋️ Flow nodes travel as a Flow fragment, so a copy pastes into any Flow document.
    fn clipboard_media_type() -> Option<semio_plugin::MediaType> {
        Some(semio_plugin::MediaType { class: semio_plugin::MediaClass::Computation, form: semio_plugin::MediaForm::Flow })
    }

    fn copy_fragment(doc: &ArtifactView<'_, FlowSnapshot>, _cfg: &ConfigView<'_, NoConfig>, interaction: &InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        use semio_plugin::kernel::{ClipboardError, ClipboardFragment};
        let (nodes, edges) = flow_graph_selection_domains(&interaction.selection(FLOW_INTERACTION_GRAPH).ids);
        let (path, nodes, _) = flow_level_selection(&nodes, &edges);
        let content = doc.children.typed_read::<SemioFlowSnapshot>("content", &doc.snapshot.content.child_id).map_err(ClipboardError::Refused)?;
        let body = level_body(&content, &path).ok_or(ClipboardError::EmptySelection)?;
        let fragment = copy_nodes(&body, &nodes).map(without_boundaries).filter(|fragment| !fragment.nodes.is_empty()).ok_or(ClipboardError::EmptySelection)?;
        Ok(ClipboardFragment {
            schema: FLOW_CLIPBOARD_SCHEMA.into(),
            media_type: semio_plugin::MediaType { class: semio_plugin::MediaClass::Computation, form: semio_plugin::MediaForm::Flow },
            dsl_text: clipboard_text(&fragment),
            pack_bytes: None,
            source_app: FLOW_PLAY_APP_ID.into(),
            label: format!("{} nodes / Knoten", fragment.nodes.len()),
        })
    }

    fn cut_emit(doc: &ArtifactView<'_, FlowSnapshot>, cfg: &ConfigView<'_, NoConfig>, interaction: &InteractionView<'_>) -> Emit<FlowMutation, NoConfigMutation, Self::DraftMutation> {
        let (nodes, edges) = flow_graph_selection_domains(&interaction.selection(FLOW_INTERACTION_GRAPH).ids);
        let (path, nodes, _) = flow_level_selection(&nodes, &edges);
        let child_id = &doc.snapshot.content.child_id;
        let Ok(content) = doc.children.typed_read::<SemioFlowSnapshot>("content", child_id) else { return Emit::default() };
        if !path.is_empty() {
            let session = FlowEvalSession::new();
            let seed = doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str());
            let operations = [FlowNodeGraphEditOp::Level { path: path.clone() }, FlowNodeGraphEditOp::Delete { node_ids: nodes, synapse_ids: Vec::new() }];
            let emitted = level_edit_emit(child_id, &content, &main::config::current(cfg), &session, &path, seed, &operations);
            session.retire_cold();
            return emitted.map_or_else(|_| Emit::default(), |emitted| Emit { child_preparations: emitted.child_preparations, ui_scope: emitted.ui_scope, ..Default::default() });
        }
        let mut edit = ContentEdit::new((*content).clone());
        edit.remove(&nodes, &[]);
        let emitted = flow_content_leaves_emit(child_id, edit.leaves);
        Emit { child_preparations: emitted.child_preparations, ui_scope: emitted.ui_scope, ..Default::default() }
    }

    fn paste_emit(doc: &ArtifactView<'_, FlowSnapshot>, cfg: &ConfigView<'_, NoConfig>, fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement) -> Result<Emit<FlowMutation, NoConfigMutation, Self::DraftMutation>, semio_plugin::kernel::ClipboardError> {
        use semio_plugin::kernel::ClipboardError;
        let copied = clipboard_fragment(&fragment.dsl_text).ok_or_else(|| ClipboardError::ParseFailed("the clipboard holds no copied Flow nodes".into()))?;
        let child_id = &doc.snapshot.content.child_id;
        let content = doc.children.typed_read::<SemioFlowSnapshot>("content", child_id).map_err(ClipboardError::Refused)?;
        let at = placement.position.map(|_| {
            let corner = copied.nodes.iter().fold((f64::INFINITY, f64::INFINITY), |(x, y), node| (x.min(node.position.x), y.min(node.position.y)));
            let shift = placement.point_translation(copied.nodes.iter().map(|node| [node.position.x, node.position.y, 0.0]), [0.0; 3]);
            (corner.0 + shift[0], corner.1 + shift[1])
        });
        let seed = doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str());
        let config = main::config::current(cfg);
        let path = config.cluster_view().path;
        if !path.is_empty() && level_body(&content, &path).is_some() {
            let (x, y) = at.unwrap_or_else(|| copied.nodes.iter().fold((f64::INFINITY, f64::INFINITY), |(x, y), node| (x.min(node.position.x + FLOW_PASTE_STEP), y.min(node.position.y + FLOW_PASTE_STEP))));
            let session = FlowEvalSession::new();
            let operations = [FlowNodeGraphEditOp::Level { path: path.clone() }, FlowNodeGraphEditOp::Paste { text: fragment.dsl_text.clone(), x, y }];
            let emitted = level_edit_emit(child_id, &content, &config, &session, &path, seed, &operations);
            session.retire_cold();
            let emitted = emitted.map_err(|fault| ClipboardError::ParseFailed(format!("{fault:?}")))?;
            return Ok(Emit { child_preparations: emitted.child_preparations, ui_scope: emitted.ui_scope, ..Default::default() });
        }
        let mut edit = ContentEdit::new((*content).clone());
        edit.paste(&without_boundaries(copied), at);
        edit.replica_unique(&content, seed);
        let emitted = flow_content_leaves_emit(child_id, edit.leaves);
        Ok(Emit { child_preparations: emitted.child_preparations, ui_scope: emitted.ui_scope, ..Default::default() })
    }

    /// 🕹️ `graph`'s `HierarchyProvider::Topology`: every widget/synapse is registered at its own
    /// granularity, every one a root — the outer widget list has no real parent/child membership (a
    /// `Widget::Cluster`'s own `tree` is a private, self-contained nested sub-graph, not exposed at this
    /// domain), so this deliberately does NOT declare transitive hover/selection (see `🔖️Manifest`'s
    /// `.interaction(...)` doc comment for why that diverges from the ticket's headline example).
    /// `Topology` (rather than `Flat`) is still the right choice purely for the pruning it buys:
    /// `validate_state` drops stale ids of a domain it has membership info for, and `Flat` domains are
    /// skipped entirely (see the design doc's `HierarchyProvider::Flat` note). "handle" targets have no
    /// persisted document data to register — see `flow_graph_selection_domains`'s doc comment.
    fn interaction_topology(doc: &ArtifactView<'_, FlowSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        let mut domains = std::collections::BTreeMap::new();
        let Ok(composed) = crate::flow_composed_snapshot(doc.snapshot, &doc.children) else {
            domains.insert(FLOW_INTERACTION_GRAPH.to_string(), DomainTopology { ordered: Vec::new() });
            return InteractionTopology { domains };
        };
        let live = composed.to_host_snapshot();
        let mut ordered: Vec<TopologyNode> = live.widgets.iter().map(|widget| TopologyNode { id: flow_graph_node_target_id(crate::schema::widget_id(widget)), granularity: "node".into(), parent: None }).collect();
        ordered.extend(live.synapses.iter().map(|synapse| TopologyNode { id: flow_graph_edge_target_id(&synapse.id), granularity: "edge".into(), parent: None }));
        for widget in &live.widgets {
            if let semio_framework_artifact_flow_flow::Widget::Cluster { id, tree, .. } = widget {
                level_topology(&format!("{id}{FLOW_LEVEL_SEPARATOR}"), tree, &mut ordered);
            }
        }
        live.retire_cold();
        if let Ok(content) = doc.children.typed_read::<SemioFlowSnapshot>("content", &doc.snapshot.content.child_id) {
            ordered.extend(content.nodes.iter().filter(|node| is_annotation_node(node)).map(|node| TopologyNode { id: flow_graph_node_target_id(&node.id), granularity: "node".into(), parent: None }));
        }
        domains.insert(FLOW_INTERACTION_GRAPH.to_string(), DomainTopology { ordered });
        InteractionTopology { domains }
    
})())
}

    /// ✅️ `selectAll` reaches the level the selection sits in, the document's own graph when nothing inside a cluster is selected.
    fn interaction_select_all(doc: &ArtifactView<'_, FlowSnapshot>, _view: Option<&semio_framework::ViewModel>, domain_id: &str, selected: &[String]) -> Option<Vec<String>> {
        let snapshot = doc.snapshot;
        if domain_id != FLOW_INTERACTION_GRAPH {
            return None;
        }
        use semio_framework_artifact_flow_flow::FlowSnapshotSource as _;
        let source = snapshot.read_source().ok()?;
        let (nodes, edges) = flow_graph_selection_domains(selected);
        let of_edges = nodes.is_empty() && !edges.is_empty();
        let (path, ..) = flow_level_selection(&nodes, &edges);
        let prefix: String = path.iter().map(|step| format!("{step}{FLOW_LEVEL_SEPARATOR}")).collect();
        let targets: Vec<String> = match cluster_tree(source.widgets(), &path) {
            Some(tree) if of_edges => tree.synapses.iter().map(|synapse| flow_graph_edge_target_id(&format!("{prefix}{}", synapse.id))).collect(),
            Some(tree) => tree.neurons.iter().map(|neuron| flow_graph_node_target_id(&format!("{prefix}{}", neuron.id))).collect(),
            None if of_edges => source.synapses().iter().map(|synapse| flow_graph_edge_target_id(&synapse.id)).collect(),
            None => source.widgets().iter().map(|widget| flow_graph_node_target_id(crate::schema::widget_id(widget))).collect(),
        };
        Some(targets)
    }

    /// 🧵️ Arms a `flowEvalTick` chain for every ATTACHED main window whose evaluation the snapshot
    /// still owes — covers every mutation path (edits, undo/redo, example load, remote operations) in
    /// one place.
    ///
    /// 🔒️ The probe runs against the app instance's RETAINED session, never a throwaway one. A
    /// throwaway session has an empty tick latch by construction, so every host refresh answered
    /// "nothing owes a hop yet" and minted another one for the identical snapshot: 2015 ×
    /// `transient read registry is busy or exhausted` in ~3 s and the shell down with it, measured on
    /// :6016 (ticket 26/09/18 §5.3). Latches of windows that have left the roster are dropped here,
    /// because a detached window's latch can never be discharged by a hop.
    fn pending_effects(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &semio_plugin::ArtifactPendingView<'_, FlowSnapshot>, cfg: &ConfigView<'_, NoConfig>, view: Option<&semio_plugin::ViewModel>) -> Vec<Effect> {
        let windows: Vec<(String, String)> = view
            .map(|view| view.window_instances.iter().filter(|window| window.window_kind_id == FLOW_PLAY_WINDOW_MAIN).map(|window| (window.id.clone(), window.window_kind_id.clone())).collect())
            .unwrap_or_default();
        if windows.is_empty() {
            return Vec::new();
        }
        let config = main::config::current(cfg);
        let Ok(composed) = crate::flow_composed_snapshot(doc.snapshot, &doc.children) else { return Vec::new() };
        owner
            .with_mut::<FlowInstanceOperationOwner, _>(|instance| {
                instance.with_session(|session| {
                    let live: Vec<&str> = windows.iter().map(|(id, _)| id.as_str()).collect();
                    let mut cursor = 0;
                    while !matches!(session.retain_window_tick_latches(&live, &mut cursor, cold_grant()).expect("flow cold session grant"), semio_framework_value::RetainedCloneStep::Complete(_)) {}
                    let generation = doc.provisional_generation();
                    let (peers, revision) = (doc.peer_overlay(), doc.render_operation().canonical_base_revision);
                    let (moved, holding) = flow::artifact_nodes::ephemeral::with_memory(session.instance_identity(), |memory| (memory.provisional_generation != generation || memory.peer_overlay != peers || (memory.holding && memory.base_revision != revision), memory.holding));
                    if moved || (holding && !session.evaluation_halted()) {
                        let mut effects = Vec::new();
                        let mut armed = 0;
                        for (window_id, window_kind_id) in &windows {
                            if moved {
                                session.note_window_tick_outcome(window_id, true, cold_grant()).expect("flow cold session grant");
                            }
                            if session.arm_owed_window_tick(window_id, cold_grant()).expect("flow cold session grant").0 {
                                armed += 1;
                                effects.push(crate::editor::flow::commands::flow_eval_tick::eval_tick_effect(window_id, window_kind_id));
                            }
                        }
                        if armed == windows.len() {
                            flow::artifact_nodes::ephemeral::with_memory(session.instance_identity(), |memory| {
                                memory.provisional_generation = generation;
                                memory.peer_overlay = peers;
                                memory.base_revision = revision;
                            });
                        }
                        return effects;
                    }
                    let sync = artifact_access::pending_sync(&composed, session);
                    let tolerance = semio_os_flow_preview::preview_quality_tolerance(&config.preview_quality, false);
                    if session.preview_tessellate_tolerance().is_some_and(|noted| noted != tolerance) {
                        for (window_id, _) in &windows {
                            session.note_window_tick_outcome(window_id, true, cold_grant()).expect("flow cold session grant");
                        }
                    }
                    windows.iter().flat_map(|(window_id, window_kind_id)| match evaluate::evaluate_result(&composed, &config, session, window_id, window_kind_id) { Ok(emit) => emit.effects, Err(fault) => vec![Effect::Notify { message: fault.message }] }).chain(sync).collect::<Vec<Effect>>()
                })
            })
            .unwrap_or_default()
    }

    fn linked_render_window<'a>(body_key: &str, view_state: &'a semio_plugin::ViewModel) -> Option<&'a str> {
        (body_key == FLOW_PLAY_BODY_PREVIEW).then(|| view_state.window_instances.iter().find(|window| window.window_kind_id == FLOW_PLAY_WINDOW_MAIN).map(|window| window.id.as_str())).flatten()
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, FlowSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let config = main::config::current(cfg);
        let transient = main::transient::FlowWindowTransient::default();
        let labels = flow_play_labels(view_state);
        let render=|source:&dyn semio_framework_artifact_flow_flow::FlowSnapshotSource,session:&mut FlowEvalSession| match body_key {
            FLOW_PLAY_BODY_MAIN => main::render_source(source, &main::annotations_of(doc.snapshot, &doc.children), &config, session, &[], view_state.locale).map(semio_plugin::built_to_component_tree),
            FLOW_PLAY_BODY_COMPILED => compiled::render_source(source, &config, session, view_state.locale).map(semio_plugin::built_to_component_tree),
            FLOW_PLAY_BODY_PREVIEW => shape_preview::render_source(source, &main::config::from_snapshot(doc.linked_window_config()), &[], None, session, view_state.locale).map(semio_plugin::built_to_component_tree),
            FLOW_PLAY_BODY_GENERATIONS => generations::render(&transient, view_state.locale, view_state.terminology, &semio_plugin::TreeWindows::for_body(view_state, FLOW_PLAY_BODY_GENERATIONS))
                .map(semio_plugin::built_to_component_tree),
            FLOW_PLAY_BODY_GENERATE_FORM => form::render_source(source, &config, &transient, labels).map(semio_plugin::built_to_component_tree),
            FLOW_PLAY_BODY_GENERATE_PREVIEW => preview::render(&transient, view_state.locale).map(semio_plugin::built_to_component_tree),
            FLOW_PLAY_BODY_ARTIFACT => document_panel::render_live(source, &main::annotations_of(doc.snapshot, &doc.children), view_state.locale, labels, &semio_plugin::TreeWindows::for_body(view_state, FLOW_PLAY_BODY_ARTIFACT)).map(semio_plugin::built_to_component_tree),
            FLOW_PLAY_BODY_CATALOGUE => catalogue_panel::render(&config, labels, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, FLOW_PLAY_BODY_CATALOGUE), source.widgets()).map(semio_plugin::built_to_component_tree),
            FLOW_PLAY_BODY_INSPECTOR => inspection_panel::render(source, &main::annotations_of(doc.snapshot, &doc.children), session, &flow::artifact_nodes::ephemeral::with_memory(session.instance_identity(), |memory| memory.selection.clone()), labels, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, FLOW_PLAY_BODY_INSPECTOR)).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        };
        if let Some(instance)=doc.instance(){
            return instance.with_original_mut::<FlowInstanceOperationOwner,_>(|owner|owner.with_scene_session(doc,|source,session|render(source,session)))
                .map_err(|error|semio_plugin::PluginAssemblyError::new("flow.eval-session-owner",error.primary.message()))?
                .flatten().unwrap_or_else(||Err(semio_plugin::PluginAssemblyError::new("flow.content-pending","Flow execution scene is still being prepared")));
        }
        let source=doc.snapshot.read_source().map_err(|error|semio_plugin::PluginAssemblyError::new("flow.source",error.into_message()))?;
        let mut session=FlowEvalSession::new();let rendered=render(&source,&mut session);session.retire_cold();rendered
    }

    fn render_with_request_context(
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, FlowSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree>=(||{
        let config = main::config::current(cfg);
        let transient = main::transient::current(transient);
        let (graph_selection, _) = flow_graph_selection_domains(&interaction.selection(FLOW_INTERACTION_GRAPH).ids);

        owner
            .with_original_mut::<FlowInstanceOperationOwner, _>(|owner| {
                owner.with_scene_session(doc,|source,session| {
                    flow::artifact_nodes::ephemeral::with_memory(session.instance_identity(), |memory| memory.selection = graph_selection.clone());
                    match body_key {
                    FLOW_PLAY_BODY_MAIN => main::render_source(source, &main::annotations_of(doc.snapshot, &doc.children), &config, session, &graph_selection, view_state.locale).map(semio_plugin::built_to_component_tree),
                    FLOW_PLAY_BODY_COMPILED => compiled::render_source(source, &config, session, view_state.locale).map(semio_plugin::built_to_component_tree),
                    FLOW_PLAY_BODY_PREVIEW => shape_preview::render_source(source, &main::config::from_snapshot(doc.linked_window_config()), &graph_selection, Some((&transient.preview_outline_anchor, transient.preview_outline_offset)), session, view_state.locale).map(semio_plugin::built_to_component_tree),
                    FLOW_PLAY_BODY_GENERATIONS => {
                        generations::render(&transient, view_state.locale, view_state.terminology, &semio_plugin::TreeWindows::for_body(view_state, FLOW_PLAY_BODY_GENERATIONS))
                            .map(semio_plugin::built_to_component_tree)
                    }
                    FLOW_PLAY_BODY_GENERATE_FORM => form::render_source(source, &config, &transient, flow_play_labels(view_state)).map(semio_plugin::built_to_component_tree),
                    FLOW_PLAY_BODY_GENERATE_PREVIEW => preview::render(&transient, view_state.locale).map(semio_plugin::built_to_component_tree),
                    FLOW_PLAY_BODY_ARTIFACT => document_panel::render_live(source, &main::annotations_of(doc.snapshot, &doc.children), view_state.locale, flow_play_labels(view_state), &semio_plugin::TreeWindows::for_body(view_state, FLOW_PLAY_BODY_ARTIFACT)).map(semio_plugin::built_to_component_tree),
                    FLOW_PLAY_BODY_CATALOGUE => {
                        catalogue_panel::render(&config, flow_play_labels(view_state), view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, FLOW_PLAY_BODY_CATALOGUE), source.widgets()).map(semio_plugin::built_to_component_tree)
                    }
                    FLOW_PLAY_BODY_INSPECTOR => inspection_panel::render(source, &main::annotations_of(doc.snapshot, &doc.children), session, &graph_selection, flow_play_labels(view_state), view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, FLOW_PLAY_BODY_INSPECTOR)).map(semio_plugin::built_to_component_tree),
                    _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
                    }
                })
            })
            ?
            .flatten().transpose().map_err(Into::into)

        })();
        rendered
        }

    fn window_measures(_doc: &ArtifactView<'_, FlowSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let Some(window_id) = view_state.window_id.clone() else { return HashMap::new() };
        let is_main = view_state.window_instances.iter().any(|window| window.id == window_id && window.window_kind_id == FLOW_PLAY_WINDOW_MAIN);
        if !is_main {
            return HashMap::new();
        }
        let config = main::config::current(cfg);
        HashMap::from([(window_id, main::window_measures(&config, flow_play_labels(view_state)))])
    }

    fn context_menu(request: &ContextMenuRequest, doc: &ArtifactView<'_, FlowSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        let config=main::config::current(cfg);
        let render=|source:&dyn semio_framework_artifact_flow_flow::FlowSnapshotSource|flow_context_menu_items(registry,source,&config,flow_play_labels(view_state),view_state,request.surface.as_ref());
        if let Some(instance)=doc.instance(){return instance.with_original_mut::<FlowInstanceOperationOwner,_>(|owner|owner.with_scene_session(doc,|source,_|render(source))).ok().flatten().flatten().unwrap_or_default()}
        doc.snapshot.read_source().map(|source|render(&source)).unwrap_or_default()
    }
}
//#endregion 🔖️FlowPlayApp

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this editor leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<super::FlowPlayApp>>(crate::editor::flow::create_flow_app).await;
    }
}
