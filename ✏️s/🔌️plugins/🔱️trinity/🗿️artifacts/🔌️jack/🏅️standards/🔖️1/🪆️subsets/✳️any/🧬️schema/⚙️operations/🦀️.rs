//! ⚙️ Jack artifact mutation validation, application, inversion and store behavior.

use crate::standards::v1::subsets::any::schema::mutations::TrinityGraphMutation;
use crate::standards::v1::subsets::any::schema::graph::{parse_port_key, port_node_id, Edge, EntityRef, GraphEffect, Node, TRINITY_GRAPH_SCHEMA};
use crate::standards::v1::subsets::any::schema::memory::Graph;
use crate::standards::v1::subsets::any::schema::snapshot::JackSnapshot;
use semio_framework_graph_manifest::{PropertyBag, PropertyValue};
use protocol::ColdMutation;
use std::collections::BTreeMap;
use store::{os_store::document_materialize::create_document_envelope, os_store::store_schema::ArtifactCommand, os_store::store_schema::ArtifactEnvelope, ArtifactStore};

//#region 🔖️Store
pub type TrinityGraphEnvelope = ArtifactEnvelope<JackSnapshot, TrinityGraphMutation>;
pub type TrinityGraphStore = ArtifactStore<JackSnapshot, TrinityGraphMutation>;

pub fn create_trinity_graph_envelope(id: &str, snapshot: JackSnapshot) -> TrinityGraphEnvelope {
    create_document_envelope(TRINITY_GRAPH_SCHEMA, id, snapshot, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer)
}

/// 🔐️ Opens a Jack store WITH its exact owner catalog installed. `ArtifactStore::new` installs no
/// catalog, and `reserve_edit_history_slot` refuses every `Apply` without one (`edit history
/// insertion requires its exact mutation retirement factory`) — so a bare `TrinityGraphStore::new`
/// can be read but never mutated, undone or closed. The editor app installs the same catalog
/// through `build_document_store_owners`; every standalone store (tests, the rewriting bridge)
/// goes through here instead.


/// 🔚 A standalone Jack store that retires itself: `ArtifactStore::drop` panics `artifact store
/// reached Drop without its exact terminal-empty shallow-shell witness` unless the store walked its
/// bounded close loop first, so the guard runs that loop on drop (skipped while unwinding, where the
/// original panic is the report worth keeping). Derefs to the bare store for every read and dispatch.
pub struct OwnedTrinityGraphStore(pub(crate) TrinityGraphStore);

impl OwnedTrinityGraphStore {
    /// 🔚 Walks the exact bounded owner close loop to the terminal-empty witness.
    pub fn close(&mut self) {
        self.0.close_owned_unscheduled().expect("Jack document store closes through its exact bounded owners");
    }
}

impl std::ops::Deref for OwnedTrinityGraphStore {
    type Target = TrinityGraphStore;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for OwnedTrinityGraphStore {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Drop for OwnedTrinityGraphStore {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.close();
        }
    }
}
//#endregion 🔖️Store

//#region 🔖️Validation
/// 🛡️ Pre-flight validation of one parent-lane operation against `snapshot` — the query must fit its document bound.
pub fn validate_trinity_graph_operation(operation: &TrinityGraphMutation, _snapshot: &JackSnapshot) -> Result<(), crate::standards::v1::subsets::any::schema::errors::TrinityRamError> {
    if let TrinityGraphMutation::SetQuery(payload) = operation {
        let maximum = crate::standards::v1::subsets::any::schema::graph::JACK_QUERY_MAXIMUM_BYTES;
        if payload.value.len() > maximum {
            return Err(crate::standards::v1::subsets::any::schema::errors::TrinityRamError::QueryTooLarge { bytes: payload.value.len(), maximum });
        }
    }
    Ok(())
}

