//! 🧩️ The authoring rows of `nodeGraphEdit` (duplicate, paste, grouping, moved wire ends, inserts) and every row acting inside a
//! cluster: each is applied to a working copy of the level it names, and the difference lands as the id-keyed leaves of the
//! document, so undo replays their inverses. What has a sensible answer is adjusted and reported; the rest is refused.

use super::param_patch;
use semio_framework_artifact_flow_flow::{FlowGui, FlowHostSnapshot, FlowNodeGui, NodeChrome, SynapseSpec, Widget, WidgetLayout};
use semio_framework_diagnostic::notice::{notice_line, ItemNotice, Notice};
use semio_framework_tool_machine::{NodeGraphAuthoringRow, NodeGraphEditRow, NodePortSide};
use semio_framework_value::DslValue;
use semio_os_flow::bridge::{neuron_to_exploded_widget, widget_to_inner_neuron};
use semio_os_flow::neural::{Atom, ColdRetire, Dictionary, Neuron, Synapse, Tree, Value, INPUT_KIND, OUTPUT_KIND};
use semio_os_flow::FlowHost;
use semio_os_flow::{FlowHostClusters as _, FlowHostGhostWidgets as _, FlowHostGumball as _, FlowHostPorts as _};
use semio_s_artifact_procedural_2d_model::{closes_cycle, widget_id, with_host};
use semio_s_artifact_procedural_2d_mut_synapses::{connect_synapse, disconnect_synapse};
use semio_s_artifact_procedural_2d_mut_widgets::{clear_widget_layout, create_widget, delete_widget, move_widget, replace_widget};
use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;
use std::collections::{BTreeMap, BTreeSet};

/// 🪜️ How far a duplicated or pasted copy steps aside.
pub(super) const COPY_STEP: f64 = 24.0;
const CLUSTER_KIND: &str = "cluster";

/// 📦️ The leaves of one batch and what was adjusted to give them.
pub struct Authored {
    pub leaves: Vec<Generation2dMutation>,
    pub notices: Vec<Notice>,
}

/// 📣️ The notices as one host message naming both languages; `None` without notices.
pub fn notice_message(notices: &[Notice]) -> Option<String> {
    let found: Vec<ItemNotice> = notices.iter().map(|notice| ItemNotice { item: Vec::new(), notice: notice.clone() }).collect();
    Some(format!("en: {} | de: {}", notice_line(&found, "en")?, notice_line(&found, "de")?))
}

/// ✍️ Applies `rows` to the level `path` leads to in `document` and answers the leaves that turn the document into the result.
pub fn author(document: &FlowHostSnapshot, path: &[String], rows: &[NodeGraphEditRow]) -> Result<Authored, String> {
    let mut graph = document.clone();
    let mut notices = Vec::new();
    let result = enter(&mut graph, path, rows, &mut notices);
    let leaves = result.map(|()| difference(document, &graph));
    graph.retire_cold();
    Ok(Authored { leaves: leaves?, notices })
}

fn enter(graph: &mut FlowHostSnapshot, path: &[String], rows: &[NodeGraphEditRow], notices: &mut Vec<Notice>) -> Result<(), String> {
    let Some((head, rest)) = path.split_first() else {
        let mut level = Level { graph, originals: &[], born: &mut Vec::new(), inside: false, notices };
        return rows.iter().try_for_each(|row| level.apply(row));
    };
    let widget = graph.widgets.iter_mut().find(|widget| widget_id(widget) == head);
    let Some(Widget::Cluster { tree, flow, .. }) = widget else {
        return Err(format!("\"{head}\" is no cluster of this graph / \"{head}\" ist kein Cluster dieses Graphen"));
    };
    let mut inner = graph_of(tree, flow);
    let mut born = Vec::new();
    let result = if rest.is_empty() {
        let mut level = Level { graph: &mut inner, originals: &tree.neurons, born: &mut born, inside: true, notices };
        rows.iter().try_for_each(|row| level.apply(row))
    } else {
        enter(&mut inner, rest, rows, notices)
    };
    if result.is_ok() {
        let next = tree_of(tree, flow, &inner, &born);
        std::mem::replace(tree, next).retire_cold();
        write_places(flow, &inner);
    }
    inner.retire_cold();
    born.into_iter().for_each(ColdRetire::retire_cold);
    result
}

//#region 🔖️Levels
/// 📍️ The places a cluster keeps for the cluster `id` inside it, whose own entries are named `id/inner`.
fn nested_places(places: &FlowGui, id: &str) -> FlowGui {
    let mut nested = FlowGui { camera: places.camera.clone(), nodes: Default::default(), previews: Vec::new() };
    let prefix = format!("{id}/");
    for (key, node) in places.nodes.iter() {
        if let Some(inner) = key.strip_prefix(&prefix) {
            nested.nodes.insert(inner.to_string(), node.clone());
        }
    }
    nested
}

/// 🧩️ The widget one inner operator shows as.
fn inner_widget(neuron: &Neuron, places: &FlowGui) -> Widget {
    match neuron.tree.as_deref() {
        Some(tree) => {
            let name = neuron.params.get("name").and_then(|value| value.as_atom()).and_then(|atom| atom.as_str()).unwrap_or(neuron.id.as_str()).to_string();
            Widget::Cluster { id: neuron.id.clone(), name, tree: tree.clone(), flow: nested_places(places, &neuron.id), params: Dictionary::new() }
        }
        None => neuron_to_exploded_widget(neuron),
    }
}

