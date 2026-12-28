//! 🧩️ Rewrites a Puzzle 5D document with Trinity port graph rules and admits the result as typed Puzzle mutations.

#![allow(clippy::result_large_err)]

use semio_s_artifact_puzzle_5d_snapshot::Puzzle5dSnapshot;
use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records::{
    Puzzle5dFastener, Puzzle5dGrip, Puzzle5dGrip2d, Puzzle5dGrip3d, Puzzle5dKindCatalogs,
    Puzzle5dPart, Puzzle5dPart2d, Puzzle5dPartAnchor, Puzzle5dPart3d, Puzzle5dScale,
};
use semio_s_artifact_puzzle_5d_mut_any_5::standards::v1::subsets::any::schema::mutations::{self, Puzzle5dMutation};
use semio_os_kernel::{ColdMutation, DiffAlgebra, MutationAdmission, MutationDiff, apply_diff_cold_into};
use semio_framework_value::{FromValue, ToValue};
use semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::graph_manifest::puzzle5d_default::puzzle5d_default_manifest;
use semio_s_artifact_trinity_rewriting_inferences::{compile_rule, effective_bindings, Rule};
pub use semio_s_trinity_port_graph_rewriting as engine;
use engine::{Edge, Effect, Endpoint, Node, Outcome, PatternPort, Port, PortDirection, PortGraph, Progress, Properties, Rewrite, Target, Value};
use std::collections::{BTreeMap, BTreeSet};

const PART: &str = "Part";
const GRIP: &str = "Grip";
const FASTENER: &str = "Fastener";
const POSE: [&str; 8] = ["gap", "shift", "rise", "rotation", "turn", "tilt", "x", "y"];

/// 🧮️ Largest number of typed mutations one rewrite publishes as a single undoable group.
pub const PUZZLE5D_REWRITE_MAXIMUM_CHANGES: usize = 4_096;

/// ⚠️ A named refusal in English and German; the document stays untouched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Puzzle5dRewriteError {
    pub name: &'static str,
    pub english: String,
    pub german: String,
}

impl std::fmt::Display for Puzzle5dRewriteError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {} / {}", self.name, self.english, self.german)
    }
}

impl std::error::Error for Puzzle5dRewriteError {}

fn refuse(name: &'static str, english: impl Into<String>, german: impl Into<String>) -> Puzzle5dRewriteError {
    Puzzle5dRewriteError { name, english: english.into(), german: german.into() }
}

fn invalid(subject: impl std::fmt::Display) -> Puzzle5dRewriteError {
    refuse("invalid-value", format!("Invalid value: {subject}."), format!("Ungültiger Wert: {subject}."))
}

fn unknown(subject: impl std::fmt::Display) -> Puzzle5dRewriteError {
    refuse("unknown", format!("Unknown or missing: {subject}."), format!("Unbekannt oder fehlend: {subject}."))
}

fn duplicate(subject: impl std::fmt::Display) -> Puzzle5dRewriteError {
    refuse("duplicate-id", format!("Duplicate id: {subject}."), format!("Doppelte Id: {subject}."))
}

fn unsupported(subject: impl std::fmt::Display) -> Puzzle5dRewriteError {
    refuse("unsupported-property", format!("{subject} cannot be rewritten."), format!("{subject} kann nicht umgeschrieben werden."))
}

fn locked(id: &str) -> Puzzle5dRewriteError {
    refuse("locked", format!("Puzzle part {id} is locked."), format!("Puzzle-Teil {id} ist gesperrt."))
}

fn valid_id(id: &str) -> Result<(), Puzzle5dRewriteError> {
    if id.is_empty() || id.contains(':') {
        return Err(invalid(format!("identifier {id:?}")));
    }
    Ok(())
}

fn field_bag(value: &impl ToValue) -> Properties {
    Properties::from_value(value.to_value()).expect("Puzzle 5D records encode as property bags")
}

fn grip_kind(grip: &Puzzle5dGrip) -> Option<&str> {
    grip.grip_kind.as_deref().filter(|kind| !kind.is_empty())
        .or(grip.grip_2d.grip_kind.as_deref()).filter(|kind| !kind.is_empty())
}

fn port_kind(grip: &Puzzle5dGrip) -> String {
    grip_kind(grip).unwrap_or(GRIP).to_owned()
}

fn puzzle_endpoint(key: &str) -> Result<(&str, &str), Puzzle5dRewriteError> {
    let (part, grip) = key.split_once(':').ok_or_else(|| invalid(format!("grip endpoint {key:?}")))?;
    valid_id(part)?;
    valid_id(grip)?;
    Ok((part, grip))
}

