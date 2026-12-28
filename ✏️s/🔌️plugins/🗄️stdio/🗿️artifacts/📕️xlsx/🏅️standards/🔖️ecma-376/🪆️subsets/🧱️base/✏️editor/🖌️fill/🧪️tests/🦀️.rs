use super::*;

fn value(json: &serde_json::Value) -> XlsxCellValue {
    if json.is_null() { XlsxCellValue::Empty }
    else if let Some(flag) = json.as_bool() { XlsxCellValue::Boolean(flag) }
    else if let Some(number) = json.as_f64() { XlsxCellValue::Number(number) }
    else if let Some(text) = json.as_str() { XlsxCellValue::InlineString(text.into()) }
    else { XlsxCellValue::Formula { expr: json["formula"].as_str().unwrap().into(), cached: json["cached"].as_f64().map(|number| Box::new(XlsxCellValue::Number(number))) } }
}

#[test]
fn fill_values_copy_the_source_edge_and_translate_formulas() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️values.json")).unwrap();
    for case in fixture.as_array().unwrap() {
        let cells = case["cells"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect::<Vec<_>>();
        let source = case["source"].as_array().unwrap().iter().map(value).collect::<Vec<_>>();
        let direction = if case["direction"] == "right" { FillDirection::Right } else { FillDirection::Down };
        let revision = [7; 32];
        let mut plan = FillValues::new(&cells, direction, &source, revision).unwrap().unwrap();
        assert_eq!(plan.sheet(), "rId1");
        let expected = case["expected"].as_array().unwrap().iter().map(|row| (row[0].as_u64().unwrap() as u32, row[1].as_u64().unwrap() as u32, value(&row[2]))).collect::<Vec<_>>();
        let first = plan.advance(revision).unwrap().unwrap();
        let checkpoint = plan.checkpoint();
        let mut values = vec![first];
        while let Some(value) = plan.advance(revision).unwrap() { values.push(value); }
        assert_eq!(values, expected, "{case}");
        let mut resumed = FillValues::resume(&checkpoint, revision).unwrap();
        let mut values = Vec::new();
        while let Some(value) = resumed.advance(revision).unwrap() { values.push(value); }
        let resumed = values;
        assert_eq!(resumed, expected[1..].to_vec(), "{case}");
        assert!(FillValues::resume(&checkpoint, [8; 32]).is_err());
        assert!(FillValues::new(&cells, direction, &source[..source.len() - 1], revision).is_err());
    }
}

#[test]
fn fill_checkpoint_refuses_changed_revision_without_advancing() {
    let case: serde_json::Value = serde_json::from_str(include_str!("🧫️resume.json")).unwrap();
    let ids = case["cells"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let source = case["source"].as_array().unwrap().iter().map(value).collect::<Vec<_>>();
    let revision = [case["revision"].as_u64().unwrap() as u8; 32];
    let stale = [case["changedRevision"].as_u64().unwrap() as u8; 32];
    let expected = case["expected"].as_array().unwrap().iter().map(|row| (row[0].as_u64().unwrap() as u32, row[1].as_u64().unwrap() as u32, value(&row[2]))).collect::<Vec<_>>();
    let mut plan = FillValues::new(&ids, FillDirection::Down, &source, revision).unwrap().unwrap();
    assert!(plan.advance(stale).is_err());
    assert_eq!(plan.advance(revision).unwrap(), Some(expected[0].clone()));
    let checkpoint = plan.checkpoint();
    assert!(FillValues::resume(&checkpoint, stale).is_err());
    let mut resumed = FillValues::resume(&checkpoint, revision).unwrap();
    assert!(resumed.advance(stale).is_err());
    assert_eq!(resumed.advance(revision).unwrap(), Some(expected[1].clone()));
    assert_eq!(resumed.advance(revision).unwrap(), None);
}
