//! 🕸️ Adjacency graph: program elements are nodes and adjacencies are edges of the semio `graph` hub.

use super::{blank_element, dropped_parts, parse_word, refused, warning, word};
use crate::standards::v1::subsets::any::schema::kernel::{EntityHeader, EntityId};
use crate::standards::v1::subsets::any::schema::registers::{Adjacency, AdjacencyKind, ConnectionKind, ProgramElementKind, ValidationStatus};
use crate::standards::v1::subsets::any::schema::snapshot::{empty_plugin, ProgramSnapshot};
use semio_framework::io_schema::{IoError, IoOutcome, IoResult};
use semio_framework_diagnostic::Diagnostic;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioGraphSnapshot};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry};

fn entry(key: &str, value: SemioValue) -> SemioValueEntry {
    SemioValueEntry { key: key.to_string(), value }
}

fn text(key: &str, value: &str) -> Option<SemioValueEntry> {
    (!value.is_empty()).then(|| entry(key, SemioValue::Str { value: value.to_string() }))
}

fn number(key: &str, value: Option<f64>) -> Option<SemioValueEntry> {
    value.map(|value| entry(key, SemioValue::Float { lexeme: value.to_string() }))
}

fn property<'a>(properties: &'a [SemioValueEntry], key: &str) -> Option<&'a SemioValue> {
    properties.iter().find(|property| property.key == key).map(|property| &property.value)
}

fn text_property(properties: &[SemioValueEntry], key: &str) -> Result<Option<String>, IoError> {
    match property(properties, key) {
        None => Ok(None),
        Some(SemioValue::Str { value }) => Ok(Some(value.clone())),
        Some(_) => Err(refused(format!("property {key} must hold text"))),
    }
}

fn number_property(properties: &[SemioValueEntry], key: &str) -> Result<Option<f64>, IoError> {
    match property(properties, key) {
        None => Ok(None),
        Some(SemioValue::Float { lexeme } | SemioValue::Int { lexeme }) => lexeme.parse().map(Some).map_err(|_| refused(format!("property {key} holds no number: {lexeme}"))),
        Some(_) => Err(refused(format!("property {key} must hold a number"))),
    }
}

fn bare_adjacency(id: &str, name: &str, from: &str, to: &str, kind: AdjacencyKind) -> Adjacency {
    Adjacency {
        header: EntityHeader::new(EntityId(id.to_string()), name),
        element_a_id: EntityId(from.to_string()),
        element_b_id: EntityId(to.to_string()),
        kind,
        connection: ConnectionKind::None,
        separations: Vec::new(),
        weight: 0.0,
        rationale: None,
        distance_max_m: None,
        distance_min_m: None,
        level_constraint: None,
        access_path: None,
        shared_wall: false,
        shared_entry: false,
        traffic_isolation: false,
        circulation_overlap: false,
        conflict_ids: Vec::new(),
        normalized: false,
        verification_status: ValidationStatus::Pending,
        source_relationship_id: None,
        internal_external_access: None,
    }
}

/// 📤️ One node per element and one edge per adjacency between two known elements.
pub fn export(program: &ProgramSnapshot) -> (SemioGraphSnapshot, Vec<Diagnostic>) {
    let mut graph = SemioGraphSnapshot::default();
    let (mut reduced_elements, mut reduced_adjacencies) = (0usize, 0usize);
    for element in &program.elements {
        let mut carried = blank_element(&element.header.id.0, &element.header.name, element.kind.clone());
        carried.code.clone_from(&element.code);
        carried.level.clone_from(&element.level);
        reduced_elements += usize::from(carried != *element);
        graph.nodes.push(SemioGraphNode {
            id: GraphNodeId::new(element.header.id.0.clone()),
            kind: word(&element.kind),
            label: element.header.name.clone(),
            position: SemioPoint2 { x: 0.0, y: 0.0 },
            width: 0.0,
            height: 0.0,
            ports: Vec::new(),
            properties: [text("code", &element.code), element.level.as_deref().and_then(|level| text("level", level))].into_iter().flatten().collect(),
        });
    }
    let mut diagnostics = dropped_parts(program, &["elements", "adjacencies"], "architect.program.graph.part-dropped");
    let known = |id: &EntityId| program.elements.iter().any(|element| element.header.id == *id);
    for adjacency in &program.adjacencies {
        let id = &adjacency.header.id.0;
        if !known(&adjacency.element_a_id) || !known(&adjacency.element_b_id) {
            diagnostics.push(warning("architect.program.graph.adjacency-dangling", format!("adjacency {id} names an element that does not exist and is not carried")));
            continue;
        }
        let mut carried = bare_adjacency(id, &adjacency.header.name, &adjacency.element_a_id.0, &adjacency.element_b_id.0, adjacency.kind.clone());
        carried.connection = adjacency.connection.clone();
        carried.weight = adjacency.weight;
        carried.distance_max_m = adjacency.distance_max_m;
        carried.distance_min_m = adjacency.distance_min_m;
        carried.shared_wall = adjacency.shared_wall;
        carried.shared_entry = adjacency.shared_entry;
        reduced_adjacencies += usize::from(carried != *adjacency);
        graph.edges.push(SemioGraphEdge {
            id: GraphEdgeId::new(id.clone()),
            source: GraphNodeId::new(adjacency.element_a_id.0.clone()),
            target: GraphNodeId::new(adjacency.element_b_id.0.clone()),
            kind: word(&adjacency.kind),
            label: adjacency.header.name.clone(),
            source_port: None,
            target_port: None,
            properties: [
                text("connection", &word(&adjacency.connection)),
                number("weight", Some(adjacency.weight)),
                number("distanceMaxM", adjacency.distance_max_m),
                number("distanceMinM", adjacency.distance_min_m),
                Some(entry("sharedWall", SemioValue::Bool { value: adjacency.shared_wall })),
                Some(entry("sharedEntry", SemioValue::Bool { value: adjacency.shared_entry })),
            ]
            .into_iter()
            .flatten()
            .collect(),
        });
    }
    if reduced_elements > 0 {
        diagnostics.push(warning("architect.program.graph.element-fields-dropped", format!("{reduced_elements} elements hold fields a graph node does not carry")));
    }
    if reduced_adjacencies > 0 {
        diagnostics.push(warning("architect.program.graph.adjacency-fields-dropped", format!("{reduced_adjacencies} adjacencies hold fields a graph edge does not carry")));
    }
    (graph, diagnostics)
}

