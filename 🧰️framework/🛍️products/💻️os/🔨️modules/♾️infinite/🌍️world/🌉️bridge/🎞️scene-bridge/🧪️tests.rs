use super::*;

#[test]
fn mesh_index_preserves_draw_and_instance_order() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🌉️scene-bridge/instance-groups.json")).unwrap();
    let instances: Vec<World3dSceneInstanceEntry> = serde_json::from_value(fixture["instances"].clone()).unwrap();
    let meshes: Vec<String> = serde_json::from_value(fixture["drawMeshes"].clone()).unwrap();
    let expected: Vec<Vec<String>> = serde_json::from_value(fixture["expectedDrawInstances"].clone()).unwrap();
    let index = instances_by_mesh(&instances);
    let actual: Vec<Vec<&str>> = meshes.iter().filter_map(|mesh| index.get(mesh.as_str())).map(|group| group.iter().map(|instance| instance.id.as_str()).collect()).collect();
    assert_eq!(actual, expected);
}