/// 🗺️ The level a cluster body shows as: its operators as widgets, its wires and the places it stores.
fn graph_of(tree: &Tree, places: &FlowGui) -> FlowHostSnapshot {
    let mut graph = FlowHostSnapshot::default();
    graph.replace_widgets(tree.neurons.iter().map(|neuron| inner_widget(neuron, places)).collect());
    graph.synapses = tree.synapses.iter().map(|wire| SynapseSpec { id: wire.id.clone(), from: wire.from.clone(), to: wire.to.clone(), from_port: wire.from_port.clone(), to_port: wire.to_port.clone() }).collect();
    for neuron in &tree.neurons {
        if let Some(node) = places.nodes.get(&neuron.id) {
            graph.layout.insert(neuron.id.clone(), node.layout.clone());
        }
    }
    graph
}

fn neuron_of(widget: &Widget, original: Option<&Neuron>) -> Option<Neuron> {
    match widget {
        Widget::Cluster { id, name, tree, .. } => {
            let params = original.map_or_else(Dictionary::new, |neuron| neuron.params.clone());
            let params = params.insert("name", Value::Atom(Atom::String(name.clone())));
            let kind = original.map_or(CLUSTER_KIND, |neuron| neuron.kind.as_str());
            Some(Neuron { id: id.clone(), kind: kind.to_string(), params, tree: Some(Box::new(tree.clone())) })
        }
        _ => widget_to_inner_neuron(widget),
    }
}

/// 💾️ The cluster body of an edited level; an operator the level did not touch keeps its original record.
fn tree_of(original: &Tree, places: &FlowGui, graph: &FlowHostSnapshot, born: &[Neuron]) -> Tree {
    let neurons = graph
        .widgets
        .iter()
        .filter_map(|widget| {
            let id = widget_id(widget);
            if let Some(neuron) = born.iter().find(|neuron| neuron.id == id) {
                return Some(neuron.clone());
            }
            let held = original.neurons.iter().find(|neuron| neuron.id == id);
            if let Some(neuron) = held {
                let shown = inner_widget(neuron, places);
                let same = shown == *widget;
                shown.retire_cold();
                if same {
                    return Some(neuron.clone());
                }
            }
            neuron_of(widget, held)
        })
        .collect();
    let synapses = graph.synapses.iter().map(|wire| Synapse { id: wire.id.clone(), from: wire.from.clone(), to: wire.to.clone(), from_port: wire.from_port.clone(), to_port: wire.to_port.clone() }).collect();
    Tree { neurons, synapses }
}

fn write_places(places: &mut FlowGui, graph: &FlowHostSnapshot) {
    let mut next = FlowGui { camera: places.camera.clone(), nodes: Default::default(), previews: places.previews.clone() };
    for (id, layout) in graph.layout.iter() {
        let chrome = places.nodes.get(id).map_or(NodeChrome::Plain { preview: true }, |node| node.chrome.clone());
        next.nodes.insert(id.clone(), FlowNodeGui { layout: layout.clone(), chrome });
    }
    for widget in &graph.widgets {
        if let Widget::Cluster { id, flow, .. } = widget {
            for (inner, node) in flow.nodes.iter() {
                next.nodes.insert(format!("{id}/{inner}"), node.clone());
            }
        }
    }
    std::mem::replace(places, next).retire_cold();
}
//#endregion 🔖️Levels

/// 🆔️ `id` when it is free, else the first free `<stem>_<n>`, the stem being `id` without a trailing `_<n>`.
fn free_id(id: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(id) {
        return id.into();
    }
    let stem = id.rsplit_once('_').filter(|(_, serial)| !serial.is_empty() && serial.bytes().all(|byte| byte.is_ascii_digit())).map_or(id, |(stem, _)| stem);
    (2u64..).map(|serial| format!("{stem}_{serial}")).find(|candidate| !taken(candidate)).unwrap_or_else(|| id.into())
}

fn renamed(mut widget: Widget, next: String) -> Widget {
    match &mut widget {
        Widget::Neuron { id, .. } | Widget::InputSlider { id, .. } | Widget::InputNote { id, .. } | Widget::InputImage { id, .. } | Widget::Variable { id, .. } | Widget::OutputPreview { id, .. } | Widget::OutputAction { id, .. } | Widget::OutputExport { id, .. } | Widget::Cluster { id, .. } => *id = next,
    }
    widget
}

/// 🧺️ The ids a level holds and the new names the copies took.
struct Copies {
    taken: BTreeSet<String>,
    names: BTreeMap<String, String>,
}

impl Copies {
    fn of(graph: &FlowHostSnapshot) -> Self {
        Self { taken: graph.widgets.iter().map(|widget| widget_id(widget).to_string()).collect(), names: BTreeMap::new() }
    }
}

/// 📥️ The widgets, wires and places of one pasted fragment and the offset that lands its corner on the target.
struct Incoming {
    widgets: Vec<Widget>,
    wires: Vec<SynapseSpec>,
    places: BTreeMap<String, (f64, f64)>,
    offset: (f64, f64),
}

/// 📄️ The graph a pasted text holds; a text without nodes is refused.
fn fragment_of(text: &str) -> Result<FlowHostSnapshot, String> {
    let refusal = || "the pasted text holds no copied graph nodes / Der eingefügte Text enthält keine kopierten Graph-Knoten".to_string();
    let fragment: FlowHostSnapshot = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| refusal())?;
    if fragment.widgets.is_empty() {
        fragment.retire_cold();
        return Err(refusal());
    }
    Ok(fragment)
}

