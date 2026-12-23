//! 🛠️ Ordered engine effects as typed Puzzle 2D mutations, each admitted against a private copy of the document.
use std::collections::{BTreeMap, BTreeSet};

use semio_os_kernel::{ColdMutation, DiffAlgebra, MutationAdmission, MutationDiff, apply_diff_cold_into};
use semio_s_artifact_puzzle_2d_mutations::Puzzle2dSnapshot;
use semio_s_artifact_puzzle_2d_mutations::standards::v1::subsets::any::schema::diff::Puzzle2dDiff;
use semio_s_artifact_puzzle_2d_mutations::standards::v1::subsets::any::schema::mutations::{
    AddNodeHandle, ChangeEdgeKind, ChangeEdgeLocked, ChangeEdgeTips, ChangeEdgeVisible, ChangeNodeAnchor, ChangeNodeIcon, ChangeNodeKind, ChangeNodeLocked,
    ChangeNodeRoot, ChangeNodeVisible, ConnectHandles, CreateNode, DeleteNode, DisconnectHandles, EditNodeText, MoveNode, Puzzle2dMutation, RemoveNodeHandle,
    ReplaceEdgeGeometry, ReplaceNodeGeometry, ReplaceNodeHandle, ScaleNode,
};
use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::records::{Puzzle2dEdge, Puzzle2dHandle, Puzzle2dNode, Puzzle2dNodeAnchor};
use semio_s_trinity_port_graph_rewriting::{Edge, Effect, Endpoint, Node, Port, Rule, Target, Value};

use crate::creation::{catalog_kind, free_angle, free_position, pair, prototype, templates};
use crate::projection::{extent, is_rectangle, port_id, project_puzzle2d};
use crate::refusal::{Puzzle2dElement, Puzzle2dRefusal};

const GEOMETRY: [&str; 8] = ["gap", "shift", "rise", "rotation", "turn", "tilt", "x", "y"];

type Admitted = Result<(), Puzzle2dRefusal>;

fn invalid(property: &str) -> Puzzle2dRefusal {
    Puzzle2dRefusal::InvalidValue { property: property.to_string() }
}

fn text<T: From<String>>(property: &str, value: Option<&Value>) -> Result<Option<T>, Puzzle2dRefusal> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok((!text.is_empty()).then(|| T::from(text.clone()))),
        Some(_) => Err(invalid(property)),
    }
}

fn number(property: &str, value: Option<&Value>) -> Result<Option<f64>, Puzzle2dRefusal> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(number)) if number.is_finite() => Ok(Some(*number)),
        Some(_) => Err(invalid(property)),
    }
}

fn boolean(property: &str, value: Option<&Value>) -> Result<Option<bool>, Puzzle2dRefusal> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(flag)) => Ok(Some(*flag)),
        Some(_) => Err(invalid(property)),
    }
}

fn locked(element: Puzzle2dElement, id: impl ToString, flag: Option<bool>) -> Admitted {
    if flag == Some(true) { Err(Puzzle2dRefusal::Locked { element, id: id.to_string() }) } else { Ok(()) }
}

fn geometry(node: &Puzzle2dNode) -> Puzzle2dMutation {
    ReplaceNodeGeometry { id: node.id.clone(), new_shape: node.shape.clone(), new_radius: node.radius, new_width: node.width, new_height: node.height }.into()
}

fn node_change(node: &mut Puzzle2dNode, property: &str, value: Option<&Value>) -> Result<Puzzle2dMutation, Puzzle2dRefusal> {
    let id = node.id.clone();
    Ok(match property {
        "text" | "name" => {
            node.text = text(property, value)?;
            EditNodeText { id, new_text: node.text.clone() }.into()
        }
        "iconKind" => {
            node.icon_kind = text(property, value)?;
            ChangeNodeIcon { id, new_icon_kind: node.icon_kind.clone() }.into()
        }
        "shape" => {
            node.shape = text(property, value)?;
            geometry(node)
        }
        "radius" => {
            node.radius = number(property, value)?;
            geometry(node)
        }
        "scale" => {
            node.scale = number(property, value)?;
            ScaleNode { id, new_scale: node.scale }.into()
        }
        "root" => {
            node.root = boolean(property, value)?;
            ChangeNodeRoot { id, new_root: node.root }.into()
        }
        "visible" => {
            node.visible = boolean(property, value)?;
            ChangeNodeVisible { id, new_visible: node.visible }.into()
        }
        "locked" => {
            node.locked = boolean(property, value)?;
            ChangeNodeLocked { id, new_locked: node.locked }.into()
        }
        "anchor" => {
            node.anchor = match value {
                None | Some(Value::Null) => Puzzle2dNodeAnchor::Fixed,
                Some(Value::String(anchor)) if anchor == "fixed" => Puzzle2dNodeAnchor::Fixed,
                Some(Value::String(anchor)) if anchor == "derived" => Puzzle2dNodeAnchor::Derived,
                Some(_) => return Err(invalid(property)),
            };
            ChangeNodeAnchor { id, new_anchor: node.anchor }.into()
        }
        _ => return Err(Puzzle2dRefusal::UnsupportedProperty { property: property.to_string() }),
    })
}

