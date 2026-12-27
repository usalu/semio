
use crate::*;

#[semio_framework_async_macros::async_test]
async fn empty_definition_matches_default() {
    assert_eq!(empty_block3d_snapshot(), Block3dSnapshot::default());
}

#[semio_framework_async_macros::async_test]
async fn mesh_ids_are_bounded_stable_and_shared_by_url() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️mesh-ids.json")).unwrap();
    let mut snapshot = empty_block3d_snapshot();
    for (index, row) in rows.as_array().unwrap().iter().enumerate() {
        snapshot.representations.push(BlockRepresentation { id: index.to_string(), name: String::new(), mesh_url: Some(row["url"].as_str().unwrap().into()), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() });
    }
    let ids = semio_s_artifact_block_3d_model::block3d_mesh_ids(&snapshot);
    for (id, row) in ids.iter().zip(rows.as_array().unwrap()) { assert_eq!(id.as_deref(), row["id"].as_str()); }
    snapshot.representations.reverse();
    let reversed = semio_s_artifact_block_3d_model::block3d_mesh_ids(&snapshot);
    assert_eq!(ids.into_iter().rev().collect::<Vec<_>>(), reversed);
}
