use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;

#[path = "🧰️support.rs"]
mod support;
use support::fixture;

#[test]
fn missing_point_quality_names_the_persisted_state() {
    let mut scene = default_remodeling_scene();
    assert!(!controls::quality_has_results(&scene));
    scene.results.sparse = Some(Default::default());
    assert!(controls::quality_has_results(&scene));
    scene.results.sparse = None;
    scene.results.dense = Some(Default::default());
    assert!(controls::quality_has_results(&scene));
    scene.results.dense = None;
    scene.results.trajectory = Some(Default::default());
    assert!(controls::quality_has_results(&scene));
    scene.results.trajectory = None;
    scene.results.qc = Some(Default::default());
    assert!(controls::quality_has_results(&scene));
    for row in fixture()["qualityUnavailable"].as_array().unwrap() {
        let (en, de) = controls::quality_missing_words(row["hasResults"].as_bool().unwrap());
        assert_eq!(en, row["en"].as_str().unwrap());
        assert_eq!(de, row["de"].as_str().unwrap());
    }
}

