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
    assert_eq!(Nest3dProblem::new(&document), Err(Nest3dProblemError::MeshChild("crate".into())));
}