fn corner_of(fragment: &FlowHostSnapshot) -> Option<(f64, f64)> {
    fragment.layout.iter().fold(None, |corner: Option<(f64, f64)>, (_, layout)| Some(corner.map_or((layout.x, layout.y), |(x, y)| (x.min(layout.x), y.min(layout.y)))))
}

/// 📍️ The top-left corner of the pasted nodes (`None` when none has a place); a text without nodes is refused.
pub(super) fn fragment_corner(text: &str) -> Result<Option<(f64, f64)>, String> {
    let fragment = fragment_of(text)?;
    let corner = corner_of(&fragment);
    fragment.retire_cold();
    Ok(corner)
}

fn incoming(text: &str, at: (f64, f64), inside: bool, notices: &mut Vec<Notice>) -> Result<Incoming, String> {
    let mut fragment = fragment_of(text)?;
    let corner = corner_of(&fragment).unwrap_or(at);
    let mut seen = BTreeSet::new();
    let mut widgets = Vec::new();
    for widget in std::mem::take(&mut fragment.widgets) {
        let id = widget_id(&widget).to_string();
        if id.is_empty() || (inside && is_output(&widget)) || !seen.insert(id.clone()) {
            notices.push(Notice::new("generation2d.graph.pasteSkipped", &[("subject", id.clone())], format!("Pasted node \"{id}\" was left out."), format!("Der eingefügte Knoten \"{id}\" wurde ausgelassen.")));
            widget.retire_cold();
        } else {
            widgets.push(widget);
        }
    }
    let places = widgets
        .iter()
        .enumerate()
        .map(|(row, widget)| (widget_id(widget).to_string(), fragment.layout.get(widget_id(widget)).map_or((corner.0, corner.1 + row as f64 * 80.0), |layout| (layout.x, layout.y))))
        .collect();
    let wires = std::mem::take(&mut fragment.synapses);
    fragment.retire_cold();
    Ok(Incoming { widgets, wires, places, offset: (at.0 - corner.0, at.1 - corner.1) })
}

/// 📏️ The most widgets one step of [`PasteBuild`] places.
pub const PASTE_WIDGETS_PER_STEP: usize = 64;

/// 🧱️ A paste onto the top level built a few widgets per step, so the caller can yield, report progress and cancel between
/// them; dropping it retires what it holds and leaves the document untouched.
pub struct PasteBuild {
    graph: FlowHostSnapshot,
    widgets: std::vec::IntoIter<Widget>,
    wires: Vec<SynapseSpec>,
    places: BTreeMap<String, (f64, f64)>,
    offset: (f64, f64),
    copies: Copies,
    notices: Vec<Notice>,
}

impl PasteBuild {
    /// 🌱️ Reads the pasted text; a text without nodes is refused.
    pub fn begin(document: &FlowHostSnapshot, text: &str, at: (f64, f64)) -> Result<Self, String> {
        let mut notices = Vec::new();
        let Incoming { widgets, wires, places, offset } = incoming(text, at, false, &mut notices)?;
        Ok(Self { graph: document.clone(), widgets: widgets.into_iter(), wires, places, offset, copies: Copies::of(document), notices })
    }

    /// ⏳️ Places the next widgets; `true` once every widget and wire is in.
    pub fn step(&mut self) -> bool {
        let mut born = Vec::new();
        let mut level = Level { graph: &mut self.graph, originals: &[], born: &mut born, inside: false, notices: &mut self.notices };
        level.place_copies(self.widgets.by_ref().take(PASTE_WIDGETS_PER_STEP), &self.places, self.offset, &mut self.copies);
        if self.widgets.len() > 0 {
            return false;
        }
        level.wire_copies(&self.wires, &self.copies);
        self.wires.clear();
        true
    }

    /// 🏁️ The leaves that turn `document` into the pasted result.
    pub fn finish(&mut self, document: &FlowHostSnapshot) -> Authored {
        Authored { leaves: difference(document, &self.graph), notices: std::mem::take(&mut self.notices) }
    }
}

impl Drop for PasteBuild {
    fn drop(&mut self) {
        std::mem::take(&mut self.graph).retire_cold();
        self.widgets.by_ref().for_each(Widget::retire_cold);
    }
}

/// 🧭️ The cluster path to the level that holds a wanted node; the top level when it holds one or none does.
pub(super) fn path_of(document: &FlowHostSnapshot, wanted: &dyn Fn(&str) -> bool) -> Vec<String> {
    if document.widgets.iter().any(|widget| wanted(widget_id(widget))) {
        return Vec::new();
    }
    for widget in &document.widgets {
        if let Widget::Cluster { id, tree, .. } = widget {
            if let Some(mut path) = path_in(tree, wanted) {
                path.insert(0, id.clone());
                return path;
            }
        }
    }
    Vec::new()
}

fn path_in(tree: &Tree, wanted: &dyn Fn(&str) -> bool) -> Option<Vec<String>> {
    if tree.neurons.iter().any(|neuron| wanted(&neuron.id)) {
        return Some(Vec::new());
    }
    tree.neurons.iter().find_map(|neuron| {
        let mut path = path_in(neuron.tree.as_deref()?, wanted)?;
        path.insert(0, neuron.id.clone());
        Some(path)
    })
}