fn set_edge(edge: &mut Puzzle2dEdge, property: &str, value: Option<&Value>) -> Admitted {
    match property {
        "sourceTip" => edge.source_tip = text(property, value)?,
        "targetTip" => edge.target_tip = text(property, value)?,
        "visible" => edge.visible = boolean(property, value)?,
        "locked" => edge.locked = boolean(property, value)?,
        _ => {
            let amount = number(property, value)?.unwrap_or_default();
            *match property {
                "gap" => &mut edge.gap,
                "shift" => &mut edge.shift,
                "rise" => &mut edge.rise,
                "rotation" => &mut edge.rotation,
                "turn" => &mut edge.turn,
                "tilt" => &mut edge.tilt,
                "x" => &mut edge.x,
                "y" => &mut edge.y,
                _ => return Err(Puzzle2dRefusal::UnsupportedProperty { property: property.to_string() }),
            } = amount;
        }
    }
    Ok(())
}

/// 📥️ Admits effects one at a time; the mutations are published only by the caller that drove the whole run.
pub struct Puzzle2dAdmission {
    basis: Puzzle2dSnapshot,
    working: Puzzle2dSnapshot,
    handles: BTreeMap<(String, String), String>,
    assigned: BTreeSet<(String, String)>,
    relocated: BTreeMap<String, (f64, f64)>,
    removed: BTreeMap<String, (usize, String, String)>,
    mutations: Vec<Puzzle2dMutation>,
}

impl Puzzle2dAdmission {
    /// 🆕️ Admits the effects of `rule` on `snapshot`, whose projection resolved `handles`.
    #[must_use]
    pub fn new(snapshot: &Puzzle2dSnapshot, rule: &Rule, handles: BTreeMap<(String, String), String>) -> Self {
        Self {
            basis: snapshot.clone(),
            working: snapshot.clone(),
            handles,
            assigned: rule.assignments.iter().map(|assignment| (assignment.var.clone(), assignment.property.clone())).collect(),
            relocated: BTreeMap::new(),
            removed: BTreeMap::new(),
            mutations: Vec::new(),
        }
    }

    /// 🔢️ Mutations admitted so far.
    #[must_use]
    pub fn changes(&self) -> usize {
        self.mutations.len()
    }

    /// 🧳️ Hands over the admitted mutations.
    pub fn take(&mut self) -> Vec<Puzzle2dMutation> {
        std::mem::take(&mut self.mutations)
    }

    /// 🔍️ Admits one effect; `true` says that `next` was part of it and is already admitted.
    ///
    /// # Errors
    /// Refuses edits of locked elements, incompatible or occupied handles and everything Puzzle 2D cannot express.
    pub fn admit(&mut self, effect: &Effect, next: Option<&Effect>) -> Result<bool, Puzzle2dRefusal> {
        match effect {
            Effect::CreateNode(node) => self.create_node(node)?,
            Effect::DeleteNode(id) => self.delete_node(id)?,
            Effect::CreateEdge(edge) => self.create_edge(edge)?,
            Effect::DeleteEdge(id) => return self.delete_edge(id, next),
            Effect::SetProperty { target: Target::Node(id), property, value } => {
                let mut node = self.editable(id)?;
                let mutation = node_change(&mut node, property, value.as_ref())?;
                self.publish(mutation)?;
            }
            Effect::SetProperty { target: Target::Edge(id), property, value } => self.change_edge(id, property, value.as_ref())?,
            Effect::Rename { node, name } => {
                let node = self.editable(node)?;
                self.publish(EditNodeText { id: node.id, new_text: (!name.is_empty()).then(|| name.as_str().into()) }.into())?;
            }
            Effect::Move { node, x, y } => {
                let found = self.editable(node)?;
                let (engine_x, engine_y) = self.relocated.get(node).copied().unwrap_or((found.x, found.y));
                let (new_x, new_y) = (if *x == engine_x { found.x } else { *x }, if *y == engine_y { found.y } else { *y });
                if let Some(known) = self.relocated.get_mut(node) {
                    *known = (*x, *y);
                }
                self.publish(MoveNode { id: found.id, new_x, new_y }.into())?;
            }
            Effect::Resize { node, width, height } => {
                let mut found = self.editable(node)?;
                if is_rectangle(&found) {
                    (found.width, found.height) = (Some(*width), Some(*height));
                } else {
                    let diameter = extent(&found).0;
                    found.radius = Some(if *width == diameter { *height } else { *width } / 2.0);
                }
                self.publish(geometry(&found))?;
            }
            Effect::SetKind { node, kind } => {
                let found = self.editable(node)?;
                self.known_kind(kind)?;
                self.publish(ChangeNodeKind { id: found.id, new_node_kind: (!kind.is_empty()).then(|| kind.as_str().into()) }.into())?;
            }
            Effect::SetPorts { node, ports } => self.set_ports(node, ports)?,
        }
        Ok(false)
    }

