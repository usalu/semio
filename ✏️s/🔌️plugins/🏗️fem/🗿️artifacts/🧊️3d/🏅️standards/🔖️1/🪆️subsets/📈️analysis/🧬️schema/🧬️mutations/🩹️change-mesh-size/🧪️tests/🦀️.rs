//! 🧪️ Checks the 3D local size projection and undo on an independently edited point.

use protocol::ColdMutation;
use semio_framework_pack_json::{JsonMemberPolicy::Reject, from_json_str};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::{snapshot::Fem3dSnapshotValue, structure::{FemMeshSettings, FemMeshSize}};
use semio_s_artifact_fem_3d_mutations::{cold_laws::apply_cold_mutation, standards::v1::subsets::any::schema::mutations::Fem3dMutation};

#[test]
fn mesh_candidate_and_replay_preserve_independent_local_size_fields() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🔣️replay.json")).unwrap();
    let row = |key: &str| from_json_str::<FemMeshSize>(&contract[key].to_string(), Reject).unwrap();
    let operation = |key: &str| from_json_str::<Fem3dMutation>(&contract[key].to_string(), Reject).unwrap();
    let before = Fem3dSnapshotValue { mesh: Some(FemMeshSettings { sizes: vec![row("base")], ..Default::default() }), ..Default::default() };
    let edit = operation("edit");
    let concurrent = operation("concurrent");
    let current = apply_cold_mutation(&before, &concurrent).unwrap().0;
    let combined = apply_cold_mutation(&current, &edit).unwrap().0;
    let reversed = apply_cold_mutation(&apply_cold_mutation(&before, &edit).unwrap().0, &concurrent).unwrap().0;
    assert_eq!(combined, reversed);
    assert_eq!(combined.mesh.as_ref().unwrap().sizes, [row("expected")]);

    let Fem3dMutation::ChangeMeshSize(change) = &edit else { panic!("expected local size edit") };
    assert_eq!(change.patch.candidate(&current.mesh.as_ref().unwrap().sizes[0]).unwrap(), row("expected"));
    assert!(change.patch.candidate(&row("nonPoint")).is_err());
    assert!(operation("conflicting").diff(&current).diff().mesh.is_none());

    let inverse = edit.inverse(&before).unwrap();
    let [undo] = inverse.as_slice() else { panic!("expected one inverse") };
    let undone = apply_cold_mutation(&combined, undo).unwrap().0;
    assert_eq!(undone.mesh.unwrap().sizes, [row("afterUndo")]);
}