/// 📥️ A new program holding one element per node and one adjacency per edge.
pub fn import(graph: &SemioGraphSnapshot) -> IoResult<ProgramSnapshot> {
    let mut program = empty_plugin();
    let mut diagnostics = Vec::new();
    let (mut unknown_kinds, mut unknown_edges, mut layout) = (0usize, 0usize, 0usize);
    for node in &graph.nodes {
        let kind = parse_word::<ProgramElementKind>(&node.kind).unwrap_or_else(|| {
            unknown_kinds += 1;
            ProgramElementKind::Other
        });
        layout += usize::from(node.position.x != 0.0 || node.position.y != 0.0 || node.width != 0.0 || node.height != 0.0 || !node.ports.is_empty());
        for property in &node.properties {
            if !matches!(property.key.as_str(), "code" | "level") {
                diagnostics.push(warning("architect.program.graph.property-ignored", format!("node {} property {}", node.id.value, property.key)));
            }
        }
        let mut element = blank_element(&node.id.value, &node.label, kind);
        element.code = text_property(&node.properties, "code")?.unwrap_or_default();
        element.level = text_property(&node.properties, "level")?;
        program.elements.push(element);
    }
    for edge in &graph.edges {
        let known = |id: &GraphNodeId| graph.nodes.iter().any(|node| node.id == *id);
        if !known(&edge.source) || !known(&edge.target) {
            return Err(refused(format!("edge {} names a node that does not exist", edge.id.value)));
        }
        let kind = parse_word::<AdjacencyKind>(&edge.kind).unwrap_or_else(|| {
            unknown_edges += 1;
            AdjacencyKind::Optional
        });
        for property in &edge.properties {
            if !matches!(property.key.as_str(), "connection" | "weight" | "distanceMaxM" | "distanceMinM" | "sharedWall" | "sharedEntry") {
                diagnostics.push(warning("architect.program.graph.property-ignored", format!("edge {} property {}", edge.id.value, property.key)));
            }
        }
        let mut adjacency = bare_adjacency(&edge.id.value, &edge.label, &edge.source.value, &edge.target.value, kind);
        if let Some(connection) = text_property(&edge.properties, "connection")? {
            adjacency.connection = parse_word(&connection).ok_or_else(|| refused(format!("edge {}: unknown connection {connection}", edge.id.value)))?;
        }
        adjacency.weight = number_property(&edge.properties, "weight")?.unwrap_or_default();
        adjacency.distance_max_m = number_property(&edge.properties, "distanceMaxM")?;
        adjacency.distance_min_m = number_property(&edge.properties, "distanceMinM")?;
        adjacency.shared_wall = matches!(property(&edge.properties, "sharedWall"), Some(SemioValue::Bool { value: true }));
        adjacency.shared_entry = matches!(property(&edge.properties, "sharedEntry"), Some(SemioValue::Bool { value: true }));
        program.adjacencies.push(adjacency);
    }
    if unknown_kinds > 0 {
        diagnostics.push(warning("architect.program.graph.node-kind-unknown", format!("{unknown_kinds} nodes name no element kind and are imported as `other`")));
    }
    if unknown_edges > 0 {
        diagnostics.push(warning("architect.program.graph.edge-kind-unknown", format!("{unknown_edges} edges name no adjacency kind and are imported as `optional`")));
    }
    if layout > 0 {
        diagnostics.push(warning("architect.program.graph.layout-dropped", format!("{layout} nodes hold a position, size or ports the program does not store")));
    }
    diagnostics.push(warning("architect.program.graph.registers-missing", "a graph names elements and adjacencies only; every other register stays empty"));
    Ok(IoOutcome { value: program, diagnostics })
}