/// 🛡️ Manifest/reference validation of one query effect against the working `graph` — cross-checks the compile-time
/// `Manifest`, so a query never publishes a content leaf of an undeclared kind or a dangling endpoint.
pub fn validate_graph_effect(effect: &GraphEffect, graph: &Graph) -> Result<(), crate::standards::v1::subsets::any::schema::errors::TrinityRamError> {
    use crate::standards::v1::subsets::any::schema::errors::TrinityRamError;
    match effect {
        GraphEffect::CreateNode(node) => {
            if graph.nodes.contains_key(&node.id) {
                return Err(TrinityRamError::NodeAlreadyExists(node.id.clone()));
            }
            let manifest = graph.manifest()?;
            validate_node_kind_trinity(&manifest, &node.kind)?;
            if let Some(node_def) = manifest.node_kind(&node.kind) {
                for port in &node.ports {
                    validate_port_kind_trinity(&manifest, &port.kind)?;
                    if !node_def.port_kinds.is_empty() && !node_def.port_kinds.iter().any(|p| p == &port.kind) {
                        return Err(TrinityRamError::PortKindNotDeclaredOnMutation { node_id: node.id.clone(), port_id: port.id.clone(), port_kind: port.kind.clone(), node_kind: node.kind.clone() });
                    }
                }
            }
        }
        GraphEffect::DeleteNode(id) | GraphEffect::RenameNode { id, .. } | GraphEffect::MoveNode { id, .. } => {
            if !graph.nodes.contains_key(id) {
                return Err(TrinityRamError::NodeNotFound(id.clone()));
            }
        }
        GraphEffect::CreateEdge(edge) => {
            if graph.edges.contains_key(&edge.id) {
                return Err(TrinityRamError::EdgeAlreadyExists(edge.id.clone()));
            }
            let manifest = graph.manifest()?;
            validate_edge_kind_trinity(&manifest, &edge.kind)?;
            validate_edge_properties_trinity(&manifest, &edge.kind, &edge.properties)?;
            validate_endpoint(graph, &edge.source, TrinityRamError::InvalidSourcePortKey, TrinityRamError::SourceNodeNotFound)?;
            validate_endpoint(graph, &edge.target, TrinityRamError::InvalidTargetPortKey, TrinityRamError::TargetNodeNotFound)?;
        }
        GraphEffect::DeleteEdge(id) => {
            if !graph.edges.contains_key(id) {
                return Err(TrinityRamError::EdgeNotFound(id.clone()));
            }
        }
        GraphEffect::SetProperty { entity, key, value } => validate_set_data_property(graph, entity, key, value)?,
        GraphEffect::RemoveProperty { entity, .. } => validate_entity(graph, entity)?,
    }
    Ok(())
}

fn validate_endpoint(
    graph: &Graph,
    endpoint: &str,
    invalid_key: fn(String) -> crate::standards::v1::subsets::any::schema::errors::TrinityRamError,
    missing_node: fn(String) -> crate::standards::v1::subsets::any::schema::errors::TrinityRamError,
) -> Result<(), crate::standards::v1::subsets::any::schema::errors::TrinityRamError> {
    if let Some((id, port)) = parse_port_key(endpoint) {
        let node = graph.node(id).ok_or_else(|| missing_node(id.to_owned()))?;
        if node.ports.iter().any(|item| item.id == port) {
            return Ok(());
        }
    } else if !endpoint.contains('@') && graph.nodes.contains_key(endpoint) {
        return Ok(());
    }
    Err(invalid_key(endpoint.to_owned()))
}