fn pose(fastener: &Puzzle5dFastener) -> [f64; 8] {
    [fastener.gap, fastener.shift, fastener.rise, fastener.rotation, fastener.turn, fastener.tilt, fastener.x, fastener.y]
}

/// 🕸️ Maps placed parts to nodes, grips to undirected ports, and fasteners to edges between the same grips.
///
/// # Errors
/// Refuses invalid or duplicate ids, unknown grips and non-finite numbers.
pub fn graph_from_puzzle5d(snapshot: &Puzzle5dSnapshot) -> Result<PortGraph, Puzzle5dRewriteError> {
    let mut nodes = Vec::with_capacity(snapshot.parts.len());
    for part in &snapshot.parts {
        valid_id(&part.id)?;
        for grip in &part.grips {
            valid_id(&grip.id)?;
        }
        let mut properties: Properties = field_bag(&part.part_2d).into_iter().chain(field_bag(&part.part_3d)).collect();
        properties.remove("x");
        properties.remove("y");
        properties.insert("anchor".into(), Value::from_value(part.anchor.to_value()).map_err(invalid)?);
        nodes.push(Node {
            id: part.id.clone(),
            kind: part.part_kind.clone().unwrap_or_else(|| PART.into()),
            name: part.part_2d.text.clone().unwrap_or_else(|| part.id.clone()),
            x: part.part_2d.x, y: part.part_2d.y,
            width: part.part_2d.width.unwrap_or_default(), height: part.part_2d.height.unwrap_or_default(),
            ports: part.grips.iter().map(|grip| Port { id: grip.id.clone(), kind: port_kind(grip), direction: PortDirection::Undirected, properties: Properties::new() }).collect(),
            properties,
        });
    }
    let mut edges = Vec::with_capacity(snapshot.fasteners.len());
    for fastener in &snapshot.fasteners {
        valid_id(&fastener.id)?;
        let endpoint = |key: &str| puzzle_endpoint(key).map(|(part, grip)| Endpoint { node: part.to_owned(), port: Some(grip.to_owned()) });
        edges.push(Edge {
            id: fastener.id.clone(),
            kind: fastener.fastener_kind.clone().unwrap_or_else(|| FASTENER.into()),
            source: endpoint(&fastener.source)?,
            target: endpoint(&fastener.target)?,
            properties: POSE.into_iter().zip(pose(fastener)).map(|(key, value)| (key.into(), Value::Number(value))).collect(),
        });
    }
    PortGraph::from_parts(nodes, edges).map_err(|problems| invalid(format!("{problems:?}")))
}

fn check_finite(value: &Value) -> bool {
    match value {
        Value::Number(number) => number.is_finite(),
        Value::Array(items) => items.iter().all(check_finite),
        Value::Object(items) => items.values().all(check_finite),
        _ => true,
    }
}

fn decode<T: FromValue>(key: &str, value: &Value) -> Result<T, Puzzle5dRewriteError> {
    if !check_finite(value) {
        return Err(invalid(format!("{key} must be finite")));
    }
    T::from_value(value.to_value()).map_err(|error| invalid(format!("{key}: {error}")))
}

fn number(key: &str, value: &Value) -> Result<f64, Puzzle5dRewriteError> {
    value.as_f64().filter(|number| number.is_finite()).ok_or_else(|| invalid(format!("{key} requires a finite number")))
}

fn dimensions(id: String, view: &Puzzle5dPart2d) -> Puzzle5dMutation {
    mutations::replace_part_2d_geometry(id, view.shape.clone(), view.radius, view.width, view.height)
}

fn node_property(part: &Puzzle5dPart, key: &str, value: &Value) -> Result<Puzzle5dMutation, Puzzle5dRewriteError> {
    let id = part.id.clone();
    if part.part_2d.locked == Some(true) && key != "locked" {
        return Err(locked(&id));
    }
    Ok(match key {
        "name" | "text" => mutations::edit_part_2d_text(id, decode(key, value)?),
        "iconKind" => mutations::change_part_2d_icon(id, decode(key, value)?),
        "hidden" => mutations::change_part_2d_hidden(id, decode(key, value)?),
        "locked" => mutations::change_part_2d_locked(id, decode(key, value)?),
        "label" => mutations::edit_part_3d_label(id, decode(key, value)?),
        "meshUrl" => mutations::change_part_3d_mesh(id, decode(key, value)?),
        "origin" => mutations::move_part_3d(id, decode(key, value)?),
        "orientation" => mutations::rotate_part_3d(id, decode(key, value)?),
        "scale" => mutations::scale_part_3d(id, decode::<Option<Puzzle5dScale>>(key, value)?),
        "anchor" => mutations::change_part_anchor(id, decode::<Puzzle5dPartAnchor>(key, value)?),
        "shape" | "radius" | "width" | "height" => {
            let mut view = part.part_2d.clone();
            match key {
                "shape" => view.shape = decode(key, value)?,
                "radius" => view.radius = decode(key, value)?,
                "width" => view.width = decode(key, value)?,
                _ => view.height = decode(key, value)?,
            }
            dimensions(id, &view)
        }
        _ => return Err(unsupported(key)),
    })
}

