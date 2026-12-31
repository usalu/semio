//! 🌊️ Flow play app — the main node-graph window: the editable flow canvas.

use crate::editor::flow::modes::edit::windows::main::config::FlowMainWindowConfig;
use crate::editor::flow::editor_vocabulary::{FLOW_GRAPH_EDGE_TARGET_PREFIX, FLOW_GRAPH_HANDLE_TARGET_PREFIX, FLOW_GRAPH_NODE_TARGET_PREFIX, FLOW_INTERACTION_GRAPH, FLOW_PLAY_WINDOW_MAIN};
use crate::editor::flow::modes::edit::windows::main::options;
use crate::editor::flow::terminology::FlowPlayLabels;
use crate::FlowSnapshot;
use flow::{flow_backed_node_graph_extras, FlowEvalSession};
use semio_os_infinite_directed_presentation::DagHostSnapshot;
use semio_plugin::scene_surface;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowMeasure;
use semio_plugin::WindowOptions;
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;
use semio_os_kernel::Viewport2d;
use semio_ui_declaration::ui::{NodeGraphEdgeRecord, NodeGraphInteractionDomain, NodeGraphNodeRecord, NodeGraphPortRecord, NodeGraphScene};

//#region 🔖️Constants
pub const FLOW_PLAY_BODY_MAIN: &str = "flow.play.main";
const FLOW_PLAY_SURFACE_MAIN: &str = "flow.play.main";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::flow::create_flow_app`. `options.measures` stays
/// empty here on purpose: flow's measures are config-derived and rebuilt per frame by
/// [`window_measures`], not frozen into the manifest.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: FLOW_PLAY_WINDOW_MAIN.into(),
        label: LocalizedLabel::native("Flow", "Flow"),
        body_key: FLOW_PLAY_BODY_MAIN.into(),
        surface_kind: SurfaceKind::NodeGraph,
        icon_id: "flow-graph".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// 🎚️ The live chrome measures for this window, collected from its `☑️options/*` components.
pub fn window_measures(config: &FlowMainWindowConfig, labels: &FlowPlayLabels) -> Vec<WindowMeasure> {
    vec![options::lod::measure(config, labels), options::proximity::measure(config, labels), options::grid::measure(config, labels)]
}
//#endregion 🔖️Definition

//#region 🔖️Workflow
pub fn split_endpoint(endpoint: &str) -> (String, String) {
    endpoint.split_once('@').map_or_else(|| (endpoint.to_string(), "out".into()), |(node, port)| (node.to_string(), port.to_string()))
}

pub fn dag_host_snapshot_to_workflow(host_snapshot: &DagHostSnapshot) -> (Vec<NodeGraphNodeRecord>, Vec<NodeGraphEdgeRecord>) {
    let nodes: Vec<NodeGraphNodeRecord> = host_snapshot
        .nodes
        .iter()
        .map(|node| NodeGraphNodeRecord {
            id: node.id.clone(),
            label: Some(if node.name.is_empty() { node.id.clone() } else { node.name.clone() }),
            x: node.x,
            y: node.y,
            width: node.width,
            height: node.height,
            inputs: node.inputs().iter().filter(|port| port.visible).map(|port| NodeGraphPortRecord { id: port.id.clone(), label: Some(port.label.clone()), value_type: port.value_type.clone(), ..Default::default() }).collect(),
            outputs: node.outputs().iter().filter(|port| port.visible).map(|port| NodeGraphPortRecord { id: port.id.clone(), label: Some(port.label.clone()), value_type: port.value_type.clone(), ..Default::default() }).collect(),
            ..Default::default()
        })
        .collect();
    let edges: Vec<NodeGraphEdgeRecord> = host_snapshot
        .edges
        .iter()
        .map(|edge| {
            let (source_node_id, source_port_id) = split_endpoint(&edge.source);
            let (target_node_id, target_port_id) = split_endpoint(&edge.target);
            NodeGraphEdgeRecord { id: edge.id.clone(), source_node_id, source_port_id, target_node_id, target_port_id, label: None }
        })
        .collect();
    (nodes, edges)
}
//#endregion 🔖️Workflow

//#region 🔖️Render
pub fn render(snapshot: &FlowSnapshot, config: &FlowMainWindowConfig, session: &FlowEvalSession, selection: &[String], locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let live=snapshot.read_source().map_err(|error|semio_plugin::PluginAssemblyError::new("flow.source",error.into_message()))?;
    render_source(&live,"[]",config,session,selection,locale)
}

/// 💬️ The comments and frames of the composed content as the JSON array the canvas draws; none while the content is not composed.
pub fn annotations_of(snapshot: &FlowSnapshot, children: &semio_plugin::ChildContentView) -> String {
    children.typed_read::<semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot>("content",&snapshot.content.child_id).map_or_else(|_|"[]".into(),|content|semio_s_artifact_flow_flow_schema::annotations_json(&content))
}

/// 🪪️ The distinct name of every widget of `live`, in widget order: the canvas, its outline and the inspector say the same.
pub fn node_names(live:&dyn semio_framework_artifact_flow_flow::FlowSnapshotSource,locale:semio_plugin::Locale)->Vec<String>{
    let infos=flow::flow_neuron_kind_infos_ref();
    let shown=|widget:&semio_framework_artifact_flow_flow::Widget|{
        let (name,_,_)=semio_framework_artifact_flow_flow::widget_display_meta(widget,&infos);
        if name.is_empty(){semio_framework_artifact_flow_flow::widget_id_for(widget).to_string()}else{name}
    };
    flow::flow_node_names(live.widgets(),live.synapses(),&flow::catalogue::flow_text_surfaces(),Some(if locale==semio_plugin::Locale::De{"de"}else{"en"}),&shown)
}

/// 🫳️ The nodes whose shown value rests on a held one: every held node and all it feeds.
fn provisional_nodes(live:&dyn semio_framework_artifact_flow_flow::FlowSnapshotSource,session:&FlowEvalSession)->Vec<String>{
    let held:Vec<String>=flow::artifact_nodes::ephemeral::with_memory(session.instance_identity(),|memory|if memory.holding{memory.held_nodes.clone()}else{Vec::new()});
    if held.is_empty(){return held}
    semio_framework_artifact_flow_flow::FlowGraphIndex::new(live.widgets(),live.synapses()).reach(held)
}

/// ⏳️ `capabilities` also offering this editor's evaluation actions: cancel while nodes compute, evaluate again after a cancellation.
fn with_evaluation(capabilities:&str,halted:bool,provisional:&[String])->String{
    let provisional=serde_json::json!(provisional);
    format!(r#"{},"evaluation":{{"cancel":"flowEvalCancel","run":"evaluate","halted":{halted},"provisional":{provisional}}}}}"#,capabilities.trim_end_matches('}'))
}

/// 🚪️ `capabilities` also naming the level the surface is asked to step to.
fn with_open_level(capabilities:String,path:&[String])->String{
    let path=serde_json::json!(path);
    format!(r#"{},"openLevel":{path}}}"#,capabilities.strip_suffix('}').unwrap_or(&capabilities))
}

/// ⚠️ Why an output node cannot run, said beside its name on the canvas.
fn output_problem(widget:&semio_framework_artifact_flow_flow::Widget,locale:semio_plugin::Locale)->Option<String>{
    use flow::artifact_nodes::outputs::{catalogue,Refusal};
    use semio_framework_artifact_flow_flow::Widget;
    let refusal=match widget{
        Widget::OutputAction{action,..} if action.is_empty()=>Refusal::NoAction,
        Widget::OutputAction{action,..} if !catalogue().actions.iter().any(|known|known.id==*action)=>Refusal::UnknownAction,
        Widget::OutputExport{format,..} if !catalogue().formats.iter().any(|known|known.id==*format)=>Refusal::UnsupportedFormat,
        _=>return None,
    };
    let text=refusal.label("");
    Some(if locale==semio_plugin::Locale::De{text.de}else{text.en})
}

/// 🏷️ Names the ports an artifact node takes from its target's declaration, such as its fields and mutation arguments.
fn name_declared_ports(widgets:&[semio_framework_artifact_flow_flow::Widget],nodes:&mut [semio_ui_declaration::ui::NodeGraphNodeRecord],instance:u64,locale:semio_plugin::Locale){
    use flow::artifact_nodes::{ephemeral,ports};
    use semio_framework_artifact_flow_flow::Widget;
    for widget in widgets{
        let Widget::Neuron{id,neuron_kind,params,..}=widget else{continue};
        let (Some(kind),Some(descriptor))=(ports::Node::of(neuron_kind),ephemeral::descriptor(instance,id))else{continue};
        let mutation=params.get("@mutation").map(semio_framework_value::ToValue::to_value);
        let opened:Vec<String>=descriptor.fields.iter().map(|field|field.id.clone()).collect();
        let declared=ports::ports(kind,Some(&descriptor),mutation.as_ref().and_then(semio_framework_value::DslValue::as_str),&opened);
        for node in nodes.iter_mut().filter(|node|node.id==*id){
            for record in node.inputs.iter_mut().chain(node.outputs.iter_mut()){
                if let Some(port)=declared.iter().find(|port|port.id==record.id){record.label=Some(if locale==semio_plugin::Locale::De{port.label.de.clone()}else{port.label.en.clone()});}
            }
        }
    }
}

/// 📴️ Whether a widget is turned off; `None` for a widget that cannot be turned off.
fn turned_off(widget: &semio_framework_artifact_flow_flow::Widget) -> Option<bool> {
    use semio_framework_artifact_flow_flow::Widget;
    match widget {
        Widget::Cluster { params, .. } | Widget::Neuron { params, .. } => Some(semio_framework_artifact_flow_flow::neural::disables(params)),
        _ => None,
    }
}

/// 📴️ Whether the widget `id` is turned off; `None` for a widget that cannot be turned off.
pub fn widget_disabled(widgets: &[semio_framework_artifact_flow_flow::Widget], id: &str) -> Option<bool> {
    widgets.iter().find(|widget| semio_framework_artifact_flow_flow::widget_id_for(widget) == id).and_then(turned_off)
}

/// 📴️ One dimming mark per node that is turned off, or inactive because it reads from one.
fn disabled_marks(widgets: &[semio_framework_artifact_flow_flow::Widget], status_json: Option<&str>, locale: semio_plugin::Locale) -> Vec<semio_ui_declaration::ui::NodeGraphMark> {
    if !widgets.iter().any(|widget| turned_off(widget) == Some(true)) {
        return Vec::new();
    }
    let statuses = status_json.and_then(|json| serde_json::from_str::<serde_json::Value>(json).ok()).unwrap_or_default();
    widgets
        .iter()
        .filter_map(|widget| {
            let id = semio_framework_artifact_flow_flow::widget_id_for(widget);
            let (english, german) = if turned_off(widget) == Some(true) {
                ("Disabled", "Deaktiviert")
            } else if statuses[id]["status"] == "disabled" {
                ("Inactive: reads from a disabled node", "Inaktiv: liest von einem deaktivierten Knoten")
            } else {
                return None;
            };
            Some(semio_ui_declaration::ui::NodeGraphMark { target: id.to_string(), tone: semio_ui_declaration::ui::NodeGraphMarkTone::Muted, label: Some(semio_plugin::surface_name(locale, english, german).to_string()) })
        })
        .collect()
}

/// 🏞️ Renders the already retained execution source.
pub fn render_source(live:&dyn semio_framework_artifact_flow_flow::FlowSnapshotSource,annotations:&str,config:&FlowMainWindowConfig,session:&FlowEvalSession,selection:&[String],locale:semio_plugin::Locale)->UiAssemblyResult<BuiltNode>{
    let generation=flow::flow_extension_registry_generation();
    let infos=flow::flow_neuron_kind_infos_ref();
    let (mut nodes,edges)=dag_host_snapshot_to_workflow(&flow::FlowHost::project_dag_snapshot(live,&infos));
    let names=node_names(live,locale);
    let mut named=std::collections::BTreeMap::new();
    for(widget,name)in live.widgets().iter().zip(names){named.entry(semio_framework_artifact_flow_flow::widget_id_for(widget)).or_insert(name);}
    for node in &mut nodes{if let Some(name)=named.get(node.id.as_str()){node.label=Some(name.clone());}}
    name_declared_ports(live.widgets(),&mut nodes,session.instance_identity(),locale);
    flow::catalogue::flow_label_builtin_ports(&mut nodes, live.widgets(), if locale == semio_plugin::Locale::De { "de" } else { "en" });
    for widget in live.widgets(){if let Some(problem)=output_problem(widget,locale){let id=semio_framework_artifact_flow_flow::widget_id_for(widget);for node in nodes.iter_mut().filter(|node|node.id==id){node.label=Some(format!("{} — {problem}",node.label.take().unwrap_or_default()));}}}
    let viewport = Viewport2d { x: config.camera.x, y: config.camera.y, zoom: config.camera.zoom };
    let mut flow_extras=flow_backed_node_graph_extras(live,&config.lod_mode,config.proximity_distance,config.grid_visible,config.grid_snap_enabled,config.grid_factor,None);
    flow_extras.status_json=Some(session.status_json_for_snapshot(live));
    let current_infos=flow::flow_neuron_kind_infos_ref();
    let view = config.cluster_view();
    let picks = view.level_picks();
    flow_extras.eval_json=if generation==flow::flow_extension_registry_generation()&&infos.same_original(&current_infos){session.scene_eval_json_for_level(live,&infos,&picks,view.count,match locale{semio_plugin::Locale::En=>"en",semio_plugin::Locale::De=>"de"})}else{None};
    let preview_off_json = if config.preview_off_node_ids.is_empty() { None } else { serde_json::to_string(&config.preview_off_node_ids).ok() };
    let marks = disabled_marks(live.widgets(), flow_extras.status_json.as_deref(), locale);
    let scene = NodeGraphScene {
        editable: Some(true),
        interaction_domain: Some(NodeGraphInteractionDomain {
            id: FLOW_INTERACTION_GRAPH.into(),
            node_target_prefix: FLOW_GRAPH_NODE_TARGET_PREFIX.into(),
            edge_target_prefix: FLOW_GRAPH_EDGE_TARGET_PREFIX.into(),
            handle_target_prefix: FLOW_GRAPH_HANDLE_TARGET_PREFIX.into(),
        }),
        capabilities_json: flow_extras.capabilities_json.map(|capabilities|semio_s_artifact_flow_flow_schema::with_annotations(with_evaluation(&capabilities,session.evaluation_halted(),&provisional_nodes(live,session)),annotations)).map(|capabilities|if view.open{with_open_level(capabilities,&view.path)}else{capabilities}),
        lod_json: flow_extras.lod_json,
        host_snapshot_json: flow_extras.host_snapshot_json,
        eval_json: flow_extras.eval_json,
        status_json: flow_extras.status_json,
        selection: selection.to_vec(),
        preview_off_json,
        marks,
        ..NodeGraphScene::base(nodes, edges, viewport)
    };
    scene_surface(FLOW_PLAY_SURFACE_MAIN, ContractSurfaceKind::NodeGraph, &scene, semio_plugin::surface_name(locale, "Flow graph", "Flussgraph"), None)
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