/// ▶️ Validates then applies query effects to `graph`, failing atomically on the first invalid one.
pub fn apply_graph_effects(graph: &mut Graph, effects: &[GraphEffect]) -> Result<(), crate::standards::v1::subsets::any::schema::errors::TrinityRamError> {
    if effects.is_empty() {
        return Ok(());
    }
    let mut undo = GraphEffectUndo::default();
    let root = graph.root_node_id.clone();
    for effect in effects {
        if let Err(error) = validate_graph_effect(effect, graph) {
            undo.restore(graph);
            graph.root_node_id = root;
            return Err(error);
        }
        match effect {
            GraphEffect::CreateNode(node) => {
                undo.nodes.entry(node.id.clone()).or_insert(None);
                graph.add_node(node.clone());
            }
            GraphEffect::DeleteNode(id) => {
                let node = graph.nodes.remove(id).expect("validated node");
                undo.nodes.entry(id.clone()).or_insert(Some(node));
                for (id, edge) in graph.edges.extract_if(.., |_, edge| {
                    port_node_id(&edge.source).unwrap_or(&edge.source) == id || port_node_id(&edge.target).unwrap_or(&edge.target) == id
                }) {
                    undo.edges.entry(id).or_insert(Some(edge));
                }
                if graph.root_node_id.as_ref() == Some(id) {
                    graph.root_node_id = None;
                }
            }
            GraphEffect::CreateEdge(edge) => {
                undo.edges.entry(edge.id.clone()).or_insert(None);
                graph.add_edge(edge.clone());
            }
            GraphEffect::DeleteEdge(id) => {
                let edge = graph.edges.remove(id).expect("validated edge");
                undo.edges.entry(id.clone()).or_insert(Some(edge));
            }
            GraphEffect::RenameNode { id, name } => {
                let node = undo.edit_node(graph, id);
                node.name.clone_from(name);
            }
            GraphEffect::MoveNode { id, x, y } => {
                let node = undo.edit_node(graph, id);
                node.x = *x;
                node.y = *y;
            }
            GraphEffect::SetProperty { entity, key, value } => {
                undo.edit_properties(graph, entity).insert(key.clone(), value.clone());
            }
            GraphEffect::RemoveProperty { entity, key } => {
                undo.edit_properties(graph, entity).remove(key);
            }
        }
    }
    Ok(())
}

#[derive(Default)]
struct GraphEffectUndo {
    nodes: BTreeMap<String, Option<Node>>,
    edges: BTreeMap<String, Option<Edge>>,
}

impl GraphEffectUndo {
    fn edit_node<'a>(&mut self, graph: &'a mut Graph, id: &str) -> &'a mut Node {
        let node = graph.nodes.get_mut(id).expect("validated node");
        self.nodes.entry(id.to_owned()).or_insert_with(|| Some(node.clone()));
        node
    }

    fn edit_properties<'a>(&mut self, graph: &'a mut Graph, entity: &EntityRef) -> &'a mut PropertyBag {
        match entity {
            EntityRef::Node(id) => &mut self.edit_node(graph, id).properties,
            EntityRef::Edge(id) => {
                let edge = graph.edges.get_mut(id).expect("validated edge");
                self.edges.entry(id.clone()).or_insert_with(|| Some(edge.clone()));
                &mut edge.properties
            }
        }
    }

    fn restore(self, graph: &mut Graph) {
        restore_entries(&mut graph.nodes, self.nodes);
        restore_entries(&mut graph.edges, self.edges);
    }
}

fn restore_entries<T>(entries: &mut BTreeMap<String, T>, originals: BTreeMap<String, Option<T>>) {
    for (id, original) in originals {
        match original {
            Some(original) => {
                entries.insert(id, original);
            }
            None => {
                entries.remove(&id);
            }
        }
    }
}

fn validate_entity(graph: &Graph, entity: &EntityRef) -> Result<(), crate::standards::v1::subsets::any::schema::errors::TrinityRamError> {
    match entity {
        EntityRef::Node(id) if !graph.nodes.contains_key(id) => Err(crate::standards::v1::subsets::any::schema::errors::TrinityRamError::NodeNotFound(id.clone())),
        EntityRef::Edge(id) if !graph.edges.contains_key(id) => Err(crate::standards::v1::subsets::any::schema::errors::TrinityRamError::EdgeNotFound(id.clone())),
        _ => Ok(()),
    }
}