fn fastener_pose(id: String, [gap, shift, rise, rotation, turn, tilt, x, y]: [f64; 8]) -> Puzzle5dMutation {
    mutations::replace_fastener_geometry(mutations::ReplaceFastenerGeometry {
        id, new_gap: gap, new_shift: shift, new_rise: rise, new_rotation: rotation,
        new_turn: turn, new_tilt: tilt, new_x: x, new_y: y,
    })
}

fn find_part<'a>(snapshot: &'a Puzzle5dSnapshot, id: &str) -> Result<&'a Puzzle5dPart, Puzzle5dRewriteError> {
    snapshot.parts.iter().find(|part| part.id == id).ok_or_else(|| unknown(format!("part {id}")))
}

fn find_fastener<'a>(snapshot: &'a Puzzle5dSnapshot, id: &str) -> Result<&'a Puzzle5dFastener, Puzzle5dRewriteError> {
    snapshot.fasteners.iter().find(|fastener| fastener.id == id).ok_or_else(|| unknown(format!("fastener {id}")))
}

fn property_mutation(snapshot: &Puzzle5dSnapshot, target: &Target, key: &str, value: &Value) -> Result<Puzzle5dMutation, Puzzle5dRewriteError> {
    match target {
        Target::Node(id) => node_property(find_part(snapshot, id)?, key, value),
        Target::Edge(id) => {
            let index = POSE.iter().position(|field| *field == key).ok_or_else(|| unsupported(key))?;
            let mut values = pose(find_fastener(snapshot, id)?);
            values[index] = number(key, value)?;
            Ok(fastener_pose(id.clone(), values))
        }
    }
}

/// 🪝️ The grips a part of `kind` carries: the catalogue's templates, else those of the first placed part of that kind.
fn grip_templates(basis: &Puzzle5dSnapshot, catalog: &Puzzle5dKindCatalogs, kind: &str) -> Vec<Puzzle5dGrip> {
    if let Some(entry) = catalog.parts.iter().find(|entry| entry.id == kind).filter(|entry| !entry.grips.is_empty()) {
        return entry.grips.iter().enumerate().map(|(index, template)| Puzzle5dGrip {
            id: if template.id.is_empty() { format!("v{index}") } else { template.id.clone() },
            grip_kind: template.grip_kind.clone(),
            grip_2d: Puzzle5dGrip2d { angle: template.angle_2d.unwrap_or_default(), radius: template.radius_2d, ..Default::default() },
            grip_3d: Puzzle5dGrip3d {
                position: template.point, direction: Some(template.direction), radius: template.radius,
                label: (!template.label.is_empty()).then(|| template.label.clone()),
            },
        }).collect();
    }
    basis.parts.iter().find(|part| part.part_kind.as_deref() == Some(kind)).map(|part| part.grips.clone()).unwrap_or_default()
}

/// 🤝️ Pairs declared ports with templates, first by id and then by grip kind; returns each port's template and the unused ones.
fn pair(ports: &[(String, String)], templates: &[Puzzle5dGrip]) -> (Vec<Option<usize>>, Vec<usize>) {
    let mut used = vec![false; templates.len()];
    let mut paired = vec![None; ports.len()];
    for by_id in [true, false] {
        for (at, (id, kind)) in ports.iter().enumerate() {
            if paired[at].is_some() {
                continue;
            }
            let found = templates.iter().enumerate().position(|(index, template)| {
                !used[index] && if by_id { template.id == *id && (kind.is_empty() || port_kind(template) == *kind) } else { !kind.is_empty() && port_kind(template) == *kind }
            });
            if let Some(index) = found {
                used[index] = true;
                paired[at] = Some(index);
            }
        }
    }
    let unused = (0..templates.len()).filter(|index| !used[*index]).collect();
    (paired, unused)
}