    fn publish(&mut self, mutation: Puzzle2dMutation) -> Admitted {
        let outcome = match mutation.diff(&self.working).admit() {
            MutationAdmission::Admitted(outcome) => outcome,
            MutationAdmission::Refused(outcome) => {
                let (diff, messages) = outcome.into_parts();
                MutationDiff::<Puzzle2dSnapshot>::retire_cold(diff);
                return Err(Puzzle2dRefusal::Mutation { message: messages.into_iter().map(|message| message.message).collect::<Vec<_>>().join(", ") });
            }
        };
        let (diff, _): (Puzzle2dDiff, _) = outcome.into_parts();
        if DiffAlgebra::<Puzzle2dSnapshot>::is_empty(&diff) {
            MutationDiff::<Puzzle2dSnapshot>::retire_cold(diff);
            return Ok(());
        }
        let applied = apply_diff_cold_into(&diff, &mut self.working);
        MutationDiff::<Puzzle2dSnapshot>::retire_cold(diff);
        applied.map_err(|error| Puzzle2dRefusal::Mutation { message: error.to_string() })?;
        self.mutations.push(mutation);
        Ok(())
    }

    fn node(&self, id: &str) -> Result<&Puzzle2dNode, Puzzle2dRefusal> {
        self.working.nodes.iter().find(|node| node.id.eq_str(id)).ok_or_else(|| Puzzle2dRefusal::UnknownElement { id: id.to_string() })
    }

    fn editable(&self, id: &str) -> Result<Puzzle2dNode, Puzzle2dRefusal> {
        let node = self.node(id)?;
        locked(Puzzle2dElement::Node, id, node.locked)?;
        Ok(node.clone())
    }

    fn edge(&self, id: &str) -> Result<(usize, &Puzzle2dEdge), Puzzle2dRefusal> {
        self.working.edges.iter().enumerate().find(|(_, edge)| edge.id.eq_str(id)).ok_or_else(|| Puzzle2dRefusal::UnknownElement { id: id.to_string() })
    }

    fn handle(&self, id: &str) -> Option<&Puzzle2dHandle> {
        self.working.nodes.iter().flat_map(|node| node.handles.iter()).find(|handle| handle.id.eq_str(id))
    }

    fn open_handle(&self, id: &str) -> Result<&Puzzle2dHandle, Puzzle2dRefusal> {
        let handle = self.handle(id).ok_or_else(|| Puzzle2dRefusal::UnknownElement { id: id.to_string() })?;
        locked(Puzzle2dElement::Handle, id, handle.locked)?;
        Ok(handle)
    }

    fn known_kind(&self, kind: &str) -> Admitted {
        if kind.is_empty() {
            return Ok(());
        }
        match catalog_kind(&self.basis, kind) {
            Some(entry) if entry.is_abstract => Err(Puzzle2dRefusal::AbstractKind { kind: kind.to_string() }),
            Some(_) => Ok(()),
            None if prototype(&self.basis, kind).is_some() => Ok(()),
            None => Err(Puzzle2dRefusal::UnknownKind { element: Puzzle2dElement::Node, kind: kind.to_string() }),
        }
    }

