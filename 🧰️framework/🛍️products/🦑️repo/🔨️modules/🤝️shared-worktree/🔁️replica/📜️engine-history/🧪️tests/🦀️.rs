use super::{stored_shas, HashSet, Value, fs};

#[test]
fn stored_hashes_skip_an_unreadable_segment_and_ignore_invalid_events() {
    let fixture: Value = serde_json::from_str(include_str!("hashes.json")).unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let store = std::env::temp_dir().join(format!("replica-hashes-{}-{now}", std::process::id()));
    assert!(stored_shas(&store).is_empty());
    for segment in fixture["segments"].as_array().unwrap() {
        let directory = store.join("v1").join("origins").join(segment["origin"].as_str().unwrap()).join("segments");
        fs::create_dir_all(&directory).unwrap();
        let mut bytes = Vec::new();
        for row in segment["lines"].as_array().unwrap() {
            if let Some(raw) = row.as_str() {
                bytes.extend_from_slice(raw.as_bytes());
            } else {
                bytes.extend(serde_json::to_vec(row).unwrap());
            }
            bytes.push(b'\n');
        }
        if let Some(invalid) = segment["invalidSuffix"].as_u64() {
            bytes.push(u8::try_from(invalid).unwrap());
        }
        fs::write(directory.join(segment["name"].as_str().unwrap()), bytes).unwrap();
    }
    let got = stored_shas(&store);
    fs::remove_dir_all(&store).unwrap();
    let expected: HashSet<String> = serde_json::from_value(fixture["expected"].clone()).unwrap();
    assert_eq!(got, expected);
}