/// 🗺️ A copy of the level `path` leads to; the caller retires it.
pub(super) fn level_at(document: &FlowHostSnapshot, path: &[String]) -> Option<FlowHostSnapshot> {
    let Some((head, rest)) = path.split_first() else {
        return Some(document.clone());
    };
    let Widget::Cluster { tree, flow, .. } = document.widgets.iter().find(|widget| widget_id(widget) == head)? else {
        return None;
    };
    let inner = graph_of(tree, flow);
    let found = level_at(&inner, rest);
    inner.retire_cold();
    found
}

/// 🚪️ Whether a widget is an input or output port of the cluster around it.
pub(super) fn is_cluster_port(widget: &Widget) -> bool {
    matches!(widget, Widget::Neuron { neuron_kind, .. } if neuron_kind == INPUT_KIND || neuron_kind == OUTPUT_KIND)
}

fn is_output(widget: &Widget) -> bool {
    matches!(widget, Widget::OutputPreview { .. } | Widget::OutputAction { .. } | Widget::OutputExport { .. })
}

fn hosted<R>(graph: &FlowHostSnapshot, body: impl FnOnce(&mut FlowHost) -> Result<R, String>) -> Result<R, String> {
    with_host(graph, body).map_err(|error| error.into_message().to_string()).and_then(|result| result)
}

struct Level<'a> {
    graph: &'a mut FlowHostSnapshot,
    originals: &'a [Neuron],
    born: &'a mut Vec<Neuron>,
    inside: bool,
    notices: &'a mut Vec<Notice>,
}

