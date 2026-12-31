use super::neighbor_offsets;

#[test]
fn four_connected_neighbors_follow_propagation_order() {
    type Case = (String, u32, u32, u32, u32, Vec<(u32, u32)>);
    let cases: Vec<Case> = serde_json::from_str(include_str!("🧫️fixtures/neighbors.json")).expect("neighbor cases");
    for (name, width, height, x, y, expected) in cases {
        assert_eq!(neighbor_offsets(x, y, width, height).collect::<Vec<_>>(), expected, "{name}");
    }
}
