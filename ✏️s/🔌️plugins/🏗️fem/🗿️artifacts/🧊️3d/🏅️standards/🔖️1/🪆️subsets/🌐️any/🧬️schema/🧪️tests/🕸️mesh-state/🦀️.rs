use super::*;
use crate::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;
use crate::standards::v1::subsets::any::schema::structure::FemMeshSettings;

#[test]
fn reference_conversions_preserve_optional_mesh() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut artifact = Fem3dArtifact::default();
    assert!(artifact.to_reference_snapshot().mesh.is_none());
    for value in fixture["sizes"].as_array().unwrap() {
        let mesh = value.as_f64().map(|size| FemMeshSettings { size: Some(size), ..Default::default() });
        let snapshot = Fem3dSnapshotValue { mesh: mesh.clone(), ..Default::default() };
        let restored = Fem3dArtifact::from_reference_snapshot(snapshot.clone());
        assert_eq!(restored.to_reference_snapshot(), snapshot);
        artifact.set_reference_snapshot(snapshot.clone());
        assert_eq!(artifact.to_reference_snapshot(), snapshot);
    }
}