/// 📜️ Declares on every created part the grips its kind carries, so the engine's graph and the document agree across steps.
fn complete_rule(mut rule: engine::Rule, snapshot: &Puzzle5dSnapshot, catalog: &Puzzle5dKindCatalogs) -> engine::Rule {
    let preserved: BTreeSet<String> = rule.left.nodes.iter().map(|node| node.var.clone()).collect();
    for node in rule.right.nodes.iter_mut().filter(|node| !node.ensure && !preserved.contains(&node.var)) {
        let Some(kind) = node.kind.as_deref() else { continue };
        let templates = grip_templates(snapshot, catalog, kind);
        let declared: Vec<(String, String)> = node.ports.iter().map(|port| (port.id.clone(), port.kind.clone().unwrap_or_default())).collect();
        let (_, unused) = pair(&declared, &templates);
        let mut taken: BTreeSet<String> = declared.into_iter().map(|(id, _)| id).collect();
        for index in unused {
            let mut id = templates[index].id.clone();
            while !taken.insert(id.clone()) {
                id.push('-');
            }
            node.ports.push(PatternPort { id, kind: Some(port_kind(&templates[index])), direction: Some(PortDirection::Undirected), any: false, free: false });
        }
    }
    rule
}

fn known_part_kind(basis: &Puzzle5dSnapshot, catalog: &Puzzle5dKindCatalogs, kind: &str) -> Result<(), Puzzle5dRewriteError> {
    let entry = catalog.parts.iter().find(|entry| entry.id == kind);
    let placed = basis.parts.iter().any(|part| part.part_kind.as_deref() == Some(kind));
    if entry.is_some_and(|entry| entry.is_abstract) || (!kind.is_empty() && kind != PART && entry.is_none() && !placed) {
        return Err(refuse("unknown-kind", format!("Puzzle part kind {kind} is absent or abstract."), format!("Puzzle-Teileart {kind} fehlt oder ist abstrakt.")));
    }
    Ok(())
}

fn known_grip_kind(basis: &Puzzle5dSnapshot, catalog: &Puzzle5dKindCatalogs, kind: &str) -> Result<(), Puzzle5dRewriteError> {
    if kind == GRIP
        || puzzle5d_default_manifest().port_kind(kind).is_some()
        || catalog.grips.iter().any(|grip| grip.id == kind)
        || basis.parts.iter().flat_map(|part| &part.grips).any(|grip| grip_kind(grip) == Some(kind))
    {
        return Ok(());
    }
    Err(refuse("unknown-kind", format!("Unknown Puzzle grip kind {kind}."), format!("Unbekannte Puzzle-Anschlussart {kind}.")))
}

fn new_grip(id: &str, kind: &str) -> Puzzle5dGrip {
    Puzzle5dGrip { id: id.to_owned(), grip_kind: (kind != GRIP && !kind.is_empty()).then(|| kind.to_owned()), grip_2d: Default::default(), grip_3d: Default::default() }
}

