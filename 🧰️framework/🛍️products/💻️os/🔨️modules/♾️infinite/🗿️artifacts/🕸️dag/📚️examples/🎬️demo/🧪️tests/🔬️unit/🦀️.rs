use super::*;

#[test]
fn the_demo_snapshot_wires_five_nodes_through_four_edges() {
    let snapshot = dag_demo_host_snapshot();
    assert_eq!(snapshot.nodes.len(), 5);
    assert_eq!(snapshot.edges.len(), 4);
    assert!(snapshot.edges.iter().all(|edge| snapshot.nodes.iter().any(|node| edge.source.starts_with(&node.id))));
}

#[test]
fn the_demo_text_is_the_printed_document() {
    assert!(super::super::DAG_DEMO_TEXT.starts_with("semio dag.dag.dsl v1"));
}
