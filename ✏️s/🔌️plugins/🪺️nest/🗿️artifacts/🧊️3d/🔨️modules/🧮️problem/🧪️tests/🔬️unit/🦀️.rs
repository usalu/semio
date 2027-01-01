//! 🧪️ The document to engine mapping against the language-neutral fixture.

use super::*;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture parses")
}

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    from_json_str(&value.to_string(), JsonMemberPolicy::Reject).expect("fixture decodes")
}

fn numbers(value: &serde_json::Value) -> Vec<f64> {
    value.as_array().expect("array").iter().map(|v| v.as_f64().expect("number")).collect()
}

fn compiled() -> Nest3dProblem {
    Nest3dProblem::new(&decode::<Nest3dSnapshot>(&fixture()["document"])).expect("compiles")
}

#[test]
fn staged_problem_conversion_matches_the_fixture_one_kind_at_a_time() {
    let document = std::sync::Arc::new(decode::<Nest3dSnapshot>(&fixture()["document"]));
    let expected = Nest3dProblem::new(&document).unwrap();
    let mut work = Nest3dProblemPreparation::new(document);
    let mut turns = 0;
    while !work.advance(None).unwrap() { turns += 1; assert!(turns < 100); }
    assert!(turns > 0);
    assert_eq!(work.finish().unwrap(), expected);
}

#[test]
fn parts_and_containers_are_numbered_by_id() {
    let compiled = compiled();
    let expected = fixture()["expected"].clone();
    for (index, id) in expected["parts"].as_array().expect("parts").iter().enumerate() {
        assert_eq!(compiled.key(InstanceId::new(index as u32, 0)).expect("key").part_id, id.as_str().expect("id"));
    }
    for (index, id) in expected["containers"].as_array().expect("containers").iter().enumerate() {
        assert_eq!(compiled.stock(id.as_str().expect("id"), 0), Some(StockId::new(index as u32, 0)));
    }
    let problem = compiled.problem();
    for (index, part) in problem.parts.iter().enumerate() {
        assert_eq!(f64::from(part.group.expect("group")), numbers(&expected["groups"])[index]);
        assert_eq!(part.containers.iter().map(|c| f64::from(*c)).collect::<Vec<_>>(), numbers(&expected["allowed"][index]));
    }
    let balance = problem.rules.balance.expect("balance");
    assert_eq!(vec![balance.x, balance.y], numbers(&expected["balance"]));
    assert_eq!(problem.parts[1].centre_of_mass.expect("centre").to_vec(), numbers(&expected["centreOfMass"]));
    assert_eq!(problem.containers[1].obstacles[0].position.to_vec(), numbers(&expected["obstacle"]));
    assert!(problem.validate().is_ok());
}

#[test]
fn rows_map_to_box_centres_and_back_unchanged() {
    let compiled = compiled();
    for pose in fixture()["poses"].as_array().expect("poses") {
        let row: Placement3d = decode(&pose["row"]);
        let placement = compiled.engine_placement(&row).expect("admitted");
        for (found, expected) in placement.pose.position.iter().zip(numbers(&pose["centre"])) {
            assert!((found - expected).abs() < 1e-9, "{found} instead of {expected}");
        }
        let back = compiled.placement(&placement).expect("row");
        assert!(same_pose(&back, &row) && back.pinned == row.pinned, "{back:?}");
    }
}

#[test]
fn rows_naming_missing_copies_are_left_out() {
    let compiled = compiled();
    let mut row: Placement3d = decode(&fixture()["poses"][0]["row"]);
    row.copy = 3;
    assert_eq!(compiled.engine_placement(&row), None);
    row.copy = 0;
    row.container_copy = 2;
    assert_eq!(compiled.engine_placement(&row), None);
}

#[test]
fn a_mesh_child_is_refused_by_name() {
    let mut document: Nest3dSnapshot = decode(&fixture()["document"]);
    document.parts[0].shape = decode(&serde_json::json!({ "kind": "meshChild", "child": { "childId": "mesh", "target": { "artifactId": "mesh", "dialect": { "artifactKind": "s.stdio.semio", "standard": "v1", "subset": "mesh" } } } }));
    assert_eq!(Nest3dProblem::new(&document), Err(Nest3dProblemError::MeshChild { id: "crate".into(), container: false, cause: MeshChildGeometryError::Absent }));
}

#[test]
fn attached_mesh_children_compile_for_parts_and_containers() {
    let mut document: Nest3dSnapshot = decode(&fixture()["document"]);
    let mesh: serde_json::Value = serde_json::from_str(include_str!("../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧫️mesh-child.json")).unwrap();
    let owner = std::sync::Arc::new(decode::<SemioMeshSnapshot>(&mesh["snapshot"]));
    document.parts[0].shape = decode(&serde_json::json!({ "kind": "meshChild", "child": { "childId": "mesh", "target": { "artifactId": "mesh", "dialect": { "artifactKind": "s.stdio.semio", "standard": "v1", "subset": "mesh" } } } }));
    if let Shape3d::MeshChild { child } = &mut document.parts[0].shape { child.set_local_owner(owner.clone()); }
    document.containers[0].shape = decode(&serde_json::json!({ "kind": "meshChild", "scale": [1.0, 1.0, 1.0], "child": { "childId": "mesh", "target": { "artifactId": "mesh", "dialect": { "artifactKind": "s.stdio.semio", "standard": "v1", "subset": "mesh" } } } }));
    if let ContainerShape3d::MeshChild { child, .. } = &mut document.containers[0].shape { child.set_local_owner(owner); }
    let compiled = Nest3dProblem::new(&document).unwrap();
    let mut staged = Nest3dProblemPreparation::new(std::sync::Arc::new(document));
    while !staged.advance(None).unwrap() {}
    assert_eq!(staged.finish().unwrap(), compiled);
    assert!(compiled.problem().parts.iter().any(|part| matches!(&part.shape, SpatialShape::Mesh { vertices, triangles } if vertices[0] == [1.0, 2.0, 3.0] && triangles.len() == 4)));
    assert!(compiled.problem().containers.iter().any(|container| matches!(&container.shape, ContainerShape::Mesh { vertices, triangles } if vertices[0] == [1.0, 2.0, 3.0] && triangles.len() == 4)));
}

#[test]
fn inline_target_mesh_scale_reaches_the_solver() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/mesh-scale.json")).unwrap();
    let positions: Vec<f64> = decode(&case["positions"]);
    let indices: Vec<u32> = decode(&case["indices"]);
    let source_id = mesh_source_id(&positions, &indices);
    let mut document = Nest3dSnapshot::default();
    document.containers.push(Container3d { id: "scaled".into(), quantity: 1, shape: ContainerShape3d::Mesh { positions, indices, source_id, scale: [2.0, 3.0, 0.5] }, ..Container3d::default() });
    let problem = Nest3dProblem::new(&document).unwrap();
    let ContainerShape::Mesh { vertices, triangles } = &problem.problem().containers[0].shape else { panic!("expected mesh") };
    assert_eq!(vertices, &decode::<Vec<[f64; 3]>>(&case["vertices"]));
    assert_eq!(triangles.len(), 4);
    if let ContainerShape3d::Mesh { scale, .. } = &mut document.containers[0].shape { *scale = [0.0, 1.0, 1.0]; }
    assert!(matches!(Nest3dProblem::new(&document), Err(Nest3dProblemError::InvalidMesh { .. })));
}
