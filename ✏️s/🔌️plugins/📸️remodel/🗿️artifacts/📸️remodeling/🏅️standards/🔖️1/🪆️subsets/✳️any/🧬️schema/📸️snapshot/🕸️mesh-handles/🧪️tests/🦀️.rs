//! 🧪️ The borrowed mesh envelope agrees with materialization on neutral encoded leaves.

use super::{durable_mesh_is_valid, mesh_from_durable_chunks, ByteBuffer};

#[derive(serde::Deserialize)]
struct Leaf {
    tag: u8,
    #[serde(default)]
    words: Vec<u32>,
    #[serde(default)]
    bytes: Vec<u8>,
}

#[derive(serde::Deserialize)]
struct Case {
    name: String,
    leaves: Vec<Leaf>,
    valid: bool,
}

#[test]
fn borrowed_mesh_validation_matches_materialization() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("🧫️leaves.json")).unwrap();
    for case in cases {
        let chunks: Vec<ByteBuffer> = case.leaves.into_iter().map(|leaf| {
            ByteBuffer(std::iter::once(leaf.tag).chain(leaf.words.into_iter().flat_map(u32::to_le_bytes)).chain(leaf.bytes).collect())
        }).collect();
        assert_eq!(mesh_from_durable_chunks(&chunks).is_some(), case.valid, "{}", case.name);
        assert_eq!(durable_mesh_is_valid(&chunks), case.valid, "{}", case.name);
    }
}