fn create_part(snapshot: &Puzzle5dSnapshot, basis: &Puzzle5dSnapshot, catalog: &Puzzle5dKindCatalogs, node: &Node) -> Result<Puzzle5dMutation, Puzzle5dRewriteError> {
    valid_id(&node.id)?;
    if snapshot.parts.iter().any(|part| part.id == node.id) {
        return Err(duplicate(format!("part {}", node.id)));
    }
    known_part_kind(basis, catalog, &node.kind)?;
    let kind = catalog.parts.iter().find(|kind| kind.id == node.kind);
    let prototype = basis.parts.iter().find(|part| part.part_kind.as_deref() == Some(node.kind.as_str()));
    let templates = grip_templates(basis, catalog, &node.kind);
    let ports: Vec<(String, String)> = node.ports.iter().map(|port| (port.id.clone(), port.kind.clone())).collect();
    let (paired, unused) = pair(&ports, &templates);
    let mut grip_ids = BTreeSet::new();
    let mut grips = Vec::with_capacity(node.ports.len() + unused.len());
    for ((id, port), template) in ports.iter().zip(paired) {
        valid_id(id)?;
        if !grip_ids.insert(id.clone()) {
            return Err(duplicate(format!("grip {}:{id}", node.id)));
        }
        grips.push(match template {
            Some(index) => Puzzle5dGrip { id: id.clone(), ..templates[index].clone() },
            None => new_grip(id, port),
        });
    }
    for index in unused {
        let mut grip = templates[index].clone();
        valid_id(&grip.id)?;
        while !grip_ids.insert(grip.id.clone()) {
            grip.id.push('-');
        }
        grips.push(grip);
    }
    for kind in grips.iter().filter_map(grip_kind) {
        known_grip_kind(basis, catalog, kind)?;
    }
    for number in [node.x, node.y, node.width, node.height] {
        if !number.is_finite() {
            return Err(invalid(format!("part {} requires finite coordinates and dimensions", node.id)));
        }
    }
    let mut part_2d = field_bag(&Puzzle5dPart2d {
        x: node.x, y: node.y,
        shape: prototype.and_then(|part| part.part_2d.shape.clone()),
        radius: prototype.and_then(|part| part.part_2d.radius),
        width: prototype.and_then(|part| part.part_2d.width).or((node.width > 0.0).then_some(node.width)),
        height: prototype.and_then(|part| part.part_2d.height).or((node.height > 0.0).then_some(node.height)),
        text: (!node.name.is_empty()).then(|| node.name.clone()),
        icon_kind: prototype.and_then(|part| part.part_2d.icon_kind.clone()),
        ..Default::default()
    });
    let mesh_url = kind.and_then(|kind| kind.representations.iter().find(|representation| !representation.url.is_empty()))
        .map(|representation| representation.url.clone())
        .or_else(|| prototype.and_then(|part| part.part_3d.mesh_url.clone()));
    let origin = [node.x * mutations::PUZZLE5D_FLAT_TO_WORLD, -node.y * mutations::PUZZLE5D_FLAT_TO_WORLD, 0.0];
    let mut part_3d = field_bag(&Puzzle5dPart3d {
        origin, mesh_url, scale: prototype.and_then(|part| part.part_3d.scale),
        ..Default::default()
    });
    let mut anchor = Puzzle5dPartAnchor::default();
    for (key, value) in &node.properties {
        if !check_finite(value) {
            return Err(invalid(format!("{key} must be finite")));
        }
        let projection = match key.as_str() {
            "anchor" => {
                anchor = decode(key, value)?;
                continue;
            }
            "origin" | "meshUrl" | "orientation" | "scale" | "label" => &mut part_3d,
            "shape" | "radius" | "width" | "height" | "text" | "iconKind" | "hidden" | "locked" => &mut part_2d,
            _ => return Err(unsupported(key)),
        };
        projection.insert(key.clone(), value.clone());
    }
    let initial = Puzzle5dPart {
        id: node.id.clone(),
        part_kind: (node.kind != PART && !node.kind.is_empty()).then(|| node.kind.clone()),
        grips, anchor,
        part_2d: Puzzle5dPart2d::from_value(part_2d.to_value()).map_err(invalid)?,
        part_3d: Puzzle5dPart3d::from_value(part_3d.to_value()).map_err(invalid)?,
    };
    Ok(mutations::CreatePart { part: initial, index: None }.into())
}

fn fastener_kind(basis: &Puzzle5dSnapshot, catalog: &Puzzle5dKindCatalogs, kind: &str) -> Result<Option<String>, Puzzle5dRewriteError> {
    if kind == FASTENER || kind.is_empty() {
        return Ok(None);
    }
    if puzzle5d_default_manifest().edge_kind(kind).is_none()
        && !catalog.fasteners.iter().any(|entry| entry.id == kind)
        && !basis.fasteners.iter().any(|fastener| fastener.fastener_kind.as_deref() == Some(kind))
    {
        return Err(refuse("unknown-kind", format!("Unknown Puzzle fastener kind {kind}."), format!("Unbekannte Puzzle-Verbinderart {kind}.")));
    }
    Ok(Some(kind.to_owned()))
}

fn endpoint_grip<'a>(snapshot: &'a Puzzle5dSnapshot, end: &Endpoint) -> Result<&'a Puzzle5dGrip, Puzzle5dRewriteError> {
    let port = end.port.as_deref().ok_or_else(|| refuse("port-required", "Puzzle fasteners connect two grips.", "Puzzle-Verbinder verbinden zwei Anschlüsse."))?;
    find_part(snapshot, &end.node)?.grips.iter().find(|grip| grip.id == port).ok_or_else(|| unknown(format!("grip {}:{port}", end.node)))
}

fn compatible(snapshot: &Puzzle5dSnapshot, source: &Puzzle5dGrip, target: &Puzzle5dGrip) -> Result<(), Puzzle5dRewriteError> {
    let (Some(a), Some(b)) = (grip_kind(source), grip_kind(target)) else { return Ok(()) };
    let allows = snapshot.kind_compatibility.is_empty() || snapshot.kind_compatibility.iter().any(|rule| {
        (rule.source == a && rule.target == b) || (rule.bidirectional && rule.source == b && rule.target == a)
    });
    if allows { Ok(()) } else { Err(refuse("incompatible-kinds", format!("Grip kinds {a} and {b} may not connect."), format!("Die Anschlussarten {a} und {b} dürfen nicht verbunden werden."))) }
}