    fn known_handle_kind(&self, kind: &str) -> Admitted {
        let known = kind.is_empty()
            || self.basis.meta.kind_catalogs.as_ref().is_some_and(|catalogs| {
                catalogs.handles.iter().any(|entry| entry.id.eq_str(kind))
                    || catalogs.nodes.iter().flat_map(|entry| entry.handles.iter()).any(|template| template.handle_kind.as_ref().is_some_and(|other| other.eq_str(kind)))
            })
            || self.basis.nodes.iter().flat_map(|node| node.handles.iter()).any(|handle| handle.handle_kind.as_ref().is_some_and(|other| other.eq_str(kind)))
            || self.basis.meta.kind_compatibility.iter().any(|row| row.source.eq_str(kind) || row.target.eq_str(kind));
        if known { Ok(()) } else { Err(Puzzle2dRefusal::UnknownKind { element: Puzzle2dElement::Handle, kind: kind.to_string() }) }
    }

    fn compatible(&self, source: &str, target: &str) -> Admitted {
        let kind = |id: &str| self.handle(id).and_then(|handle| handle.handle_kind.as_ref()).map(|kind| kind.to_string_owner()).unwrap_or_default();
        let (source, target) = (kind(source), kind(target));
        let rows = &self.working.meta.kind_compatibility;
        let admitted = rows.len() == 0
            || source.is_empty()
            || target.is_empty()
            || rows.iter().any(|row| (row.source.eq_str(&source) && row.target.eq_str(&target)) || (row.bidirectional && row.source.eq_str(&target) && row.target.eq_str(&source)));
        if admitted { Ok(()) } else { Err(Puzzle2dRefusal::IncompatibleKinds { source, target }) }
    }

    fn new_handle(&mut self, node: &str, port: &str, mut handle: Puzzle2dHandle) -> Result<Puzzle2dHandle, Puzzle2dRefusal> {
        let id = format!("{node}:{port}");
        if self.handle(&id).is_some() {
            return Err(Puzzle2dRefusal::AmbiguousHandle { handle: id });
        }
        self.handles.insert((node.to_string(), port.to_string()), id.clone());
        handle.id = id.into();
        Ok(handle)
    }

    fn create_node(&mut self, node: &Node) -> Admitted {
        let id = node.id.as_str();
        if self.working.nodes.iter().any(|other| other.id.eq_str(id)) {
            return Err(Puzzle2dRefusal::DuplicateId { element: Puzzle2dElement::Node, id: id.to_string() });
        }
        self.known_kind(&node.kind)?;
        let basis = prototype(&self.basis, &node.kind);
        let mut next = Puzzle2dNode {
            id: id.into(),
            node_kind: (!node.kind.is_empty()).then(|| node.kind.as_str().into()),
            shape: basis.and_then(|basis| basis.shape.clone()),
            radius: basis.and_then(|basis| basis.radius),
            width: basis.and_then(|basis| basis.width),
            height: basis.and_then(|basis| basis.height),
            icon_kind: basis.and_then(|basis| basis.icon_kind.clone()),
            scale: basis.and_then(|basis| basis.scale),
            text: (!node.name.is_empty()).then(|| node.name.as_str().into()),
            x: node.x,
            y: node.y,
            ..Puzzle2dNode::default()
        };
        for (property, value) in &node.properties {
            node_change(&mut next, property, Some(value))?;
        }
        let var = id.rsplit_once('-').map_or(id, |(var, _)| var);
        let assigns = |property: &str| self.assigned.contains(&(var.to_string(), property.to_string()));
        let (wide, tall, placed) = (assigns("width"), assigns("height"), assigns("x") || assigns("y"));
        if is_rectangle(&next) {
            next.width = if wide { Some(node.width) } else { next.width };
            next.height = if tall { Some(node.height) } else { next.height };
        } else if wide || tall {
            next.radius = Some(if wide { node.width } else { node.height } / 2.0);
        }
        let templates = templates(&self.basis, &node.kind);
        let ports: Vec<(String, String)> = node.ports.iter().map(|port| (port.id.clone(), port.kind.clone())).collect();
        let (paired, unused) = pair(&ports, &templates);
        let mut angles: Vec<f64> = paired.iter().flatten().chain(&unused).map(|&index| templates[index].handle.angle).collect();
        for ((port, kind), template) in ports.iter().zip(paired) {
            let handle = match template {
                Some(index) => templates[index].handle.clone(),
                None => {
                    self.known_handle_kind(kind)?;
                    let angle = free_angle(&angles);
                    angles.push(angle);
                    Puzzle2dHandle { handle_kind: (!kind.is_empty()).then(|| kind.as_str().into()), angle, ..Puzzle2dHandle::default() }
                }
            };
            let handle = self.new_handle(id, port, handle)?;
            next.handles.push(handle);
        }
        for index in unused {
            let mut port = templates[index].port.clone();
            while self.handles.contains_key(&(id.to_string(), port.clone())) {
                port.push('-');
            }
            let handle = self.new_handle(id, &port, templates[index].handle.clone())?;
            next.handles.push(handle);
        }
        if !placed {
            let (x, y) = free_position(&self.working, &next);
            if (x, y) != (next.x, next.y) {
                self.relocated.insert(id.to_string(), (next.x, next.y));
                (next.x, next.y) = (x, y);
            }
        }
        self.publish(CreateNode { node: next, index: None }.into())
    }

