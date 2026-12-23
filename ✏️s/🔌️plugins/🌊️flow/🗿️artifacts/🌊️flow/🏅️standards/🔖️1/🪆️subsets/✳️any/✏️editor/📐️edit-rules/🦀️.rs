//! 📐️ Flow edit rules: every editing gesture that changes the graph (remove, delete selection, disconnect, connect, rename, auto-layout, insert port) is resolved to the concrete intent
//! leaves of the composed Flow content child (`remove-edge`, `remove-node`, `insert-node`, `insert-edge`, `set-edge-endpoints`, `set-node-position`, `set-node-param`) while it is
//! applied to a working copy of that content the next row of the same gesture reads. The `FlowHost` stays the oracle of port compatibility, id minting and layout; the leaves are
//! built here from the payload and the content, never by differencing two contents.

use crate::editor::flow::calls::{nested_functions, rename_functions};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_flow::schema::mutations::{insert_edge, insert_node, remove_edge, remove_node, set_edge_endpoints, set_node_label, set_node_param, set_node_position, SemioFlowMutation};
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, FlowNode, PortRef, SemioFlowSnapshot};

/// 📋️ The schema a copied fragment of a Flow graph names itself with.
pub const FLOW_CLIPBOARD_SCHEMA: &str = "s.flow.clipboard";
/// 🪜️ How far a duplicated fragment steps aside from its source.
pub const FLOW_PASTE_STEP: f64 = 24.0;

/// 📋️ The nodes `node_ids` name, in child order, with the wires that run between two of them; `None` when they name no node.
pub fn copy_nodes(content: &SemioFlowSnapshot, node_ids: &[String]) -> Option<SemioFlowSnapshot> {
    let nodes: Vec<FlowNode> = content.nodes.iter().filter(|node| node_ids.contains(&node.id)).cloned().collect();
    if nodes.is_empty() {
        return None;
    }
    let held = |id: &str| nodes.iter().any(|node| node.id == id);
    let edges = content.edges.iter().filter(|edge| held(&edge.from.node) && held(&edge.to.node)).cloned().collect();
    Some(SemioFlowSnapshot { schema: FLOW_CLIPBOARD_SCHEMA.into(), nodes, edges })
}

/// 📤️ A copied fragment as clipboard text.
pub fn clipboard_text(fragment: &SemioFlowSnapshot) -> String {
    semio_framework_pack_json::to_json_string(fragment)
}

/// 📥️ The fragment a clipboard text holds; `None` for any other text, an empty fragment, a repeated node id or a wire that leaves the fragment.
pub fn clipboard_fragment(text: &str) -> Option<SemioFlowSnapshot> {
    let fragment: SemioFlowSnapshot = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    let held = |id: &str| fragment.nodes.iter().any(|node| node.id == id);
    let unique = fragment.nodes.iter().enumerate().all(|(at, node)| !node.id.is_empty() && fragment.nodes[..at].iter().all(|known| known.id != node.id));
    let closed = fragment.edges.iter().all(|edge| held(&edge.from.node) && held(&edge.to.node));
    (fragment.schema == FLOW_CLIPBOARD_SCHEMA && !fragment.nodes.is_empty() && unique && closed).then_some(fragment)
}

/// 🆔️ `id` when `taken` allows it, else the first `<stem>_<n>` it allows, the stem being `id` without a trailing `_<n>`.
pub fn free_node_id(id: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(id) {
        return id.into();
    }
    let stem = id.rsplit_once('_').filter(|(_, serial)| !serial.is_empty() && serial.bytes().all(|byte| byte.is_ascii_digit())).map_or(id, |(stem, _)| stem);
    (2u64..).map(|serial| format!("{stem}_{serial}")).find(|candidate| !taken(candidate)).unwrap_or_else(|| id.into())
}

/// 🏷️ How many hex digits of a command's identity a minted id carries.
const REPLICA_TAG_DIGITS: usize = 10;

