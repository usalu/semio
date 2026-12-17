use semio_s_artifact_process_process3d_inferences::move_member::translated_member_bounds;

/// 🧭️ Checks the swept placement of a prepared sheet along its full travel.
#[test]
fn translated_member_matches_the_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️cases/move-member.json")).unwrap();
    let source = serde_json::from_value(fixture["source"].clone()).unwrap();
    for row in fixture["tests"].as_array().unwrap() {
        let offset = serde_json::from_value(row["offset"].clone()).unwrap();
        let occupied: Vec<[[f64; 3]; 2]> = serde_json::from_value(row["occupied"].clone()).unwrap();
        let expected: Option<[[f64; 3]; 2]> = serde_json::from_value(row["ends"].clone()).unwrap();
        let actual = translated_member_bounds(source, offset, occupied);
        assert_eq!(actual.is_some(), expected.is_some(), "{}", row["id"]);
        if let (Some(actual), Some(expected)) = (actual, expected) {
            assert!(actual.into_iter().flatten().zip(expected.into_iter().flatten()).all(|(a,b)| (a-b).abs() < 1e-12));
        }
    }
    assert!(translated_member_bounds(source, [f64::NAN, 1.0, 0.0], []).is_none());
}
