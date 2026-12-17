use super::{decode, require_placement, DirectoryAttachmentError, Placement, FORMAT_CAPABILITIES, FORMAT_VALID, REPLY_BYTES};

#[test]
fn requires_an_exact_reply_and_a_valid_case_capability_bit() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let word = |key: &str| u32::try_from(row[key].as_u64().unwrap()).unwrap().to_ne_bytes();
        let mut reply = [0; REPLY_BYTES];
        reply[..4].copy_from_slice(&word("declaredBytes"));
        reply[FORMAT_CAPABILITIES..FORMAT_CAPABILITIES + 4].copy_from_slice(&word("format"));
        reply[FORMAT_VALID..FORMAT_VALID + 4].copy_from_slice(&word("valid"));
        let result = match decode(&reply[..row["replyBytes"].as_u64().unwrap() as usize]) {
            Ok(true) => "sensitive",
            Ok(false) => "insensitive",
            Err(DirectoryAttachmentError::Unsupported) => "unsupported",
            Err(DirectoryAttachmentError::Invalid) => "invalid",
            Err(other) => panic!("unexpected case reply {other:?}"),
        };
        assert_eq!(Some(result), row["result"].as_str(), "{}", row["id"]);
    }
}

#[test]
fn verifies_the_held_target_is_below_its_exact_distinct_apfs_mount() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("placement.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let value = |key: &str| row[key].as_u64().unwrap();
        let placement = Placement {
            directory: (value("selectedDevice"), value("selectedInode")),
            mounted: (value("mountedDevice"), value("mountedInode")),
            parent: (value("parentDevice"), 9),
        };
        let result = match require_placement(row["apfs"].as_bool().unwrap(), value("targetDevice"), placement) {
            Ok(actual) => { assert_eq!(actual, placement); "accepted" }
            Err(DirectoryAttachmentError::Changed) => "changed",
            Err(DirectoryAttachmentError::Unsupported) => "unsupported",
            Err(other) => panic!("unexpected placement result {other:?}"),
        };
        assert_eq!(Some(result), row["expected"].as_str(), "{}", row["id"]);
    }
}