/// 🌱️ `id` without the replica tag an earlier command gave it, and without what was appended after that tag.
pub fn replica_stem(id: &str) -> &str {
    let tagged = |rest: &str| rest.split('_').next().is_some_and(|tag| tag.len() == REPLICA_TAG_DIGITS && tag.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')));
    id.match_indices('_').find(|(at, _)| *at > 0 && tagged(&id[at + 1..])).map_or(id, |(at, _)| &id[..at])
}

/// 🪪️ The id the command `seed` names where the next free id would be `id`: its stem and a hash of the command identity and `id`, so two replicas minting at once never agree.
pub fn replica_id(seed: &str, id: &str) -> String {
    let mut hasher = semio_framework_hash::Sha256::new();
    hasher.update(seed.as_bytes());
    hasher.update(&[0]);
    hasher.update(id.as_bytes());
    format!("{}_{}", replica_stem(id), semio_framework_hash::hex_lower(&hasher.finalize()[..REPLICA_TAG_DIGITS / 2]))
}

/// ✏️ One gesture in progress: the content child as the gesture has left it and the concrete leaves it has emitted so far.
#[derive(Clone, Debug)]
pub struct ContentEdit {
    pub content: SemioFlowSnapshot,
    pub leaves: Vec<SemioFlowMutation>,
}

impl ContentEdit {
    /// 🏗️ Starts a gesture over `content`.
    pub fn new(content: SemioFlowSnapshot) -> Self {
        Self { content, leaves: Vec::new() }
    }

    /// 🪪️ Renames every node and wire this gesture added that `before` did not hold to its [`replica_id`], in the content and in every leaf.
    pub fn replica_unique(&mut self, before: &SemioFlowSnapshot, seed: &str) {
        let mut nodes: Vec<(String, String)> = Vec::new();
        let mut edges: Vec<(String, String)> = Vec::new();
        let held: Vec<String> = before.nodes.iter().flat_map(nested_functions).collect();
        for leaf in &self.leaves {
            match leaf {
                SemioFlowMutation::InsertNode(row) if before.nodes.iter().all(|known| known.id != row.node.id) && !held.contains(&row.node.id) => {
                    for id in std::iter::once(row.node.id.clone()).chain(nested_functions(&row.node).into_iter().filter(|inner| !held.contains(inner))) {
                        if nodes.iter().all(|(old, _)| *old != id) {
                            let new = replica_id(seed, &id);
                            nodes.push((id, new));
                        }
                    }
                }
                SemioFlowMutation::InsertEdge(row) if before.edges.iter().all(|known| known.id != row.edge.id) && edges.iter().all(|(old, _)| *old != row.edge.id) => edges.push((row.edge.id.clone(), replica_id(seed, &row.edge.id))),
                _ => {}
            }
        }
        let rename = |map: &[(String, String)], id: &mut String| {
            if let Some((_, new)) = map.iter().find(|(old, _)| old == id) {
                id.clone_from(new);
            }
        };
        let wire = |edge: &mut FlowEdge| {
            rename(&edges, &mut edge.id);
            rename(&nodes, &mut edge.from.node);
            rename(&nodes, &mut edge.to.node);
        };
        let added: Vec<String> = nodes.iter().map(|(old, _)| old.clone()).collect();
        self.content.nodes.iter_mut().filter(|node| added.contains(&node.id)).for_each(|node| rename_functions(node, &nodes));
        for leaf in &mut self.leaves {
            if let SemioFlowMutation::InsertNode(row) = leaf {
                if added.contains(&row.node.id) {
                    rename_functions(&mut row.node, &nodes);
                }
            }
        }
        self.content.nodes.iter_mut().for_each(|node| rename(&nodes, &mut node.id));
        self.content.edges.iter_mut().for_each(wire);
        for leaf in &mut self.leaves {
            match leaf {
                SemioFlowMutation::InsertNode(row) => rename(&nodes, &mut row.node.id),
                SemioFlowMutation::RemoveNode(row) => rename(&nodes, &mut row.id),
                SemioFlowMutation::SetNodePosition(row) => rename(&nodes, &mut row.id),
                SemioFlowMutation::SetNodeParam(row) => rename(&nodes, &mut row.id),
                SemioFlowMutation::SetNodeLabel(row) => rename(&nodes, &mut row.id),
                SemioFlowMutation::InsertEdge(row) => wire(&mut row.edge),
                SemioFlowMutation::RemoveEdge(row) => rename(&edges, &mut row.id),
                SemioFlowMutation::SetEdgeEndpoints(row) => {
                    rename(&edges, &mut row.id);
                    rename(&nodes, &mut row.from.node);
                    rename(&nodes, &mut row.to.node);
                }
                _ => {}
            }
        }
    }

    /// ➖️ Removes the edge `id`: one `remove-edge`. `false` when absent.
    pub fn remove_edge(&mut self, id: &str) -> bool {
        let Some(index) = self.content.edges.iter().position(|edge| edge.id == id) else { return false };
        self.content.edges.remove(index);
        self.leaves.push(SemioFlowMutation::RemoveEdge(remove_edge::RemoveEdge { id: id.into() }));
        true
    }

    /// ➖️ Removes the edges `edge_ids` and every edge touching `node_ids` (child order, so no edge ever dangles), then the nodes `node_ids`. `false` when nothing existed to remove.
    pub fn remove(&mut self, node_ids: &[String], edge_ids: &[String]) -> bool {
        let severed: Vec<String> = self.content.edges.iter().filter(|edge| edge_ids.contains(&edge.id) || node_ids.contains(&edge.from.node) || node_ids.contains(&edge.to.node)).map(|edge| edge.id.clone()).collect();
        let doomed: Vec<String> = self.content.nodes.iter().filter(|node| node_ids.contains(&node.id)).map(|node| node.id.clone()).collect();
        for id in &severed {
            self.remove_edge(id);
        }
        for id in &doomed {
            self.content.nodes.retain(|node| &node.id != id);
            self.leaves.push(SemioFlowMutation::RemoveNode(remove_node::RemoveNode { id: id.clone() }));
        }
        !severed.is_empty() || !doomed.is_empty()
    }

    /// 🧭️ Moves the node `id` to `(x, y)`: one `set-node-position`. `false` when absent or already there.
    pub fn set_position(&mut self, id: &str, x: f64, y: f64) -> bool {
        let Some(node) = self.content.nodes.iter_mut().find(|node| node.id == id) else { return false };
        let position = SemioPoint2 { x, y };
        if node.position == position {
            return false;
        }
        node.position = position.clone();
        self.leaves.push(SemioFlowMutation::SetNodePosition(set_node_position::SetNodePosition { id: id.into(), position }));
        true
    }

    /// 🎛️ Sets the param `key` of the node `id`: one `set-node-param`. `false` when the node is absent or already holds the value.
    pub fn set_param(&mut self, id: &str, key: &str, value: &str) -> bool {
        let Some(node) = self.content.nodes.iter_mut().find(|node| node.id == id) else { return false };
        match node.params.iter_mut().find(|param| param.key == key) {
            Some(param) if param.value == value => return false,
            Some(param) => param.value = value.into(),
            None => node.params.push(semio_s_artifact_stdio_semio_flow::schema::snapshot::FlowParam { key: key.into(), value: value.into() }),
        }
        self.leaves.push(SemioFlowMutation::SetNodeParam(set_node_param::SetNodeParam { id: id.into(), key: key.into(), value: value.into(), at: None }));
        true
    }

    /// 🔗️ Connects `edge`: `remove-edge` for every edge already entering its target port, then one `insert-edge`.
    pub fn connect(&mut self, edge: FlowEdge) {
        let entering: Vec<String> = self.content.edges.iter().filter(|known| known.to == edge.to).map(|known| known.id.clone()).collect();
        for id in &entering {
            self.remove_edge(id);
        }
        self.leaves.push(SemioFlowMutation::InsertEdge(insert_edge::InsertEdge::new(edge.clone())));
        self.content.edges.push(edge);
    }

    /// ➕️ Appends `node`: one `insert-node`.
    pub fn insert_node(&mut self, node: FlowNode) {
        self.leaves.push(SemioFlowMutation::InsertNode(insert_node::InsertNode { node: node.clone(), at: None }));
        self.content.nodes.push(node);
    }

    /// 📋️ Lays `fragment` down as new nodes and wires with free ids, its top left at `at` or one step beside where it was copied from; the caller settles them by their
    /// real footprints. Returns the new node ids in fragment order.
    pub fn paste(&mut self, fragment: &SemioFlowSnapshot, at: Option<(f64, f64)>) -> Vec<String> {
        let corner = fragment.nodes.iter().fold((f64::INFINITY, f64::INFINITY), |(x, y), node| (x.min(node.position.x), y.min(node.position.y)));
        let target = at.unwrap_or((corner.0 + FLOW_PASTE_STEP, corner.1 + FLOW_PASTE_STEP));
        let offset = (target.0 - corner.0, target.1 - corner.1);
        let mut renamed: Vec<(String, String)> = Vec::with_capacity(fragment.nodes.len());
        let held: Vec<String> = self.content.nodes.iter().flat_map(nested_functions).collect();
        for id in fragment.nodes.iter().map(|node| node.id.clone()).chain(fragment.nodes.iter().flat_map(nested_functions)) {
            let new = free_node_id(&id, |candidate| self.content.nodes.iter().any(|known| known.id == candidate) || held.iter().any(|known| known == candidate) || renamed.iter().any(|(_, taken)| taken == candidate));
            renamed.push((id, new));
        }
        for (node, (_, id)) in fragment.nodes.iter().zip(&renamed) {
            let mut copy = FlowNode { id: id.clone(), position: SemioPoint2 { x: node.position.x + offset.0, y: node.position.y + offset.1 }, ..node.clone() };
            rename_functions(&mut copy, &renamed);
            self.insert_node(copy);
        }
        let port = |end: &PortRef| PortRef { node: renamed.iter().find(|(old, _)| *old == end.node).map_or_else(|| end.node.clone(), |(_, new)| new.clone()), port: end.port.clone() };
        for edge in &fragment.edges {
            let id = (1u64..).map(|serial| format!("s{serial}")).find(|candidate| self.content.edges.iter().all(|known| known.id != *candidate)).unwrap_or_default();
            self.connect(FlowEdge { id, from: port(&edge.from), to: port(&edge.to), kind: edge.kind.clone() });
        }
        renamed.into_iter().take(fragment.nodes.len()).map(|(_, new)| new).collect()
    }

    /// 🔀️ Moves the ends of the wire `id`: `remove-edge` for every other wire entering the new target port, then one `set-edge-endpoints`. `false` when the wire is absent or already there.
    pub fn reconnect(&mut self, id: &str, from: PortRef, to: PortRef) -> bool {
        if !self.content.edges.iter().any(|edge| edge.id == id && (edge.from != from || edge.to != to)) {
            return false;
        }
        let entering: Vec<String> = self.content.edges.iter().filter(|known| known.id != id && known.to == to).map(|known| known.id.clone()).collect();
        for other in &entering {
            self.remove_edge(other);
        }
        for edge in self.content.edges.iter_mut().filter(|edge| edge.id == id) {
            edge.from = from.clone();
            edge.to = to.clone();
        }
        self.leaves.push(SemioFlowMutation::SetEdgeEndpoints(set_edge_endpoints::SetEdgeEndpoints { id: id.into(), from, to }));
        true
    }

    /// 🎛️ Edits one parameter of the node `id` in place. An operator and a function keep it in their `params` dictionary, where `null` takes the declared default back; a
    /// source or output node names one of its own fields, and a slider's label is its node label too. Refused by name for an unknown node or key and a value of the wrong shape.
    pub fn set_node_value(&mut self, id: &str, key: &str, value: &DslValue) -> Result<(), String> {
        let node = self.content.nodes.iter().find(|node| node.id == id).ok_or_else(|| format!("there is no node {id:?}"))?;
        let kind = node.kind.clone();
        if key.is_empty() || key.starts_with('$') {
            return Err(format!("{key:?} is no editable parameter"));
        }
        if matches!(kind.as_str(), "neuron" | "cluster") {
            let held = node.params.iter().find(|param| param.key == "params").map_or("{}", |param| param.value.as_str());
            let parsed: DslValue = semio_framework_pack_json::from_json_str(held, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| format!("the parameters of {id:?} are not readable: {error}"))?;
            let mut entries: Vec<(String, DslValue)> = parsed.as_object().ok_or_else(|| format!("the parameters of {id:?} are not a dictionary"))?.iter().map(|(name, value)| (name.clone(), value.clone())).collect();
            let at = entries.iter().position(|(name, _)| name == key);
            match (at, matches!(value, DslValue::Null)) {
                (Some(at), true) => drop(entries.remove(at)),
                (None, true) => {}
                (Some(at), false) => entries[at].1 = value.clone(),
                (None, false) => entries.push((key.to_string(), value.clone())),
            }
            self.set_param(id, "params", &semio_framework_pack_json::to_json_string(&DslValue::object(entries)));
            return Ok(());
        }
        let numeric = matches!((kind.as_str(), key), ("inputSlider", "value" | "min" | "max" | "step"));
        let textual = matches!((kind.as_str(), key), ("inputSlider", "label") | ("inputNote", "text") | ("inputImage", "src") | ("variable", "name" | "schema") | ("outputAction", "action") | ("outputExport", "format"));
        let text = match (value.as_str(), value.as_f64()) {
            (Some(text), _) if textual => text.to_string(),
            (_, Some(number)) if numeric && number.is_finite() => number.to_string(),
            _ if numeric || textual => return Err(format!("{key:?} of {id:?} does not take this value")),
            _ => return Err(format!("{id:?} has no parameter {key:?}")),
        };
        if key == "label" {
            self.set_label(id, &text);
        }
        self.set_param(id, key, &text);
        Ok(())
    }

    /// 🔤️ Sets the label of the node `id`: one `set-node-label`. `false` when the node is absent or already carries it.
    pub fn set_label(&mut self, id: &str, label: &str) -> bool {
        let Some(node) = self.content.nodes.iter_mut().find(|node| node.id == id) else { return false };
        if node.label == label {
            return false;
        }
        node.label = label.into();
        self.leaves.push(SemioFlowMutation::SetNodeLabel(set_node_label::SetNodeLabel { id: id.into(), label: label.into() }));
        true
    }

    /// 🏷️ Renames the node `old` to `new`: `insert-node` of the renamed copy at the same position in the child, `set-edge-endpoints` for every edge touching `old`, then `remove-node` of `old`.
    /// `false` when `old` is absent, `new` is empty or equals `old`, or `new` is taken.
    pub fn rename_node(&mut self, old: &str, new: &str) -> bool {
        let Some(index) = self.content.nodes.iter().position(|node| node.id == old) else { return false };
        if new.is_empty() || new == old || self.content.nodes.iter().any(|node| node.id == new) {
            return false;
        }
        let renamed = FlowNode { id: new.into(), ..self.content.nodes[index].clone() };
        self.leaves.push(SemioFlowMutation::InsertNode(insert_node::InsertNode { node: renamed.clone(), at: Some(index) }));
        self.content.nodes.insert(index, renamed);
        let repoint = |port: &PortRef| if port.node == old { PortRef { node: new.into(), port: port.port.clone() } } else { port.clone() };
        for edge in self.content.edges.iter_mut().filter(|edge| edge.from.node == old || edge.to.node == old) {
            edge.from = repoint(&edge.from);
            edge.to = repoint(&edge.to);
            self.leaves.push(SemioFlowMutation::SetEdgeEndpoints(set_edge_endpoints::SetEdgeEndpoints { id: edge.id.clone(), from: edge.from.clone(), to: edge.to.clone() }));
        }
        self.content.nodes.retain(|node| node.id != old);
        self.leaves.push(SemioFlowMutation::RemoveNode(remove_node::RemoveNode { id: old.into() }));
        true
    }

    /// 🔌️ Inserts a port at `index` on the input (`input` true) or output side of the node `id`, whose side now lists `ports`: `set-node-param` of the side's port list and one
    /// `set-edge-endpoints` for every edge on that side whose numeric port is at or past the insertion point.
    pub fn insert_port(&mut self, id: &str, input: bool, index: usize, ports: &[String]) {
        let insert_at = index.min(ports.len().saturating_sub(1));
        let key = if input { "inputPorts" } else { "outputPorts" };
        self.set_param(id, key, &serde_json::to_string(ports).unwrap_or_default());
        for edge in self.content.edges.iter_mut() {
            let side = if input { &mut edge.to } else { &mut edge.from };
            if side.node != id {
                continue;
            }
            if let Ok(old_index) = side.port.parse::<usize>() {
                if old_index >= insert_at {
                    side.port = (old_index + 1).to_string();
                    self.leaves.push(SemioFlowMutation::SetEdgeEndpoints(set_edge_endpoints::SetEdgeEndpoints { id: edge.id.clone(), from: edge.from.clone(), to: edge.to.clone() }));
                }
            }
        }
    }
}


