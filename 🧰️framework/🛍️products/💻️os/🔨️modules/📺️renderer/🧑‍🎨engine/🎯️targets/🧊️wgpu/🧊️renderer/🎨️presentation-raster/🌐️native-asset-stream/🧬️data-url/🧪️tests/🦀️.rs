use super::DataUrlCursor;

#[test]
fn neutral_fixture_decodes_and_rejects_malformed_input() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["valid"].as_array().unwrap() {
        let uri = case["uri"].as_str().unwrap();
        let mut cursor = DataUrlCursor::new(uri, 1024, 16384).unwrap();
        let mut bytes = Vec::new();
        while let Some(page) = cursor.next(uri).unwrap() { bytes.extend(page); }
        let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(hex, case["hex"].as_str().unwrap());
    }
    for uri in fixture["invalid"].as_array().unwrap() {
        let uri = uri.as_str().unwrap();
        let mut valid = false;
        if let Ok(mut cursor) = DataUrlCursor::new(uri, 1024, 16384) {
            valid = loop { match cursor.next(uri) { Ok(Some(_)) => {}, Ok(None) => break true, Err(_) => break false } };
        }
        assert!(!valid, "{uri}");
    }
}

#[test]
fn large_source_decodes_in_pages_and_can_stop_after_first() {
    let uri = format!("data:model/gltf-binary;base64,{}", "QUJD".repeat(20_000));
    let mut cursor = DataUrlCursor::new(&uri, 60_000, 16_384).unwrap();
    assert_eq!(cursor.next(&uri).unwrap().unwrap().len(), 16_384);
    drop(cursor);
    let mut cursor = DataUrlCursor::new(&uri, 60_000, 16_384).unwrap();
    let mut pages = 0;
    let mut bytes = 0;
    while let Some(page) = cursor.next(&uri).unwrap() { pages += 1; bytes += page.len(); assert!(page.len() <= 16_384); }
    assert_eq!((pages, bytes), (4, 60_000));
    assert!(DataUrlCursor::new(&uri, 59_999, 16_384).is_err());
}
