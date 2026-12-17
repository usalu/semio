//! 🔬️ Sparse analysis replay and undo against a neutral fixture.

use protocol::ColdMutation;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy::Reject};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemAnalysisSettings, FemMeshSettings};
use semio_s_artifact_fem_2d_mutations::cold_laws::apply_cold_mutation;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;

#[test]
fn sparse_analysis_replay_preserves_solver_settings_and_mesh() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("analysis-replay.json")).unwrap();
    let mut before = Fem2dSnapshotValue::default();
    before.analysis = from_json_str::<FemAnalysisSettings>(&contract["baseAnalysis"].to_string(), Reject).unwrap();
    before.mesh = Some(from_json_str::<FemMeshSettings>(&contract["mesh"].to_string(), Reject).unwrap());
    let operation = |key: &str| from_json_str::<Fem2dMutation>(&contract[key].to_string(), Reject).unwrap();
    let settings = |key: &str| from_json_str::<FemAnalysisSettings>(&contract[key].to_string(), Reject).unwrap();
    let first = operation("first");
    let second = operation("second");
    let applied = apply_cold_mutation(&apply_cold_mutation(&before, &second).unwrap().0, &first).unwrap().0;
    let reversed = apply_cold_mutation(&apply_cold_mutation(&before, &first).unwrap().0, &second).unwrap().0;
    assert_eq!(applied, reversed);
    assert_eq!(applied.analysis, settings("combined"));
    assert_eq!(applied.mesh, before.mesh);
    let inverse = first.inverse(&before).unwrap();
    let [undo] = inverse.as_slice() else { panic!("one inverse") };
    let restored = apply_cold_mutation(&applied, undo).unwrap().0;
    assert_eq!(restored.analysis, settings("afterUndo"));
    assert_eq!(restored.mesh, before.mesh);

    let invalid = operation("refused");
    let outcome = invalid.diff(&before);
    assert!(!outcome.messages().is_empty());
    assert!(outcome.diff().analysis.is_none());
    assert!(invalid.inverse(&before).unwrap().is_empty());
}
