//! 🧪️ Source-layer ranges resolve to names and retire one entry per step.

use super::*;

#[test]
fn ranges_resolve_to_names_and_retire_one_entry_per_step() {
    let mut layers = World3dSourceLayers { names: vec!["Walls".into(), String::new()], primitives: vec![0, 1], nodes: vec![0, 0], edges: Vec::new() };
    for (edge, layer, authored) in [(0, 1, true), (1, 1, true), (2, 0, true), (3, 0, false)] {
        World3dEdgeLayer::record(&mut layers.edges, edge, layer, authored);
    }
    assert_eq!(layers.edges.len(), 3);
    assert_eq!(layers.authored_edges().map(|range| (range.first_edge, range.edge_count)).collect::<Vec<_>>(), [(0, 2), (2, 1)]);
    assert_eq!(layers.edge_range(3).map(|range| range.authored), Some(false));
    assert_eq!([layers.primitive_layer(0), layers.primitive_layer(1), layers.primitive_layer(9)], ["Walls", "", ""]);
    assert_eq!([0, 1, 2, 3, 4].map(|edge| layers.edge_layer(edge)), [Some(""), Some(""), Some("Walls"), Some("Walls"), None]);
    let mut steps = 0;
    while !layers.close_step() {
        steps += 1;
    }
    assert_eq!(steps, 9);
    assert!(layers.is_empty());
}