fn validate_set_data_property(graph: &Graph, entity: &EntityRef, key: &str, value: &PropertyValue) -> Result<(), crate::standards::v1::subsets::any::schema::errors::TrinityRamError> {
    use crate::standards::v1::subsets::any::schema::errors::TrinityRamError;
    let manifest = graph.manifest()?;
    let (defs, path_prefix) = match entity {
        EntityRef::Node(id) => {
            let node = graph.nodes.get(id).ok_or_else(|| TrinityRamError::NodeNotFound(id.clone()))?;
            (manifest.node_kind(&node.kind).map(|def| &def.properties[..]), format!("nodes/{id}/properties/{key}"))
        }
        EntityRef::Edge(id) => {
            let edge = graph.edges.get(id).ok_or_else(|| TrinityRamError::EdgeNotFound(id.clone()))?;
            (manifest.edge_kind(&edge.kind).map(|def| &def.properties[..]), format!("edges/{id}/properties/{key}"))
        }
    };
    let Some(defs) = defs else {
        return Err(TrinityRamError::UnknownEntityKind { path: path_prefix });
    };
    if !defs.iter().any(|def| def.name == key) {
        return Err(TrinityRamError::UnknownPropertyAtPath { path: path_prefix, key: key.to_string() });
    }
    let mut bag = PropertyBag::new();
    bag.insert(key.to_string(), value.clone());
    validate_property_bag_trinity(&path_prefix, defs, &bag)
}

fn validate_node_kind_trinity(manifest: &crate::standards::v1::subsets::any::schema::manifest::Manifest, kind: &str) -> Result<(), crate::standards::v1::subsets::any::schema::errors::TrinityRamError> {
    if manifest.node_kind(kind).is_some() {
        Ok(())
    } else {
        Err(crate::standards::v1::subsets::any::schema::errors::TrinityRamError::UnknownNodeKind { kind: kind.to_string() })
    }
}

fn validate_edge_kind_trinity(manifest: &crate::standards::v1::subsets::any::schema::manifest::Manifest, kind: &str) -> Result<(), crate::standards::v1::subsets::any::schema::errors::TrinityRamError> {
    if manifest.edge_kind(kind).is_some() {
        Ok(())
    } else {
        Err(crate::standards::v1::subsets::any::schema::errors::TrinityRamError::UnknownEdgeKind { kind: kind.to_string() })
    }
}

fn validate_port_kind_trinity(manifest: &crate::standards::v1::subsets::any::schema::manifest::Manifest, kind: &str) -> Result<(), crate::standards::v1::subsets::any::schema::errors::TrinityRamError> {
    if manifest.port_kind(kind).is_some() {
        Ok(())
    } else {
        Err(crate::standards::v1::subsets::any::schema::errors::TrinityRamError::UnknownPortKind { kind: kind.to_string() })
    }
}

fn validate_edge_properties_trinity(manifest: &crate::standards::v1::subsets::any::schema::manifest::Manifest, kind: &str, properties: &PropertyBag) -> Result<(), crate::standards::v1::subsets::any::schema::errors::TrinityRamError> {
    let Some(def) = manifest.edge_kind(kind) else {
        return validate_edge_kind_trinity(manifest, kind);
    };
    validate_property_bag_trinity(&format!("edges/{kind}/properties"), &def.properties, properties)
}

fn validate_property_bag_trinity(path: &str, defs: &[semio_framework_graph_manifest::PropertyDef], bag: &PropertyBag) -> Result<(), crate::standards::v1::subsets::any::schema::errors::TrinityRamError> {
    use semio_framework_graph_manifest::PropertyKind;
use crate::standards::v1::subsets::any::schema::errors::TrinityRamError;
    for def in defs {
        if def.kind == PropertyKind::Derived {
            continue;
        }
        let Some(value) = bag.get(&def.name) else {
            continue;
        };
        if !property_value_matches_type_trinity(value, def) {
            return Err(TrinityRamError::PropertyTypeMismatch { path: path.to_string(), name: def.name.clone(), value_type: def.value_type.id() });
        }
    }
    for key in bag.keys() {
        if !defs.iter().any(|def| def.name == *key) {
            return Err(TrinityRamError::UnknownPropertyInBag { path: path.to_string(), key: key.clone() });
        }
    }
    Ok(())
}

