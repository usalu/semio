use super::*;
use semio_framework_3d::mesh::{HalfedgeMesh, MeshModelingOps};

fn state(kind: &str) -> LowpolyMeshState {
    let mesh = match kind {
        "box" => HalfedgeMesh::box_prim(1.0, 1.0, 1.0),
        _ => HalfedgeMesh::cylinder_prim(0.5, 1.0, 12),
    };
    LowpolyMeshState::from_mesh(mesh.unwrap())
}

#[test]
fn a_delta_and_its_split_parts_reproduce_the_target_and_undo() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let (before, after) = (state(case["before"].as_str().unwrap()), state(case["after"].as_str().unwrap()));
        let delta = LowpolyMeshDelta::between(&before, &after);
        assert_eq!(delta.is_empty(), before == after, "{}", case["name"]);
        let mut patched = before.clone();
        delta.apply(&mut patched).unwrap();
        assert!(patched == after, "{}: whole delta", case["name"]);
        let budget = case["budget"].as_u64().unwrap() as usize;
        let mut stepped = before.clone();
        for part in delta.split(budget) {
            assert!(part.estimated_bytes() <= budget || !part.attributes.is_empty(), "{}: part over budget", case["name"]);
            part.apply(&mut stepped).unwrap();
        }
        assert!(stepped == after, "{}: split parts", case["name"]);
        LowpolyMeshDelta::between(&after, &before).apply(&mut stepped).unwrap();
        assert!(stepped == before, "{}: inverse", case["name"]);
    }
}