fn create_fastener(snapshot: &Puzzle5dSnapshot, basis: &Puzzle5dSnapshot, catalog: &Puzzle5dKindCatalogs, edge: &Edge, index: Option<usize>) -> Result<Puzzle5dMutation, Puzzle5dRewriteError> {
    valid_id(&edge.id)?;
    if snapshot.fasteners.iter().any(|candidate| candidate.id == edge.id) {
        return Err(duplicate(format!("fastener {}", edge.id)));
    }
    let (source_grip, target_grip) = (endpoint_grip(snapshot, &edge.source)?, endpoint_grip(snapshot, &edge.target)?);
    let source = format!("{}:{}", edge.source.node, source_grip.id);
    let target = format!("{}:{}", edge.target.node, target_grip.id);
    if source == target {
        return Err(refuse("same-handle", "A Puzzle fastener requires two different grips.", "Ein Puzzle-Verbinder braucht zwei verschiedene Anschlüsse."));
    }
    if snapshot.fasteners.iter().any(|candidate| {
        (candidate.source == source && candidate.target == target) || (candidate.source == target && candidate.target == source)
    }) {
        return Err(refuse("handle-occupied", format!("Grips {source} and {target} are already connected."), format!("Die Anschlüsse {source} und {target} sind bereits verbunden.")));
    }
    compatible(snapshot, source_grip, target_grip)?;
    let kind = fastener_kind(basis, catalog, &edge.kind)?;
    let mut values = [0.0; 8];
    for (key, value) in &edge.properties {
        let index = POSE.iter().position(|&field| field == key).ok_or_else(|| unsupported(key))?;
        values[index] = number(key, value)?;
    }
    let [gap, shift, rise, rotation, turn, tilt, x, y] = values;
    Ok(mutations::connect_grips(edge.id.clone(), source, target, kind, gap, shift, rise, rotation, turn, tilt, x, y, index))
}

/// 📥️ Admits effects one at a time against a private copy of the document.
struct Admission {
    basis: Puzzle5dSnapshot,
    working: Puzzle5dSnapshot,
    catalog: Puzzle5dKindCatalogs,
    removed: BTreeMap<String, usize>,
    mutations: Vec<Puzzle5dMutation>,
}

impl Admission {
    fn new(snapshot: &Puzzle5dSnapshot, catalog: &Puzzle5dKindCatalogs) -> Self {
        Self { basis: snapshot.clone(), working: snapshot.clone(), catalog: catalog.clone(), removed: BTreeMap::new(), mutations: Vec::new() }
    }

    fn publish(&mut self, mutation: Puzzle5dMutation) -> Result<(), Puzzle5dRewriteError> {
        let refused = |reason: String| refuse("mutation", format!("The change is refused: {reason}."), format!("Die Änderung wird abgelehnt: {reason}."));
        let outcome = match mutation.diff(&self.working).admit() {
            MutationAdmission::Admitted(outcome) => outcome,
            MutationAdmission::Refused(outcome) => {
                let (diff, messages) = outcome.into_parts();
                MutationDiff::<Puzzle5dSnapshot>::retire_cold(diff);
                return Err(refused(messages.into_iter().map(|message| message.message).collect::<Vec<_>>().join(", ")));
            }
        };
        let (diff, _) = outcome.into_parts();
        if DiffAlgebra::<Puzzle5dSnapshot>::is_empty(&diff) {
            MutationDiff::<Puzzle5dSnapshot>::retire_cold(diff);
            return Ok(());
        }
        let applied = apply_diff_cold_into(&diff, &mut self.working);
        MutationDiff::<Puzzle5dSnapshot>::retire_cold(diff);
        applied.map_err(|error| refused(error.to_string()))?;
        self.mutations.push(mutation);
        Ok(())
    }

    fn unlocked(&self, id: &str) -> Result<Puzzle5dPart, Puzzle5dRewriteError> {
        let part = find_part(&self.working, id)?;
        if part.part_2d.locked == Some(true) {
            return Err(locked(id));
        }
        Ok(part.clone())
    }

