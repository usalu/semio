use super::*;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;

#[semio_framework_async_macros::async_test]
async fn artifact_kind_declares_the_graph_dag_component_kind() {
    assert_eq!(artifact_kind().id, "graph.dag");
    assert_eq!(artifact_kind().schema, DAG_DOCUMENT_SCHEMA);
}

#[semio_framework_async_macros::async_test]
async fn default_snapshot_matches_artifact_schema() {
    assert_eq!(default_snapshot().schema, DAG_DOCUMENT_SCHEMA);
}

/// 🌉️ The demo scene round-trips through the composed graph content exactly (native slots + typed properties).
#[semio_framework_async_macros::async_test]
async fn node_edge_content_round_trips_through_the_composed_child_snapshot() {
    let scene = examples::demo::scene();
    assert_eq!(dag_scene_of_content(&dag_content_snapshot(&scene)), scene);
}

/// 🌱️ Only the derivable contents (bundled demo, empty graph) have a genesis pack; any other child id is not derivable,
/// so a decoded parent never needs a working scene on its handle (design §20.15).
#[semio_framework_async_macros::async_test]
async fn only_derivable_children_have_a_genesis_pack() {
    use pack::snapshot::ArtifactPack;
    let demo = default_snapshot();
    let pack = genesis_dag_child_pack(&demo, "content", &demo.content.child_id).expect("the demo content is derivable");
    assert_eq!(dag_scene_of_content(&SemioGraphSnapshot::decode_pack(&pack).expect("genesis pack decodes")), examples::demo::scene());
    let empty = empty_snapshot();
    assert!(genesis_dag_child_pack(&empty, "content", &empty.content.child_id).is_some(), "the empty graph is derivable");
    let other = DagSnapshot { content: dag_content_child_handle(&DagScene { nodes: vec![schema::default_node_for_kind("note", "x", 0.0, 0.0)], edges: Vec::new() }), ..default_snapshot() };
    assert!(genesis_dag_child_pack(&other, "content", &other.content.child_id).is_none());
    assert!(genesis_dag_child_pack(&demo, "other-slot", &demo.content.child_id).is_none());
}

/// 🧬️ The projection names exactly the snapshot's declared child slots — what the live envelope load checks
/// before a decoded document may replace the store.
#[test]
fn the_child_restore_projection_names_every_declared_child_slot() {
    let snapshot = crate::default_snapshot();
    let projection = crate::dag_child_restore_projection(&snapshot).expect("the loaded-parent child projection");
    assert_eq!(projection.len(), <crate::DagSnapshot as semio_framework_schema_composition::ArtifactCompositionFields>::child_slots().len());
}

/// 🕸️ A shared node (`c`), parallel edges (`a` to `b`), ports, attributes and an isolated node (`d`).
fn hub_graph(back_edge: bool) -> SemioGraphSnapshot {
    use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA};
    let node = |id: &str| SemioGraphNode { id: GraphNodeId::new(id), label: format!("node {id}"), kind: "computation".into(), ..Default::default() };
    let edge = |id: &str, source: &str, target: &str| SemioGraphEdge { id: GraphEdgeId::new(id), source: GraphNodeId::new(source), target: GraphNodeId::new(target), source_port: Some("out".into()), label: format!("edge {id}"), ..Default::default() };
    let mut edges = vec![edge("e1", "a", "b"), edge("e2", "a", "b"), edge("e3", "a", "c"), edge("e4", "b", "c")];
    if back_edge {
        edges.push(edge("e5", "c", "a"));
    }
    SemioGraphSnapshot { schema: STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.into(), nodes: ["a", "b", "c", "d"].map(node).into(), edges }
}

fn hub_entry(direction: semio_os_kernel::io::io_mechanism::IoEntryDirection) -> &'static semio_os_kernel::io::io_mechanism::IoEntry {
    semio_s_artifact_dag_dag_schema::standards::v1::subsets::any::io::io().entries.iter().find(|entry| entry.direction == direction && (entry.from.artifact_kind == "s.stdio.semio" || entry.into.artifact_kind == "s.stdio.semio")).expect("the graph hub edge is declared")
}

fn run_hub(direction: semio_os_kernel::io::io_mechanism::IoEntryDirection, payload: Vec<u8>) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
    let entry = hub_entry(direction);
    semio_framework_test_original_snapshot_owners::with_original_native(|control| (entry.run)(&semio_framework::io_schema::IoPayload::Binary(payload), control))
}

#[semio_framework_async_macros::async_test]
async fn a_hub_graph_survives_the_dag_with_identity_ports_direction_and_attributes() {
    use pack::snapshot::ArtifactPack;
    use semio_framework::io_schema::IoPayload;
    use semio_os_kernel::io::io_mechanism::IoEntryDirection;
    let graph = hub_graph(false);
    let IoPayload::Binary(carrier) = run_hub(IoEntryDirection::Import, graph.encode_pack()).expect("an acyclic graph imports").value else { panic!("binary carrier") };
    let IoPayload::Binary(exported) = run_hub(IoEntryDirection::Export, carrier).expect("the carrier exports").value else { panic!("binary graph") };
    assert_eq!(SemioGraphSnapshot::decode_pack(&exported).expect("graph pack"), graph);
}

#[semio_framework_async_macros::async_test]
async fn a_cycle_is_refused_and_named() {
    use pack::snapshot::ArtifactPack;
    let error = run_hub(semio_os_kernel::io::io_mechanism::IoEntryDirection::Import, hub_graph(true).encode_pack()).expect_err("a dag is acyclic");
    assert!(format!("{error:?}").contains("dag.cycle: a -> b -> c -> a"), "{error:?}");
}