fn property_value_matches_type_trinity(value: &PropertyValue, def: &semio_framework_graph_manifest::PropertyDef) -> bool {
    if matches!(def.value_type, semio_framework_value::ValueType::Any) {
        return true;
    }
    match value {
        PropertyValue::Null => def.value_type.id() == "null",
        PropertyValue::Bool(_) => def.value_type.id() == "boolean",
        PropertyValue::Number(_) | PropertyValue::Integer(_) => {
            let id = def.value_type.id();
            id == "decimal" || id == "integer" || id == "number"
        }
        PropertyValue::String(_) => {
            let id = def.value_type.id();
            id == "string" || id == "text"
        }
        PropertyValue::Object(_) => {
            let id = def.value_type.id();
            id.starts_with("schema:") || id == "object"
        }
        PropertyValue::Array(_) => def.value_type.id() == "array",
        PropertyValue::Bytes(_) => def.value_type.id() == "bytes",
        PropertyValue::Ref(_) => def.value_type.id() == "ref",
    }
}
//#endregion 🔖️Validation

//#region 🔖️BatchHelpers
/// ▶️ Diff-based apply of one mutation — thin `ColdMutation::diff` + `protocol::apply_diff_cold` delegate through the central applier.
pub fn apply_trinity_graph_mutation(snapshot: &mut JackSnapshot, mutation: &TrinityGraphMutation) -> protocol::MutationApplyResult<()> {
    let outcome = <TrinityGraphMutation as ColdMutation<JackSnapshot>>::diff(mutation, snapshot);
    let next = protocol::apply_diff_cold(outcome.diff(), snapshot)?;
    *snapshot = next;
    Ok(())
}

pub fn inverse_trinity_graph_mutation(projection: &JackSnapshot, mutation: &TrinityGraphMutation) -> Result<Vec<TrinityGraphMutation>, semio_framework_value::ValueError> {
    Ok({
    mutation.inverse(projection)?

    })
}

/// ▶️ Validates then applies a batch of operations, failing atomically on the first invalid one.
pub fn apply_trinity_graph_mutations(snapshot: JackSnapshot, operations: &[TrinityGraphMutation]) -> Result<JackSnapshot, crate::standards::v1::subsets::any::schema::errors::TrinityRamError> {
    let mut snapshot = snapshot;
    for operation in operations {
        validate_trinity_graph_operation(operation, &snapshot)?;
        apply_trinity_graph_mutation(&mut snapshot, operation)?;
    }
    Ok(snapshot)
}

/// ▶️ Validates a batch incrementally, then dispatches it as one VCS edit.
pub async fn dispatch_trinity_graph_mutations(store: &mut TrinityGraphStore, operations: Vec<TrinityGraphMutation>, identity: &mut ::store::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<(), crate::standards::v1::subsets::any::schema::errors::TrinityRamError> {
    if operations.is_empty() {
        return Ok(());
    }
    let mut snapshot = store.snapshot()?;
    for operation in &operations {
        validate_trinity_graph_operation(operation, &snapshot)?;
        apply_trinity_graph_mutation(&mut snapshot, operation)?;
    }
    store.dispatch(ArtifactCommand::Apply { mutations: operations, transaction: None }, identity).await.map_err(crate::standards::v1::subsets::any::schema::errors::TrinityRamError::from).map(|_| ())
}
//#endregion 🔖️BatchHelpers

//#region 🧪️Tests
//#endregion 🧪️Tests
