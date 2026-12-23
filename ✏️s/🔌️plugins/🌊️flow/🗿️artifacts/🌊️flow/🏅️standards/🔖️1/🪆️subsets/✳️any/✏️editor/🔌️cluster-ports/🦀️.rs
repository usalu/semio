//! 🔌️ A cluster's own inputs and outputs: the change of one port or of the loop mode, as the edit of the cluster node that keeps it.
//!
//! A port is a boundary node of the body. Its `channel` is the stable id every wire names; renaming writes its `label` only.

use crate::editor::flow::calls::reshape;
use crate::editor::flow::edit_rules::{free_node_id, replica_id, ContentEdit};
use flow::neural::{Atom, ColdRetire, Dictionary, Value as NeuralValue, INPUT_KIND, OUTPUT_KIND};
use semio_framework_artifact_flow_flow::{Widget, WidgetLayout};
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, FlowNode, PortRef, SemioFlowSnapshot};

/// 🔒️ The channels a loop mode reads by name; a port added under one of these names takes it as its id.
pub const RESERVED_CHANNELS: [&str; 5] = ["item", "index", "state", "keep", "again"];
const COLUMN_GAP: f64 = 220.0;
const ROW_GAP: f64 = 80.0;

/// 🔌️ One input or output of a cluster.
#[derive(Clone, Debug, PartialEq)]
pub struct ClusterPort {
    pub node: String,
    pub id: String,
    pub name: String,
    pub list: bool,
    order: f64,
}

/// 🎛️ One port change a menu or the inspector offers: the field and value to patch, its words, and whether a person types the value.
pub struct PortChange {
    pub field: String,
    pub value: String,
    pub english: String,
    pub german: String,
    pub typed: bool,
}

/// 📋️ Every port change the cluster running `tree` offers.
pub fn port_changes(tree: &flow::neural::Tree) -> Vec<PortChange> {
    let (inputs, outputs) = tree.contract();
    let change = |field: String, value: &str, english: String, german: String, typed: bool| PortChange { field, value: value.into(), english, german, typed };
    let mut changes = vec![change("port:add:input".into(), "", "Add input".into(), "Eingang hinzufügen".into(), false), change("port:add:output".into(), "", "Add output".into(), "Ausgang hinzufügen".into(), false)];
    for (side, english, german, channels) in [("input", "input", "Eingang", &inputs), ("output", "output", "Ausgang", &outputs)] {
        for (at, channel) in channels.iter().enumerate() {
            let (id, name) = (channel.name.as_str(), channel.label.as_deref().unwrap_or(&channel.name));
            let field = |change: &str| format!("port:{change}:{side}:{id}");
            changes.push(change(field("rename"), name, format!("Name of {english} {name}"), format!("Name von {german} {name}"), true));
            let list = channel.value_types.iter().any(|kind| kind == flow::neural::VALUE_TYPE_LIST);
            changes.push(if list { change(field("type"), "value", format!("Make {english} {name} a value"), format!("{german} {name} als Wert"), false) } else { change(field("type"), "list", format!("Make {english} {name} a list"), format!("{german} {name} als Liste"), false) });
            if at > 0 {
                changes.push(change(field("move"), &(at - 1).to_string(), format!("Move {english} {name} up"), format!("{german} {name} nach oben"), false));
            }
            if at + 1 < channels.len() {
                changes.push(change(field("move"), &(at + 1).to_string(), format!("Move {english} {name} down"), format!("{german} {name} nach unten"), false));
            }
            changes.push(change(field("remove"), "", format!("Remove {english} {name}"), format!("{german} {name} entfernen"), false));
        }
    }
    inputs.retire_cold();
    outputs.retire_cold();
    changes
}

/// 🔑️ Whether `field` of a cluster is one this module edits.
pub fn is_cluster_field(field: &str) -> bool {
    field == "mode" || field.starts_with("port:")
}

fn param<'a>(node: &'a FlowNode, key: &str) -> &'a str {
    node.params.iter().find(|param| param.key == key).map_or("", |param| param.value.as_str())
}

