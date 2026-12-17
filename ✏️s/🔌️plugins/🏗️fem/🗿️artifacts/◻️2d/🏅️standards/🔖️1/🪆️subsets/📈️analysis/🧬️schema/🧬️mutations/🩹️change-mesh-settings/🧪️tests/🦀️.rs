//! 🔬️ Sparse global mesh replay and undo against the language-neutral fixture.

use protocol::ColdMutation;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy::Reject};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemMeshSettings;
use semio_s_artifact_fem_2d_mutations::cold_laws::apply_cold_mutation;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;

const FIXTURE: &str = include_str!("../../../../../../../../../../🧪️tests/🧱️field-intent/mesh-global-replay.json");

#[test]
fn global_mesh_replay_and_undo_preserve_concurrent_fields() {
    let contract: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let mut before = Fem2dSnapshotValue::default();
    let sizes = &contract["localSizes"]["2"];
    let mut base_mesh = contract["base"]["mesh"].clone();
    base_mesh["sizes"] = sizes.clone();
    before.mesh = Some(from_json_str::<FemMeshSettings>(&base_mesh.to_string(), Reject).unwrap());
    before.analysis.modal_count = usize::try_from(contract["base"]["modalCount"].as_u64().unwrap()).unwrap();

    let operation = |key: &str| from_json_str::<Fem2dMutation>(&contract[key].to_string(), Reject).unwrap();
    let settings = |key: &str| {
        let mut mesh = contract[key].clone();
        mesh["sizes"] = sizes.clone();
        from_json_str::<FemMeshSettings>(&mesh.to_string(), Reject).unwrap()
    };
    let first = operation("first");
    let concurrent = operation("concurrent");
    let current = apply_cold_mutation(&before, &concurrent).unwrap().0;
    let combined = apply_cold_mutation(&current, &first).unwrap().0;
    let reversed = apply_cold_mutation(&apply_cold_mutation(&before, &first).unwrap().0, &concurrent).unwrap().0;
    assert_eq!(combined, reversed);
    assert_eq!(combined.analysis, before.analysis);
    assert_eq!(combined.mesh, Some(settings("expected")));

    let inverse = first.inverse(&before).unwrap();
    let [undo] = inverse.as_slice() else { panic!("expected an inverse") };
    let undone = apply_cold_mutation(&combined, undo).unwrap().0;
    assert_eq!(undone.mesh, Some(settings("afterUndo")));
    assert_eq!(undone.analysis, before.analysis);

    for operation in [&operation("refusedOnLive"), &operation("invalidClear")] {
        let outcome = operation.diff(&current);
        assert!(outcome.diff().mesh.is_none());
        assert!(!outcome.messages().is_empty());
        assert!(operation.inverse(&current).unwrap().is_empty());
    }
    assert!(operation("refusedOnLive").diff(&before).diff().mesh.is_some());
}

#[test]
fn clearing_optional_controls_restores_the_absent_default_mesh() {
    let contract: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let before = Fem2dSnapshotValue::default();
    let operation = |key: &str| from_json_str::<Fem2dMutation>(&contract[key].to_string(), Reject).unwrap();
    let add = operation("addFromDefaults");
    let with_mesh = apply_cold_mutation(&before, &add).unwrap().0;
    let inverse = add.inverse(&before).unwrap();
    let [Fem2dMutation::ChangeMeshSettings(undo)] = inverse.as_slice() else { panic!("expected a mesh patch inverse") };
    let clear = operation("undoToDefaults");
    let Fem2dMutation::ChangeMeshSettings(expected) = &clear else { panic!("expected a mesh patch") };
    assert_eq!(undo.patch, expected.patch);
    let restored = apply_cold_mutation(&with_mesh, &clear).unwrap().0;
    assert_eq!(restored, before);
}