impl Level<'_> {
    fn note(&mut self, code: &str, subject: &str, en: String, de: String) {
        self.notices.push(Notice::new(code, &[("subject", subject.to_string())], en, de));
    }

    fn holds(&self, id: &str) -> bool {
        self.graph.widgets.iter().any(|widget| widget_id(widget) == id)
    }

    fn boundary(&self, id: &str) -> Option<&str> {
        self.originals.iter().chain(self.born.iter()).find(|neuron| neuron.id == id).map(|neuron| neuron.kind.as_str()).filter(|kind| *kind == INPUT_KIND || *kind == OUTPUT_KIND)
    }

    fn widget_ids(&self) -> Vec<String> {
        self.graph.widgets.iter().map(|widget| widget_id(widget).to_string()).collect()
    }

    fn free_wire(&self) -> String {
        (1u64..).map(|serial| format!("s{serial}")).find(|candidate| self.graph.synapses.iter().all(|wire| wire.id != *candidate)).unwrap_or_default()
    }

    /// 📍️ Where a node sits: its stored place, inside a cluster else the place the level view draws it at.
    fn place(&self, id: &str) -> Option<(f64, f64)> {
        if let Some(layout) = self.graph.layout.get(id) {
            return Some((layout.x, layout.y));
        }
        if !self.inside {
            return None;
        }
        let stored: Vec<(f64, f64)> = self.graph.layout.iter().map(|(_, layout)| (layout.x, layout.y)).collect();
        let left = stored.iter().map(|at| at.0).reduce(f64::min).unwrap_or(0.0);
        let right = stored.iter().map(|at| at.0).reduce(f64::max).unwrap_or(0.0);
        let top = stored.iter().map(|at| at.1).reduce(f64::min).unwrap_or(0.0);
        let side = self.boundary(id);
        let row = self.graph.widgets.iter().map(widget_id).filter(|other| self.graph.layout.get(other).is_none() && self.boundary(other) == side).position(|other| other == id)?;
        let x = match side {
            Some(INPUT_KIND) => left - 220.0,
            Some(_) => right + 220.0,
            None => left,
        };
        Some((x, top + row as f64 * 80.0))
    }

    fn apply(&mut self, row: &NodeGraphEditRow) -> Result<(), String> {
        match row {
            NodeGraphEditRow::Connect { source_node_id, source_port_id, target_node_id, target_port_id } => {
                self.connect((source_node_id, source_port_id), (target_node_id, target_port_id), None);
            }
            NodeGraphEditRow::Disconnect { synapse_id } => {
                if !self.graph.synapses.iter().any(|wire| wire.id == *synapse_id) {
                    self.note("generation2d.graph.wireMissing", synapse_id, format!("Wire \"{synapse_id}\" was already gone."), format!("Die Verbindung \"{synapse_id}\" war bereits entfernt."));
                }
                self.graph.synapses.retain(|wire| wire.id != *synapse_id);
            }
            NodeGraphEditRow::Move(record) => {
                for id in &record.node_ids {
                    if let Some((x, y)) = self.place(id).filter(|_| self.holds(id) && record.moves()) {
                        self.graph.layout.insert(id.clone(), WidgetLayout { x: x + record.dx, y: y + record.dy });
                    }
                }
            }
            NodeGraphEditRow::SetSlider { widget_id: id, value: next } => {
                for widget in &mut self.graph.widgets {
                    if let Widget::InputSlider { id: held, value, .. } = widget {
                        if held == id {
                            *value = *next;
                        }
                    }
                }
            }
            NodeGraphEditRow::InsertPort { node_id, side, index } => self.insert_port(node_id, *side == NodePortSide::Input, *index as usize),
            NodeGraphEditRow::Delete { node_ids, synapse_ids } => self.delete(node_ids, synapse_ids),
            NodeGraphEditRow::Author(row) => match row {
                NodeGraphAuthoringRow::Paste { text, x, y } => self.paste(text, (*x, *y))?,
                NodeGraphAuthoringRow::Duplicate { node_ids } => self.duplicate(node_ids),
                NodeGraphAuthoringRow::MakeCluster { node_ids, name } => self.group(node_ids, name)?,
                NodeGraphAuthoringRow::DissolveCluster { node_id } => self.ungroup(node_id)?,
                NodeGraphAuthoringRow::RenameCluster { node_id, name } => self.set_param(node_id, "name", &DslValue::String(name.clone()))?,
                NodeGraphAuthoringRow::SetNodeParam { node_id, key, value } => self.set_param(node_id, key, value)?,
                NodeGraphAuthoringRow::Reconnect { synapse_id, source_node_id, source_port_id, target_node_id, target_port_id } => {
                    self.reconnect(synapse_id, (source_node_id, source_port_id), (target_node_id, target_port_id));
                }
                NodeGraphAuthoringRow::Insert { kind, neuron_kind, x, y } => {
                    self.insert(kind, neuron_kind, (*x, *y))?;
                }
                NodeGraphAuthoringRow::InsertWired { neuron_kind, x, y, node_id, port_id, from_output, new_port_id } => {
                    let id = self.insert("neuron", neuron_kind, (*x, *y))?;
                    let (end, added) = ((node_id.as_str(), port_id.as_str()), (id.as_str(), new_port_id.as_str()));
                    let (from, to) = if *from_output { (end, added) } else { (added, end) };
                    self.connect(from, to, None);
                }
                NodeGraphAuthoringRow::MoveFrame { .. } => {}
            },
        }
        Ok(())
    }

    //#region 🔖️Wires
    /// 🔌️ Draws one wire, displacing whatever fed its target port; a wire the graph cannot hold is left out and reported.
    fn connect(&mut self, from: (&str, &str), to: (&str, &str), keep_id: Option<&str>) -> bool {
        let subject = format!("{}:{} -> {}:{}", from.0, from.1, to.0, to.1);
        let port = |level: &Self, (node, port): (&str, &str)| (node.to_string(), if level.boundary(node).is_some() { String::new() } else { port.to_string() });
        let (source, target) = (port(self, from), port(self, to));
        if !self.holds(&source.0) || !self.holds(&target.0) {
            self.note("generation2d.graph.wireEndMissing", &subject, format!("{subject} was not wired: a node no longer exists."), format!("{subject} wurde nicht verbunden: ein Knoten existiert nicht mehr."));
            return false;
        }
        if self.graph.synapses.iter().any(|wire| wire.from == source.0 && wire.from_port == source.1 && wire.to == target.0 && wire.to_port == target.1) {
            return false;
        }
        let impossible = source.0 == target.0 || self.boundary(&source.0) == Some(OUTPUT_KIND) || self.boundary(&target.0) == Some(INPUT_KIND) || closes_cycle(self.graph, &source.0, &target.0, "");
        let drawn = if impossible {
            Err("cycle or direction".to_string())
        } else if self.inside {
            Ok(self.free_wire())
        } else {
            hosted(self.graph, |host| host.connect_ports(&source.0, &source.1, &target.0, &target.1).map_err(|error| error.to_string()))
        };
        let Ok(drawn) = drawn else {
            self.note("generation2d.graph.wireRefused", &subject, format!("{subject} was not wired: the two ports cannot be joined."), format!("{subject} wurde nicht verbunden: die beiden Anschlüsse passen nicht zusammen."));
            return false;
        };
        self.graph.synapses.retain(|wire| !(wire.to == target.0 && wire.to_port == target.1));
        let id = keep_id.map(str::to_string).unwrap_or_else(|| if self.graph.synapses.iter().any(|wire| wire.id == drawn) { self.free_wire() } else { drawn });
        self.graph.synapses.push(SynapseSpec { id, from: source.0, to: target.0, from_port: source.1, to_port: target.1 });
        true
    }

    fn reconnect(&mut self, id: &str, from: (&str, &str), to: (&str, &str)) {
        let Some(at) = self.graph.synapses.iter().position(|wire| wire.id == id) else {
            self.note("generation2d.graph.wireMissing", id, format!("Wire \"{id}\" was already gone; a new one was drawn."), format!("Die Verbindung \"{id}\" war bereits entfernt; eine neue wurde gezogen."));
            self.connect(from, to, None);
            return;
        };
        let old = self.graph.synapses.remove(at);
        if self.connect(from, to, Some(&old.id)) {
            if let Some(wire) = self.graph.synapses.pop() {
                let at = at.min(self.graph.synapses.len());
                self.graph.synapses.insert(at, wire);
            }
        } else {
            let at = at.min(self.graph.synapses.len());
            self.graph.synapses.insert(at, old);
        }
    }

    fn insert_port(&mut self, id: &str, input: bool, index: usize) {
        let rebuilt = hosted(self.graph, |host| {
            if input { host.add_input_port(id, index) } else { host.add_output_port(id, index) }.map_err(|error| error.to_string())?;
            let widget = host.host_snapshot.widgets.iter().find(|widget| widget_id(widget) == id).cloned().ok_or_else(|| "the host lost the node".to_string())?;
            let wires: Vec<SynapseSpec> = host.host_snapshot.synapses.iter().filter(|wire| wire.from == id || wire.to == id).cloned().collect();
            Ok((widget, wires))
        });
        match rebuilt {
            Ok((widget, wires)) => {
                for after in wires {
                    if let Some(held) = self.graph.synapses.iter_mut().find(|wire| wire.id == after.id) {
                        *held = after;
                    }
                }
                self.put(widget);
            }
            Err(_) => self.note("generation2d.graph.portFixed", id, format!("\"{id}\" takes no further port."), format!("\"{id}\" nimmt keinen weiteren Anschluss auf.")),
        }
    }
    //#endregion 🔖️Wires

    //#region 🔖️Nodes
    fn put(&mut self, next: Widget) {
        match self.graph.widgets.iter_mut().find(|widget| widget_id(widget) == widget_id(&next)) {
            Some(held) => std::mem::replace(held, next).retire_cold(),
            None => next.retire_cold(),
        }
    }

    fn delete(&mut self, node_ids: &[String], synapse_ids: &[String]) {
        let (gone, kept): (Vec<Widget>, Vec<Widget>) = std::mem::take(&mut self.graph.widgets).into_iter().partition(|widget| node_ids.iter().any(|id| id == widget_id(widget)));
        self.graph.widgets = kept;
        let gone_ids: BTreeSet<String> = gone.iter().map(|widget| widget_id(widget).to_string()).collect();
        gone.into_iter().for_each(Widget::retire_cold);
        self.graph.synapses.retain(|wire| !gone_ids.contains(&wire.from) && !gone_ids.contains(&wire.to) && !synapse_ids.contains(&wire.id));
        for id in &gone_ids {
            self.graph.layout.remove(id);
        }
    }

    fn set_param(&mut self, id: &str, key: &str, value: &DslValue) -> Result<(), String> {
        let (text, number) = (value.as_str().map(str::to_string), value.as_f64().filter(|number| number.is_finite()));
        let mut operator = false;
        let set = self.graph.widgets.iter_mut().find(|widget| widget_id(widget) == id).is_some_and(|widget| match widget {
            Widget::InputSlider { label, value, min, max, step, .. } => match (key, number, text.as_ref()) {
                ("value", Some(next), _) => { *value = next; true }
                ("min", Some(next), _) => { *min = next; true }
                ("max", Some(next), _) => { *max = next; true }
                ("step", Some(next), _) => { *step = next; true }
                ("label", _, Some(next)) => { label.clone_from(next); true }
                _ => false,
            },
            Widget::InputNote { text: held, .. } => text.as_ref().filter(|_| matches!(key, "value" | "text")).map(|next| held.clone_from(next)).is_some(),
            Widget::InputImage { src, .. } => text.as_ref().filter(|_| matches!(key, "dataUrl" | "src")).map(|next| src.clone_from(next)).is_some(),
            Widget::Variable { name, schema, .. } => match (key, text.as_ref()) {
                ("name", Some(next)) => { name.clone_from(next); true }
                ("schema", Some(next)) => { schema.clone_from(next); true }
                _ => false,
            },
            Widget::Cluster { name, .. } => text.as_ref().filter(|_| key == "name").map(|next| name.clone_from(next)).is_some(),
            Widget::Neuron { .. } => {
                operator = true;
                true
            }
            _ => false,
        });
        let set = match (set && operator, param_patch(key, value)) {
            (false, _) => set,
            (true, Err(_)) => false,
            (true, Ok(patch)) => {
                let widget = hosted(self.graph, |host| {
                    host.set_neuron_params(id, &patch).map_err(|error| error.to_string())?;
                    host.host_snapshot.widgets.iter().find(|widget| widget_id(widget) == id).cloned().ok_or_else(|| "the host lost the node".to_string())
                })?;
                self.put(widget);
                true
            }
        };
        if !set {
            let subject = format!("{id}.{key}");
            self.note("generation2d.graph.paramUnchanged", &subject, format!("{subject} was not changed: the node takes no such value."), format!("{subject} wurde nicht geändert: der Knoten nimmt keinen solchen Wert an."));
        }
        Ok(())
    }

    /// ➕️ Adds one node at `position` and answers its id.
    fn insert(&mut self, kind: &str, neuron_kind: &str, position: (f64, f64)) -> Result<String, String> {
        let boundary = match kind {
            "clusterInput" => Some(("__in_", "input", INPUT_KIND)),
            "clusterOutput" => Some(("__out_", "output", OUTPUT_KIND)),
            _ => None,
        };
        let id = if let Some((id_prefix, channel_prefix, boundary_kind)) = boundary {
            if !self.inside {
                return Err("inputs and outputs are added inside a cluster / Ein- und Ausgänge werden innerhalb eines Clusters hinzugefügt".into());
            }
            let channel_taken = |channel: &str| self.originals.iter().chain(self.born.iter()).any(|neuron| neuron.params.get("channel").and_then(|value| value.as_atom()).and_then(|atom| atom.as_str()) == Some(channel));
            let serial = (1u64..).find(|serial| !self.holds(&format!("{id_prefix}{serial}")) && !channel_taken(&format!("{channel_prefix}{serial}"))).unwrap_or(1);
            let params = Dictionary::new().insert("channel", Value::Atom(Atom::String(format!("{channel_prefix}{serial}")))).insert("operators", Value::Atom(Atom::String("dictionary".into())));
            let neuron = Neuron::with_kind(format!("{id_prefix}{serial}"), boundary_kind, params);
            let widget = neuron_to_exploded_widget(&neuron);
            let id = neuron.id.clone();
            self.born.push(neuron);
            self.graph.widgets.push(widget);
            id
        } else {
            if self.inside && matches!(kind, "outputPreview" | "outputAction" | "outputExport") {
                return Err("an output node cannot live inside a cluster / Ein Ausgabeknoten kann nicht in einem Cluster liegen".into());
            }
            let mut entries = vec![("kind".to_string(), DslValue::String(kind.into()))];
            if !neuron_kind.is_empty() {
                entries.push(("neuronKind".to_string(), DslValue::String(neuron_kind.into())));
            }
            let descriptor = semio_framework_pack_json::to_json_string(&DslValue::object(entries));
            let widget = hosted(self.graph, |host| {
                let id = host.add_widget(&descriptor, position.0, position.1).map_err(|error| error.to_string())?;
                host.host_snapshot.widgets.iter().find(|widget| widget_id(widget) == id).cloned().ok_or_else(|| "the host added no node".to_string())
            })?;
            let id = widget_id(&widget).to_string();
            self.graph.widgets.push(widget);
            id
        };
        self.graph.layout.insert(id.clone(), WidgetLayout { x: position.0, y: position.1 });
        Ok(id)
    }
    //#endregion 🔖️Nodes

    //#region 🔖️Copies
    /// 📋️ Adds copies of `widgets` under free ids at `places` moved by `offset`, with the wires running between two of them.
    fn add_copies(&mut self, widgets: Vec<Widget>, wires: &[SynapseSpec], places: &BTreeMap<String, (f64, f64)>, offset: (f64, f64)) {
        let mut copies = Copies::of(self.graph);
        self.place_copies(widgets.into_iter(), places, offset, &mut copies);
        self.wire_copies(wires, &copies);
    }

    fn place_copies(&mut self, widgets: impl Iterator<Item = Widget>, places: &BTreeMap<String, (f64, f64)>, offset: (f64, f64), copies: &mut Copies) {
        for widget in widgets {
            let old = widget_id(&widget).to_string();
            let next = free_id(&old, |candidate| copies.taken.contains(candidate));
            if let Some((x, y)) = places.get(&old) {
                self.graph.layout.insert(next.clone(), WidgetLayout { x: x + offset.0, y: y + offset.1 });
            }
            self.graph.widgets.push(renamed(widget, next.clone()));
            copies.taken.insert(next.clone());
            copies.names.insert(old, next);
        }
    }

    fn wire_copies(&mut self, wires: &[SynapseSpec], copies: &Copies) {
        let used: BTreeSet<String> = self.graph.synapses.iter().map(|wire| wire.id.clone()).collect();
        let mut serial = 0u64;
        for wire in wires {
            if let (Some(from), Some(to)) = (copies.names.get(&wire.from), copies.names.get(&wire.to)) {
                serial += 1;
                while used.contains(&format!("s{serial}")) {
                    serial += 1;
                }
                self.graph.synapses.push(SynapseSpec { id: format!("s{serial}"), from: from.clone(), to: to.clone(), from_port: wire.from_port.clone(), to_port: wire.to_port.clone() });
            }
        }
    }

    fn duplicate(&mut self, node_ids: &[String]) {
        let chosen: Vec<Widget> = self.graph.widgets.iter().filter(|widget| node_ids.iter().any(|id| id == widget_id(widget)) && self.boundary(widget_id(widget)).is_none()).cloned().collect();
        if chosen.len() < node_ids.len() {
            let skipped = (node_ids.len() - chosen.len()).to_string();
            self.note("generation2d.graph.duplicateSkipped", &skipped, format!("{skipped} node(s) were not duplicated: they are cluster ports or no longer exist."), format!("{skipped} Knoten wurden nicht dupliziert: es sind Cluster-Anschlüsse oder sie existieren nicht mehr."));
        }
        let places: BTreeMap<String, (f64, f64)> = chosen.iter().filter_map(|widget| self.place(widget_id(widget)).map(|at| (widget_id(widget).to_string(), at))).collect();
        let wires = self.graph.synapses.clone();
        self.add_copies(chosen, &wires, &places, (COPY_STEP, COPY_STEP));
    }

    fn paste(&mut self, text: &str, at: (f64, f64)) -> Result<(), String> {
        let Incoming { widgets, wires, places, offset } = incoming(text, at, self.inside, self.notices)?;
        self.add_copies(widgets, &wires, &places, offset);
        Ok(())
    }
    //#endregion 🔖️Copies

    //#region 🔖️Clusters
    /// 🪢️ Takes the host's grouped or exploded graph: surviving nodes keep their records and places, and a wire between two of
    /// them that the host did not carry over is kept.
    fn adopt(&mut self, mut after: FlowHostSnapshot, replaced: &[String]) {
        for widget in &mut after.widgets {
            let id = widget_id(widget).to_string();
            if let Some(held) = self.graph.widgets.iter().find(|held| widget_id(held) == id && !replaced.contains(&id)) {
                std::mem::replace(widget, held.clone()).retire_cold();
            }
        }
        for (id, layout) in self.graph.layout.iter() {
            if !replaced.iter().any(|gone| gone == id) {
                after.layout.insert(id.clone(), layout.clone());
            }
        }
        for wire in &self.graph.synapses {
            let kept = !replaced.contains(&wire.from) && !replaced.contains(&wire.to);
            if kept && !after.synapses.iter().any(|held| held.id == wire.id) {
                after.synapses.push(wire.clone());
            }
        }
        std::mem::replace(self.graph, after).retire_cold();
    }

    fn group(&mut self, node_ids: &[String], name: &str) -> Result<(), String> {
        let eligible: Vec<String> = node_ids
            .iter()
            .filter(|id| self.boundary(id).is_none() && self.graph.widgets.iter().any(|widget| widget_id(widget) == id.as_str() && !is_output(widget) && !matches!(widget, Widget::Cluster { .. })))
            .cloned()
            .collect();
        if eligible.len() < node_ids.len() {
            let skipped = (node_ids.len() - eligible.len()).to_string();
            self.note("generation2d.graph.groupSkipped", &skipped, format!("{skipped} node(s) stayed outside the group: outputs, clusters, cluster ports and missing nodes are not grouped."), format!("{skipped} Knoten blieben außerhalb der Gruppe: Ausgaben, Cluster, Cluster-Anschlüsse und fehlende Knoten werden nicht gruppiert."));
        }
        if eligible.len() < 2 {
            self.note("generation2d.graph.groupTooSmall", name, "Nothing was grouped: a group needs two nodes.".into(), "Nichts wurde gruppiert: eine Gruppe braucht zwei Knoten.".into());
            return Ok(());
        }
        let (cluster_id, mut after) = hosted(self.graph, |host| {
            let id = host.collapse_selection(&eligible).map_err(|error| error.to_string())?;
            Ok((id, host.host_snapshot.clone()))
        })?;
        if !name.is_empty() {
            for widget in &mut after.widgets {
                if let Widget::Cluster { id, name: held, .. } = widget {
                    if *id == cluster_id {
                        *held = name.to_string();
                    }
                }
            }
        }
        self.adopt(after, &eligible);
        Ok(())
    }

    fn ungroup(&mut self, cluster_id: &str) -> Result<(), String> {
        let Some(Widget::Cluster { tree, flow, .. }) = self.graph.widgets.iter().find(|widget| widget_id(widget) == cluster_id) else {
            self.note("generation2d.graph.notACluster", cluster_id, format!("\"{cluster_id}\" is no cluster; nothing was ungrouped."), format!("\"{cluster_id}\" ist kein Cluster; nichts wurde aufgelöst."));
            return Ok(());
        };
        let nested: Vec<Widget> = tree.neurons.iter().filter(|neuron| neuron.tree.is_some()).map(|neuron| renamed(inner_widget(neuron, flow), format!("{cluster_id}/{}", neuron.id))).collect();
        let exploded = hosted(self.graph, |host| {
            host.explode_cluster(cluster_id).map_err(|error| error.to_string())?;
            Ok(host.host_snapshot.clone())
        });
        let mut after = match exploded {
            Ok(after) => after,
            Err(error) => {
                nested.into_iter().for_each(Widget::retire_cold);
                return Err(error);
            }
        };
        for widget in nested {
            match after.widgets.iter_mut().find(|held| widget_id(held) == widget_id(&widget)) {
                Some(held) => std::mem::replace(held, widget).retire_cold(),
                None => widget.retire_cold(),
            }
        }
        let prefix = format!("{cluster_id}/");
        let restored: Vec<String> = after.widgets.iter().map(|widget| widget_id(widget).to_string()).filter(|id| id.starts_with(&prefix)).collect();
        let mut taken = self.widget_ids();
        for old in restored {
            let next = free_id(&old[prefix.len()..], |candidate| taken.iter().any(|id| id == candidate));
            taken.push(next.clone());
            if let Some(at) = after.widgets.iter().position(|widget| widget_id(widget) == old) {
                let widget = after.widgets.remove(at);
                after.widgets.insert(at, renamed(widget, next.clone()));
            }
            if let Some(layout) = after.layout.get(&old).cloned() {
                after.layout.remove(&old);
                after.layout.insert(next.clone(), layout);
            }
            for wire in &mut after.synapses {
                if wire.from == old {
                    wire.from.clone_from(&next);
                }
                if wire.to == old {
                    wire.to.clone_from(&next);
                }
            }
        }
        self.adopt(after, &[cluster_id.to_string()]);
        Ok(())
    }
    //#endregion 🔖️Clusters
}

