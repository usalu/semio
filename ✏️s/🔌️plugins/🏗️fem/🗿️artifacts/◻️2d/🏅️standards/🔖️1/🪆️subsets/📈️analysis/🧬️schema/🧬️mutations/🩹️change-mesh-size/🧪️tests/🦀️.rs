//! 🔬️ Sparse mesh-size replay and undo against a neutral fixture.

use protocol::{ColdMutation, OpText};
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy::Reject};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemMeshSettings, FemMeshSize};
use semio_s_artifact_fem_2d_mutations::cold_laws::apply_cold_mutation;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;

#[test]
fn sparse_mesh_size_replay_and_undo_preserve_other_fields() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🔣️replay.json")).unwrap();
    let mut before = Fem2dSnapshotValue::default();
    before.analysis.modal_count = contract["modalCount"].as_u64().unwrap() as usize;
    before.mesh = Some(from_json_str::<FemMeshSettings>(&contract["baseMesh"].to_string(), Reject).unwrap());
    let operations: Vec<Fem2dMutation> = from_json_str(&contract["operations"].to_string(), Reject).unwrap();
    let expected_sizes: Vec<FemMeshSize> = from_json_str(&contract["projectedSizes"].to_string(), Reject).unwrap();
    let expected_undo: Vec<FemMeshSize> = from_json_str(&contract["expectedAfterUndo"].to_string(), Reject).unwrap();
    let mut combined = before.clone();
    for op in &operations {
        let outcome = op.diff(&combined);
        assert!(outcome.messages().is_empty());
        assert!(outcome.diff().analysis.is_none());
        assert!(outcome.diff().mesh.is_some());
        combined = apply_cold_mutation(&combined, op).unwrap().0;
    }
    assert_eq!(combined.analysis, before.analysis);
    assert_eq!(combined.mesh.as_ref().unwrap().growth_rate, before.mesh.as_ref().unwrap().growth_rate);
    assert_eq!(combined.mesh.as_ref().unwrap().sizes, expected_sizes);
    let inverse = operations[0].inverse(&before).unwrap();
    let [undo] = inverse.as_slice() else { panic!("exactly one inverse") };
    let restored = apply_cold_mutation(&combined, undo).unwrap().0;
    assert_eq!(restored.analysis, before.analysis);
    assert_eq!(restored.mesh.unwrap().sizes, expected_undo);
    let refused: Vec<Fem2dMutation> = from_json_str(&contract["refused"].to_string(), Reject).unwrap();
    for op in refused {
        let outcome = op.diff(&before);
        assert!(!outcome.messages().is_empty());
        assert_eq!(outcome.diff(), &Default::default());
        assert!(op.inverse(&before).unwrap().is_empty());
    }
}

#[test]
fn complete_destination_round_trips_through_the_artifact_text() {
    let op: Fem2dMutation = from_json_str(r#"{"mutation":"changeMeshSize","id":"local","patch":{"target":{"kind":"point","at":[4.25,5.5]}}}"#, Reject).unwrap();
    assert_eq!(Fem2dMutation::parse_op(&op.print_op()).unwrap(), op);
}