    /// 🔍️ Admits one effect; `true` says that `next` was part of it and is already admitted.
    fn admit(&mut self, effect: &Effect, next: Option<&Effect>) -> Result<bool, Puzzle5dRewriteError> {
        match effect {
            Effect::CreateNode(node) => self.publish(create_part(&self.working, &self.basis, &self.catalog, node)?)?,
            Effect::DeleteNode(id) => {
                self.unlocked(id)?;
                self.publish(mutations::delete_part(id.clone()))?;
            }
            Effect::CreateEdge(edge) => {
                let index = self.removed.remove(&edge.id);
                self.publish(create_fastener(&self.working, &self.basis, &self.catalog, edge, index)?)?;
            }
            Effect::DeleteEdge(id) => {
                let index = self.working.fasteners.iter().position(|fastener| fastener.id == *id).ok_or_else(|| unknown(format!("fastener {id}")))?;
                if let Some(Effect::CreateEdge(after)) = next {
                    let current = &self.working.fasteners[index];
                    let same = |key: &str, end: &Endpoint| puzzle_endpoint(key).is_ok_and(|(part, grip)| end.node == part && end.port.as_deref() == Some(grip));
                    if after.id == *id && same(&current.source, &after.source) && same(&current.target, &after.target) {
                        let kind = fastener_kind(&self.basis, &self.catalog, &after.kind)?;
                        self.publish(mutations::change_fastener_kind(id.clone(), kind))?;
                        return Ok(true);
                    }
                }
                self.removed.insert(id.clone(), index);
                self.publish(mutations::disconnect_grips(id.clone()))?;
            }
            Effect::Rename { node, name } => {
                self.publish(node_property(find_part(&self.working, node)?, "name", &Value::String(name.clone()))?)?;
            }
            Effect::Move { node, x, y } => {
                self.unlocked(node)?;
                if !x.is_finite() || !y.is_finite() {
                    return Err(invalid(format!("part {node} requires finite coordinates")));
                }
                self.publish(mutations::move_part_2d(node.clone(), *x, *y))?;
            }
            Effect::Resize { node, width, height } => {
                let mut view = self.unlocked(node)?.part_2d;
                (view.width, view.height) = (Some(*width), Some(*height));
                self.publish(dimensions(node.clone(), &view))?;
            }
            Effect::SetKind { node, kind } => {
                self.unlocked(node)?;
                known_part_kind(&self.basis, &self.catalog, kind)?;
                self.publish(mutations::change_part_kind(node.clone(), (kind != PART && !kind.is_empty()).then(|| kind.clone())))?;
            }
            Effect::SetPorts { node, ports } => self.set_ports(node, ports)?,
            Effect::SetProperty { target, property, value } => {
                let value = value.clone().unwrap_or(Value::Null);
                self.publish(property_mutation(&self.working, target, property, &value)?)?;
            }
        }
        Ok(false)
    }

    fn set_ports(&mut self, id: &str, ports: &[Port]) -> Result<(), Puzzle5dRewriteError> {
        let part = self.unlocked(id)?;
        for grip in &part.grips {
            match ports.iter().find(|port| port.id == grip.id) {
                None => self.publish(mutations::remove_part_grip(part.id.clone(), grip.id.clone()))?,
                Some(port) if port.kind != port_kind(grip) => {
                    known_grip_kind(&self.basis, &self.catalog, &port.kind)?;
                    let next = Puzzle5dGrip { grip_kind: (port.kind != GRIP).then(|| port.kind.clone()), ..grip.clone() };
                    self.publish(mutations::replace_part_grip(part.id.clone(), grip.id.clone(), next))?;
                }
                Some(_) => {}
            }
        }
        for port in ports.iter().filter(|port| !part.grips.iter().any(|grip| grip.id == port.id)) {
            valid_id(&port.id)?;
            known_grip_kind(&self.basis, &self.catalog, &port.kind)?;
            self.publish(mutations::add_part_grip(part.id.clone(), new_grip(&port.id, &port.kind), None))?;
        }
        Ok(())
    }
}

/// 🛠️ Admits the ordered effects against a private Puzzle copy before returning any mutations.
///
/// # Errors
/// Refuses the batch as soon as one effect cannot be admitted.
pub fn prepare_puzzle5d_effects(
    snapshot: &Puzzle5dSnapshot,
    catalog: &Puzzle5dKindCatalogs,
    effects: &[Effect],
) -> Result<Vec<Puzzle5dMutation>, Puzzle5dRewriteError> {
    let mut admission = Admission::new(snapshot, catalog);
    let mut at = 0;
    while let Some(effect) = effects.get(at) {
        at += 1 + usize::from(admission.admit(effect, effects.get(at + 1))?);
    }
    Ok(admission.mutations)
}

/// ⏳️ State of a rewrite after one bounded turn.
#[derive(Debug)]
pub enum Puzzle5dTurn {
    Running { steps: usize, changes: usize },
    Done(Vec<Puzzle5dMutation>),
}

/// 🔄️ A resumable rewrite of one Puzzle 5D document. Nothing leaves it before the run converged and every effect was admitted.
pub struct Puzzle5dRewrite {
    rewrite: Rewrite,
    admission: Admission,
    step: usize,
    effect: usize,
}