/// ↔️ The leaves that turn `before` into `after`, in an order every leaf applies in: wires cut, nodes removed, nodes added
/// and replaced, nodes placed, wires drawn.
fn difference(before: &FlowHostSnapshot, after: &FlowHostSnapshot) -> Vec<Generation2dMutation> {
    let mut leaves: Vec<Generation2dMutation> = Vec::new();
    for wire in &before.synapses {
        if !after.synapses.contains(wire) {
            leaves.push(disconnect_synapse(wire.id.clone()));
        }
    }
    let survives = |id: &str| after.widgets.iter().any(|widget| widget_id(widget) == id);
    for widget in &before.widgets {
        let id = widget_id(widget);
        if !survives(id) {
            if before.layout.get(id).is_some() {
                leaves.push(clear_widget_layout(id.to_string()));
            }
            leaves.push(delete_widget(id.to_string()));
        }
    }
    for (at, widget) in after.widgets.iter().enumerate() {
        match before.widgets.iter().find(|held| widget_id(held) == widget_id(widget)) {
            None => leaves.push(create_widget(at, widget.clone())),
            Some(held) if held != widget => leaves.push(replace_widget(widget.clone())),
            Some(_) => {}
        }
    }
    for (id, layout) in after.layout.iter() {
        if before.layout.get(id) != Some(layout) && survives(id) {
            leaves.push(move_widget(id.clone(), layout.clone()));
        }
    }
    for (id, _) in before.layout.iter() {
        if after.layout.get(id).is_none() && survives(id) {
            leaves.push(clear_widget_layout(id.clone()));
        }
    }
    for (at, wire) in after.synapses.iter().enumerate() {
        if !before.synapses.contains(wire) {
            leaves.push(connect_synapse(at, wire.clone()));
        }
    }
    leaves
}
