//! 🧪️ Checks that the 3D command projection and cold replay agree on sparse mesh edits.

use protocol::ColdMutation;
use semio_framework_pack_json::{JsonMemberPolicy::Reject, from_json_str};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::{snapshot::Fem3dSnapshotValue, structure::FemMeshSettings};
use semio_s_artifact_fem_3d_mutations::{cold_laws::apply_cold_mutation, standards::v1::subsets::any::schema::mutations::Fem3dMutation};

const FIXTURE: &str = include_str!("../../../../../../../../../../🧪️tests/🧱️field-intent/mesh-global-replay.json");

#[test]
fn mesh_candidate_and_replay_preserve_concurrent_fields() {
    let contract: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let settings = |mut mesh: serde_json::Value| {
        mesh["sizes"] = contract["localSizes"]["3"].clone();
        from_json_str::<FemMeshSettings>(&mesh.to_string(), Reject).unwrap()
    };
    let operation = |key: &str| from_json_str::<Fem3dMutation>(&contract[key].to_string(), Reject).unwrap();
    let before = Fem3dSnapshotValue { mesh: Some(settings(contract["base"]["mesh"].clone())), ..Default::default() };
    let first = operation("first");
    let concurrent = operation("concurrent");
    let current = apply_cold_mutation(&before, &concurrent).unwrap().0;
    let combined = apply_cold_mutation(&current, &first).unwrap().0;
    let reversed = apply_cold_mutation(&apply_cold_mutation(&before, &first).unwrap().0, &concurrent).unwrap().0;
    assert_eq!(combined, reversed);
    assert_eq!(combined.mesh, Some(settings(contract["expected"].clone())));
    let Fem3dMutation::ChangeMeshSettings(edit) = &first else { panic!("expected mesh settings edit") };
    assert_eq!(edit.patch.candidate(current.mesh.as_ref().unwrap()).unwrap(), combined.mesh.clone().unwrap());

    let inverse = first.inverse(&before).unwrap();
    let [undo] = inverse.as_slice() else { panic!("expected one inverse") };
    let undone = apply_cold_mutation(&combined, undo).unwrap().0;
    assert_eq!(undone.mesh, Some(settings(contract["afterUndo"].clone())));

    for key in ["refusedOnLive", "invalidClear"] {
        let operation = operation(key);
        assert!(operation.diff(&current).diff().mesh.is_none());
        let Fem3dMutation::ChangeMeshSettings(edit) = operation else { panic!("expected mesh settings edit") };
        assert!(edit.patch.candidate(current.mesh.as_ref().unwrap()).is_err());
    }
}
