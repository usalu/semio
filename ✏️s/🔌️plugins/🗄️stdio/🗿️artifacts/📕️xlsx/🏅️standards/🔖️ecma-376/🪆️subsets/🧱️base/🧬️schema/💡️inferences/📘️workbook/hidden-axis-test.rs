use super::*;

#[test]
fn neutral_visibility_mapping() {
    let fixtures: serde_json::Value = serde_json::from_str(include_str!("hidden-axis-fixtures.json")).unwrap();
    for case in fixtures.as_array().unwrap() {
        let intervals = case["intervals"].as_array().unwrap().iter().map(|value| VisibilityInterval { start: value[0].as_u64().unwrap() as u32, end: value[1].as_u64().unwrap() as u32, hidden: value[2].as_bool().unwrap() }).collect();
        let axis = WorksheetVisibility::new(case["extent"].as_u64().unwrap() as u32, case["defaultHidden"].as_bool().unwrap(), intervals).unwrap();
        let expected = case["visible"].as_array().unwrap();
        assert_eq!(axis.visible_count() as usize, expected.len());
        for (ordinal, value) in expected.iter().enumerate() {
            let physical = value.as_u64().unwrap() as u32;
            assert_eq!(axis.physical_at(ordinal as u32), Some(physical));
            assert_eq!(axis.visible_at(physical), Some(ordinal as u32));
            assert_eq!(axis.visible_before(physical), ordinal as u32);
        }
        assert_eq!(axis.physical_at(expected.len() as u32), None);
    }
}
