//! 🌀️ Uniform stress states of a 3D block from language-neutral documents: a face traction on an elastic face foundation and a restrained thermal bar, against the closed forms the NumPy oracle beside this file checks.

use super::*;
#[path = "../🧰️persisted/🦀️.rs"]
mod persisted;
use crate::fem3d_engine::meshing;
use persisted::persist;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;
use semio_s_fem_model::Dof;

const FIXTURE: &str = include_str!("../🧫️fixtures/🌀️uniform-states/🔣️.json");

fn close(actual: f64, expected: f64, label: &str) {
    assert!((actual - expected).abs() <= 1e-8 * expected.abs().max(1e-6), "{label}: {actual} vs {expected}");
}

#[test]
fn every_fixture_case_solves_to_its_closed_form() {
    let fixture: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture parses");
    for case in fixture["cases"].as_array().expect("cases") {
        let id = case["id"].as_str().expect("id");
        let number = |value: &semio_framework_value::DslValue| value.as_f64().expect("number");
        let value = <Fem3dSnapshotValue as semio_framework_value::FromValue>::from_value(case["document"].clone()).expect("document decodes");
        let doc = persist(value);
        let (nodes, _, _, _) = meshing::resolve_geometry(&doc).expect("resolves");
        let result = fem3d_solve(&doc, "c").expect("solves");
        let probe: Vec<f64> = case["probe"].as_array().expect("probe").iter().map(number).collect();
        let node = nodes.iter().find(|node| (0..3).all(|axis| (node.pos[axis] - probe[axis]).abs() < 1e-9)).expect("a mesh node at the probe");
        let displacement = result.displacements.iter().find(|entry| entry.node_id == node.id).expect("probe displacement");
        for (dof, expected) in [Dof::Tx, Dof::Ty, Dof::Tz].into_iter().zip(case["displacement"].as_array().expect("displacement")) {
            close(displacement.values[dof.index()], number(expected), &format!("{id} {dof:?}"));
        }
        let start: f64 = result.reactions.iter().filter(|entry| entry.dof == Dof::Tx && nodes.iter().any(|node| node.id == entry.node_id && node.pos[0].abs() < 1e-9)).map(|entry| entry.value).sum();
        close(start, number(&case["reactionXAtStart"]), &format!("{id} reaction"));
    }
}