impl Puzzle5dRewrite {
    /// 🆕️ Projects the document and prepares the run of an engine rule.
    ///
    /// # Errors
    /// Refuses documents without a port graph and rules the engine rejects.
    pub fn new(snapshot: &Puzzle5dSnapshot, catalog: &Puzzle5dKindCatalogs, rule: engine::Rule, bindings: Properties) -> Result<Self, Puzzle5dRewriteError> {
        let graph = graph_from_puzzle5d(snapshot)?;
        let rule = complete_rule(rule, snapshot, catalog);
        let rewrite = Rewrite::new(graph, rule, bindings, None).map_err(refused_rule)?;
        Ok(Self { rewrite, admission: Admission::new(snapshot, catalog), step: 0, effect: 0 })
    }

    /// ⏩️ Either admits one pending effect or lets the engine work for about `budget` units.
    ///
    /// # Errors
    /// Refuses the whole run by name; the document was never touched.
    pub fn advance(&mut self, budget: u32) -> Result<Puzzle5dTurn, Puzzle5dRewriteError> {
        let done = match self.rewrite.advance(0) {
            Progress::Running { .. } => None,
            Progress::Done(outcome) => Some(outcome),
        };
        if let Some(outcome) = done.as_ref() {
            refuse_outcome(outcome)?;
        }
        if let Some(step) = self.rewrite.steps().get(self.step) {
            match step.effects.get(self.effect) {
                Some(effect) => {
                    self.effect += 1 + usize::from(self.admission.admit(effect, step.effects.get(self.effect + 1))?);
                    if self.admission.mutations.len() > PUZZLE5D_REWRITE_MAXIMUM_CHANGES {
                        return Err(refuse("change-limit", "The rewrite needs too many changes for one step.", "Die Umschreibung braucht zu viele Änderungen für einen Schritt."));
                    }
                }
                None => (self.step, self.effect) = (self.step + 1, 0),
            }
        } else if done.is_some() {
            return Ok(Puzzle5dTurn::Done(std::mem::take(&mut self.admission.mutations)));
        } else if let Progress::Done(outcome) = self.rewrite.advance(budget) {
            refuse_outcome(&outcome)?;
        }
        Ok(Puzzle5dTurn::Running { steps: self.rewrite.steps().len(), changes: self.admission.mutations.len() })
    }

    /// 🛑️ Ends the run; the next turn refuses it as cancelled.
    pub fn cancel(&mut self) {
        self.rewrite.cancel();
    }
}

fn refused_rule(diagnostics: Vec<engine::Diagnostic>) -> Puzzle5dRewriteError {
    let found = diagnostics.iter().map(|diagnostic| format!("{:?} {}", diagnostic.code, diagnostic.element.as_deref().unwrap_or("-"))).collect::<Vec<_>>().join(", ");
    refuse("rule", format!("The rule is refused: {found}."), format!("Die Regel wird abgelehnt: {found}."))
}

fn refuse_outcome(outcome: &Outcome) -> Result<(), Puzzle5dRewriteError> {
    Err(match outcome {
        Outcome::Converged | Outcome::Completed => return Ok(()),
        Outcome::StepLimit => refuse("step-limit", "The rule did not finish within its step limit.", "Die Regel wurde nicht innerhalb ihrer Schrittgrenze fertig."),
        Outcome::SizeLimit => refuse("size-limit", "The rule grows the puzzle beyond its size limit.", "Die Regel vergrößert das Puzzle über seine Größengrenze hinaus."),
        Outcome::MatchLimit => refuse("match-limit", "The rule has more matches than its limit.", "Die Regel hat mehr Treffer als ihre Grenze."),
        Outcome::Cycle { start, period } => refuse("cycle", format!("The rule runs in a cycle of length {period} from step {start}."), format!("Die Regel dreht sich ab Schritt {start} im Kreis der Länge {period}.")),
        Outcome::Cancelled => refuse("cancelled", "The rewrite was cancelled.", "Die Umschreibung wurde abgebrochen."),
        Outcome::Refused(diagnostic) => refused_rule(vec![diagnostic.clone()]),
    })
}

/// ♻️ Compiles a persisted rule and starts it over the Puzzle graph for a caller that drives it in turns.
///
/// # Errors
/// Refuses rules that do not compile and documents without a port graph.
pub fn start_puzzle5d_rewrite(
    snapshot: &Puzzle5dSnapshot,
    catalog: &Puzzle5dKindCatalogs,
    rule: &Rule,
    bindings: &Properties,
) -> Result<Puzzle5dRewrite, Puzzle5dRewriteError> {
    let compiled = compile_rule(rule).map_err(refused_rule)?;
    Puzzle5dRewrite::new(snapshot, catalog, compiled, effective_bindings(rule, bindings))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