fn entries(node: &FlowNode) -> DslValue {
    semio_framework_pack_json::from_json_str(param(node, "params"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or(DslValue::Null)
}

fn boundary_kind(input: bool) -> &'static str {
    if input { INPUT_KIND } else { OUTPUT_KIND }
}

/// 📜️ The inputs or outputs of the cluster body `body`, in the order the cluster shows them.
pub fn cluster_ports(body: &SemioFlowSnapshot, input: bool) -> Vec<ClusterPort> {
    let mut ports: Vec<ClusterPort> = body
        .nodes
        .iter()
        .filter(|node| node.kind == "neuron" && param(node, "neuronKind") == boundary_kind(input))
        .enumerate()
        .map(|(at, node)| {
            let held = entries(node);
            let text = |key: &str| held.get(key).and_then(DslValue::as_str).map(str::to_string);
            let id = text("channel").unwrap_or_else(|| node.id.clone());
            ClusterPort {
                node: node.id.clone(),
                name: text("label").unwrap_or_else(|| id.clone()),
                list: text("operators").is_some_and(|operators| operators.split(',').any(|entry| entry.trim() == "list")),
                order: held.get("order").and_then(DslValue::as_f64).unwrap_or(at as f64),
                id,
            }
        })
        .collect();
    ports.sort_by(|left, right| left.order.total_cmp(&right.order).then_with(|| left.node.cmp(&right.node)));
    ports
}

fn place(body: &SemioFlowSnapshot, input: bool) -> WidgetLayout {
    let across = body.nodes.iter().map(|node| node.position.x);
    let x = if body.nodes.is_empty() { 0.0 } else if input { across.fold(f64::INFINITY, f64::min) - COLUMN_GAP } else { across.fold(f64::NEG_INFINITY, f64::max) + COLUMN_GAP };
    let y = body.nodes.iter().map(|node| node.position.y + ROW_GAP).reduce(f64::max).unwrap_or(0.0);
    WidgetLayout { x, y }
}

fn add_neuron(body: &mut ContentEdit, id: String, kind: &str, params: Dictionary, at: WidgetLayout) -> String {
    let id = free_node_id(&id, |candidate| body.content.nodes.iter().any(|node| node.id == candidate));
    let widget = Widget::Neuron { id: id.clone(), neuron_kind: kind.into(), params, input_ports: Vec::new(), output_ports: Vec::new(), preview: false };
    body.insert_node(semio_s_artifact_flow_flow_schema::flow_content_node_from_working(&widget, Some(&at)));
    widget.retire_cold();
    id
}

fn add_port(body: &mut ContentEdit, input: bool, channel: &str, name: &str) -> String {
    let order = cluster_ports(&body.content, input).iter().map(|port| port.order + 1.0).fold(0.0, f64::max);
    let text = |value: &str| NeuralValue::Atom(Atom::String(value.into()));
    let mut params = Dictionary::new().insert("channel", text(channel)).insert("operators", text("dictionary")).insert("order", NeuralValue::Atom(Atom::Decimal(order)));
    if name != channel {
        params = params.insert("label", text(name));
    }
    let at = place(&body.content, input);
    add_neuron(body, format!("{}{channel}", if input { "__in_" } else { "__out_" }), boundary_kind(input), params, at)
}

/// 🧷️ The node of the port `channel`, added under that id when the side has none.
fn ensure_port(body: &mut ContentEdit, input: bool, channel: &str) -> (String, bool) {
    match cluster_ports(&body.content, input).into_iter().find(|port| port.id == channel) {
        Some(port) => (port.node, false),
        None => (add_port(body, input, channel, channel), true),
    }
}

fn wired(body: &SemioFlowSnapshot, node: &str) -> bool {
    body.edges.iter().any(|edge| edge.to.node == node)
}

fn wire(body: &mut ContentEdit, from: (&str, &str), to: &str) {
    let taken = |candidate: &str| body.content.edges.iter().any(|edge| edge.id == candidate);
    let id = free_node_id(&format!("s_{to}"), taken);
    body.connect(FlowEdge { id, from: PortRef { node: from.0.into(), port: from.1.into() }, to: PortRef { node: to.into(), port: String::new() }, kind: "data".into() });
}

/// 🚦️ Feeds the unwired output `to` with the constant `value`, from a `logic.not` of its opposite.
fn wire_constant(body: &mut ContentEdit, to: &str, id: &str, value: bool) {
    let at = body.content.nodes.iter().find(|node| node.id == to).map_or(WidgetLayout { x: 0.0, y: 0.0 }, |node| WidgetLayout { x: node.position.x - COLUMN_GAP, y: node.position.y });
    let params = Dictionary::new().insert("boolean", NeuralValue::Atom(Atom::Boolean(!value)));
    let source = add_neuron(body, id.into(), "logic.not", params, at);
    wire(body, (&source, "booleanOut"), to);
}

/// 🧰️ Adds what the body of `mode` needs and leaves every wire a person drew; answers the input channels it added.
fn prepare_body(body: &mut ContentEdit, mode: &str) -> Vec<String> {
    let mut added = Vec::new();
    let mut input = |body: &mut ContentEdit, channel: &str| {
        let (node, new) = ensure_port(body, true, channel);
        if new {
            added.push(channel.to_string());
        }
        node
    };
    match mode {
        "filter" => {
            input(body, "item");
            input(body, "index");
            let (keep, _) = ensure_port(body, false, "keep");
            if !wired(&body.content, &keep) {
                wire_constant(body, &keep, "__keep_all", true);
            }
        }
        "fold" => {
            let state = input(body, "state");
            input(body, "item");
            input(body, "index");
            let (result, _) = ensure_port(body, false, "state");
            if !wired(&body.content, &result) {
                wire(body, (&state, ""), &result);
            }
        }
        "repeat" => {
            let inputs = cluster_ports(&body.content, true);
            let fed_back = cluster_ports(&body.content, false).iter().any(|output| output.id != "again" && inputs.iter().any(|input| input.id == output.id));
            if !fed_back {
                let state = input(body, "state");
                let (result, _) = ensure_port(body, false, "state");
                if !wired(&body.content, &result) {
                    wire(body, (&state, ""), &result);
                }
            }
            let (again, _) = ensure_port(body, false, "again");
            if !wired(&body.content, &again) {
                wire_constant(body, &again, "__again_never", false);
            }
        }
        "each" => {
            if cluster_ports(&body.content, true).is_empty() {
                input(body, "item");
            }
            if cluster_ports(&body.content, false).is_empty() {
                let source = cluster_ports(&body.content, true).remove(0).node;
                let result = add_port(body, false, "result", "result");
                wire(body, (&source, ""), &result);
            }
        }
        _ => {}
    }
    added
}

fn body_of(content: &SemioFlowSnapshot, id: &str) -> Option<SemioFlowSnapshot> {
    let node = content.nodes.iter().find(|node| node.id == id && node.kind == "cluster")?;
    let cluster = semio_s_artifact_flow_flow_schema::widget_from_node(node);
    let body = semio_s_artifact_flow_flow_schema::cluster_body(&cluster);
    cluster.retire_cold();
    body
}

fn keep_body(edit: &mut ContentEdit, id: &str, before: &SemioFlowSnapshot, after: &SemioFlowSnapshot) {
    for (key, value) in semio_s_artifact_flow_flow_schema::cluster_overlay_entries(before, after) {
        edit.set_param(id, &key, &value);
    }
}

/// 🫙️ Gives the node input `key` a first value when neither a wire nor a value feeds it, so the cluster evaluates.
fn start_value(edit: &mut ContentEdit, id: &str, key: &str, value: DslValue) -> Result<(), String> {
    let held = edit.content.nodes.iter().find(|node| node.id == id).map(entries).is_some_and(|held| held.get(key).is_some());
    if held || edit.content.edges.iter().any(|edge| edge.to.node == id && edge.to.port == key) {
        return Ok(());
    }
    edit.set_node_value(id, key, &value)
}

fn set_mode(edit: &mut ContentEdit, id: &str, mode: &str) -> Result<(), String> {
    edit.set_node_value(id, "mode", &DslValue::String(mode.into()))?;
    let Some(before) = body_of(&edit.content, id) else { return Ok(()) };
    let mut body = ContentEdit::new(before.clone());
    let added = prepare_body(&mut body, mode);
    keep_body(edit, id, &before, &body.content);
    let list = || DslValue::object([("$schema".to_string(), DslValue::String("list".into()))]);
    if matches!(mode, "filter" | "fold") {
        start_value(edit, id, "items", list())?;
    }
    if mode == "fold" {
        start_value(edit, id, "state", DslValue::float(0.0))?;
    } else {
        for channel in added.iter().filter(|channel| !(mode == "filter" && matches!(channel.as_str(), "item" | "index"))) {
            start_value(edit, id, channel, DslValue::float(0.0))?;
        }
    }
    reshape(edit, &[], id);
    Ok(())
}

fn change_port(edit: &mut ContentEdit, id: &str, change: &str, input: bool, port: Option<&str>, value: &str, seed: &str) -> Result<(), String> {
    let before = body_of(&edit.content, id).ok_or_else(|| format!("{id:?} is no cluster"))?;
    let mut body = ContentEdit::new(before.clone());
    let side = if input { "input" } else { "output" };
    let ports = cluster_ports(&before, input);
    let name = value.trim();
    let named = |name: &str, own: Option<&str>| ports.iter().any(|port| port.name == name && Some(port.id.as_str()) != own);
    let held = |port: Option<&str>| ports.iter().find(|held| Some(held.id.as_str()) == port).cloned().ok_or_else(|| format!("{id:?} has no such {side}"));
    let mut severed = None;
    match change {
        "add" => {
            let name = if name.is_empty() { (1u32..).map(|serial| format!("{side}{serial}")).find(|candidate| !named(candidate, None) && ports.iter().all(|port| port.id != *candidate)).unwrap_or_default() } else { name.to_string() };
            if named(&name, None) {
                return Err(format!("there is already an {side} named {name:?}"));
            }
            let free = |channel: &str| ports.iter().all(|port| port.id != channel);
            let paired = cluster_ports(&before, !input).into_iter().find(|other| other.name == name && free(&other.id)).map(|other| other.id);
            let channel = match paired {
                _ if RESERVED_CHANNELS.contains(&name.as_str()) && free(&name) => name.clone(),
                Some(channel) => channel,
                None => (1u32..).map(|serial| replica_id(seed, &if serial == 1 { "port".to_string() } else { format!("port_{serial}") })).find(|channel| free(channel)).unwrap_or_default(),
            };
            let node = add_port(&mut body, input, &channel, &name);
            if !input {
                let inputs = cluster_ports(&before, true);
                if let Some(source) = inputs.iter().find(|port| port.id == channel).or_else(|| inputs.first()) {
                    wire(&mut body, (&source.node, ""), &node);
                }
            }
        }
        "rename" => {
            let port = held(port)?;
            if name.is_empty() {
                return Err(format!("an {side} needs a name"));
            }
            if named(name, Some(&port.id)) {
                return Err(format!("there is already an {side} named {name:?}"));
            }
            let label = if name == port.id { DslValue::Null } else { DslValue::String(name.into()) };
            body.set_node_value(&port.node, "label", &label)?;
        }
        "type" => {
            let operators = match name {
                "value" => "dictionary",
                "list" => "dictionary,list",
                other => return Err(format!("a port is a value or a list, not {other:?}")),
            };
            body.set_node_value(&held(port)?.node, "operators", &DslValue::String(operators.into()))?;
        }
        "move" => {
            let moved = held(port)?;
            let mut order: Vec<&ClusterPort> = ports.iter().filter(|port| port.id != moved.id).collect();
            let at = name.parse::<usize>().map_err(|_| format!("{name:?} is no position"))?.min(order.len());
            order.insert(at, &moved);
            for (position, port) in order.iter().enumerate() {
                let known = body.content.nodes.iter().find(|node| node.id == port.node).map(entries).and_then(|held| held.get("order").and_then(DslValue::as_f64));
                if known != Some(position as f64) {
                    body.set_node_value(&port.node, "order", &DslValue::float(position as f64))?;
                }
            }
        }
        "remove" => {
            let port = held(port)?;
            body.remove(std::slice::from_ref(&port.node), &[]);
            severed = Some(port.id);
        }
        other => return Err(format!("{other:?} is no port change")),
    }
    keep_body(edit, id, &before, &body.content);
    if let Some(channel) = severed {
        let outer: Vec<String> = edit.content.edges.iter().filter(|edge| if input { edge.to.node == id && edge.to.port == channel } else { edge.from.node == id && edge.from.port == channel }).map(|edge| edge.id.clone()).collect();
        for edge in outer {
            edit.remove_edge(&edge);
        }
        if input && edit.content.nodes.iter().find(|node| node.id == id).map(entries).is_some_and(|held| held.get(&channel).is_some()) {
            edit.set_node_value(id, &channel, &DslValue::Null)?;
        }
    }
    Ok(())
}

/// ✏️ Applies `field` of the cluster `id` to `edit`: `mode`, or `port:<change>:<input|output>[:<port>]` with `add` taking a name,
/// `rename` a name, `type` `value` or `list`, `move` a position and `remove` nothing.
pub fn apply_cluster_field(edit: &mut ContentEdit, id: &str, field: &str, value: &str, seed: &str) -> Result<(), String> {
    if field == "mode" {
        return set_mode(edit, id, value);
    }
    let mut parts = field.splitn(4, ':');
    let (Some("port"), Some(change), Some(side @ ("input" | "output"))) = (parts.next(), parts.next(), parts.next()) else { return Err(format!("{field:?} is no port change")) };
    change_port(edit, id, change, side == "input", parts.next(), value, seed)
}

//#region 🧪️Tests

//#endregion 🧪️Tests