    fn delete_node(&mut self, id: &str) -> Admitted {
        let node = self.editable(id)?;
        for handle in node.handles.iter() {
            locked(Puzzle2dElement::Handle, &handle.id, handle.locked)?;
        }
        for edge in &self.working.edges {
            if node.handles.iter().any(|handle| handle.id == edge.source || handle.id == edge.target) {
                locked(Puzzle2dElement::Edge, &edge.id, edge.locked)?;
            }
        }
        self.publish(DeleteNode { id: node.id }.into())
    }

    fn resolve(&self, edge: &str, endpoint: &Endpoint) -> Result<String, Puzzle2dRefusal> {
        let port = endpoint.port.as_ref().ok_or_else(|| Puzzle2dRefusal::PortRequired { edge: edge.to_string() })?;
        self.handles
            .get(&(endpoint.node.clone(), port.clone()))
            .cloned()
            .ok_or_else(|| Puzzle2dRefusal::UnknownHandle { edge: edge.to_string(), handle: format!("{}:{port}", endpoint.node) })
    }

    fn delete_edge(&mut self, id: &str, next: Option<&Effect>) -> Result<bool, Puzzle2dRefusal> {
        let (index, edge) = self.edge(id)?;
        locked(Puzzle2dElement::Edge, id, edge.locked)?;
        let (source, target) = (edge.source.to_string_owner(), edge.target.to_string_owner());
        let kind = edge.edge_kind.as_ref().map(|kind| kind.to_string_owner()).unwrap_or_default();
        self.open_handle(&source)?;
        self.open_handle(&target)?;
        if let Some(Effect::CreateEdge(after)) = next {
            if after.id == id && self.resolve(id, &after.source)? == source && self.resolve(id, &after.target)? == target {
                if after.kind != kind {
                    self.publish(ChangeEdgeKind { id: id.into(), new_edge_kind: (!after.kind.is_empty()).then(|| after.kind.as_str().into()) }.into())?;
                }
                return Ok(true);
            }
        }
        self.removed.insert(id.to_string(), (index, source, target));
        self.publish(DisconnectHandles { id: id.into() }.into())?;
        Ok(false)
    }

    fn create_edge(&mut self, edge: &Edge) -> Admitted {
        let id = edge.id.as_str();
        if self.working.edges.iter().any(|other| other.id.eq_str(id)) {
            return Err(Puzzle2dRefusal::DuplicateId { element: Puzzle2dElement::Edge, id: id.to_string() });
        }
        let (source, target) = (self.resolve(id, &edge.source)?, self.resolve(id, &edge.target)?);
        let former = self.removed.remove(id);
        let kept = |handle: &str| former.as_ref().is_some_and(|(_, a, b)| a == handle || b == handle);
        if source == target {
            return Err(Puzzle2dRefusal::SameHandle { handle: source });
        }
        for handle in [&source, &target] {
            self.open_handle(handle)?;
            if !kept(handle) && self.working.edges.iter().any(|other| other.source.eq_str(handle) || other.target.eq_str(handle)) {
                return Err(Puzzle2dRefusal::HandleOccupied { handle: handle.clone() });
            }
        }
        if !former.as_ref().is_some_and(|(_, a, b)| *a == source && *b == target) {
            self.compatible(&source, &target)?;
        }
        let mut record = Puzzle2dEdge::default();
        for (property, value) in &edge.properties {
            set_edge(&mut record, property, Some(value))?;
        }
        self.publish(
            ConnectHandles {
                id: id.into(),
                source: source.into(),
                target: target.into(),
                edge_kind: (!edge.kind.is_empty()).then(|| edge.kind.as_str().into()),
                gap: record.gap,
                shift: record.shift,
                rise: record.rise,
                rotation: record.rotation,
                turn: record.turn,
                tilt: record.tilt,
                x: record.x,
                y: record.y,
                source_tip: record.source_tip,
                target_tip: record.target_tip,
                tolerance: None,
                index: former.map(|(index, ..)| index),
            }
            .into(),
        )?;
        if record.visible.is_some() {
            self.publish(ChangeEdgeVisible { id: id.into(), new_visible: record.visible }.into())?;
        }
        if record.locked.is_some() {
            self.publish(ChangeEdgeLocked { id: id.into(), new_locked: record.locked }.into())?;
        }
        Ok(())
    }

    fn change_edge(&mut self, id: &str, property: &str, value: Option<&Value>) -> Admitted {
        let (_, edge) = self.edge(id)?;
        locked(Puzzle2dElement::Edge, id, edge.locked)?;
        let mut next = edge.clone();
        set_edge(&mut next, property, value)?;
        let mutation = match property {
            "sourceTip" | "targetTip" => ChangeEdgeTips { id: next.id, new_source_tip: next.source_tip, new_target_tip: next.target_tip }.into(),
            "visible" => ChangeEdgeVisible { id: next.id, new_visible: next.visible }.into(),
            "locked" => ChangeEdgeLocked { id: next.id, new_locked: next.locked }.into(),
            _ if GEOMETRY.contains(&property) => ReplaceEdgeGeometry {
                id: next.id,
                new_gap: next.gap,
                new_shift: next.shift,
                new_rise: next.rise,
                new_rotation: next.rotation,
                new_turn: next.turn,
                new_tilt: next.tilt,
                new_x: next.x,
                new_y: next.y,
            }
            .into(),
            _ => return Err(Puzzle2dRefusal::UnsupportedProperty { property: property.to_string() }),
        };
        self.publish(mutation)
    }

    fn set_ports(&mut self, id: &str, ports: &[Port]) -> Admitted {
        let node = self.editable(id)?;
        for handle in node.handles.iter() {
            let own = handle.id.to_string_owner();
            let port = port_id(id, &own);
            match ports.iter().find(|wanted| wanted.id == port) {
                None => {
                    locked(Puzzle2dElement::Handle, &own, handle.locked)?;
                    self.publish(RemoveNodeHandle { node_id: node.id.clone(), handle_id: handle.id.clone() }.into())?;
                }
                Some(wanted) if wanted.kind != handle.handle_kind.as_ref().map(|kind| kind.to_string_owner()).unwrap_or_default() => {
                    locked(Puzzle2dElement::Handle, &own, handle.locked)?;
                    self.known_handle_kind(&wanted.kind)?;
                    let new_handle = Puzzle2dHandle { handle_kind: (!wanted.kind.is_empty()).then(|| wanted.kind.as_str().into()), ..handle.clone() };
                    self.publish(ReplaceNodeHandle { node_id: node.id.clone(), handle_id: handle.id.clone(), new_handle }.into())?;
                    for edge in &self.working.edges {
                        if edge.source == handle.id || edge.target == handle.id {
                            self.compatible(&edge.source.to_string_owner(), &edge.target.to_string_owner())?;
                        }
                    }
                }
                Some(_) => {}
            }
        }
        let mut angles: Vec<f64> = node.handles.iter().map(|handle| handle.angle).collect();
        for wanted in ports {
            if node.handles.iter().any(|handle| port_id(id, &handle.id.to_string_owner()) == wanted.id) {
                continue;
            }
            self.known_handle_kind(&wanted.kind)?;
            let angle = free_angle(&angles);
            angles.push(angle);
            let handle = Puzzle2dHandle { handle_kind: (!wanted.kind.is_empty()).then(|| wanted.kind.as_str().into()), angle, ..Puzzle2dHandle::default() };
            let handle = self.new_handle(id, &wanted.id, handle)?;
            self.publish(AddNodeHandle { node_id: node.id.clone(), handle, index: None }.into())?;
        }
        Ok(())
    }
}

/// 🛠️ Admits a whole ordered effect list against a private copy before returning any mutation.
///
/// # Errors
/// Refuses the batch as soon as one effect cannot be admitted.
pub fn prepare_puzzle2d_effects(snapshot: &Puzzle2dSnapshot, effects: &[Effect]) -> Result<Vec<Puzzle2dMutation>, Puzzle2dRefusal> {
    let mut admission = Puzzle2dAdmission::new(snapshot, &Rule::default(), project_puzzle2d(snapshot)?.handles);
    let mut at = 0;
    while let Some(effect) = effects.get(at) {
        at += 1 + usize::from(admission.admit(effect, effects.get(at + 1))?);
    }
    Ok(admission.take())
}
