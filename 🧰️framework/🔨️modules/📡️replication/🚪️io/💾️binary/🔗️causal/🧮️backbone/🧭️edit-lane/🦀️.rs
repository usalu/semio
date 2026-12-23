//! 🧭️ Which way an encoded edit leaves; twin of `🟦️.ts`. Size alone decides.

/// 📦️ Largest edit that travels as one batch.
pub const EDIT_BATCH_MAXIMUM_BYTES: usize = 262_144;
/// 🧩️ Bytes of every atomic part but the last.
pub const EDIT_PART_BYTES: usize = 65_536;
/// 🧱️ Largest atomic group.
pub const EDIT_GROUP_MAXIMUM_BYTES: usize = 8 * 1024 * 1024;

/// 🚦️ The lane of one edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditLane {
    Batch,
    Atomic { parts: usize },
    Refused,
}

/// 🧭️ The lane of an edit of `encoded_bytes` bytes; an empty edit has none.
pub fn edit_lane(encoded_bytes: usize) -> Option<EditLane> {
    match encoded_bytes {
        0 => None,
        1..=EDIT_BATCH_MAXIMUM_BYTES => Some(EditLane::Batch),
        _ if encoded_bytes <= EDIT_GROUP_MAXIMUM_BYTES => Some(EditLane::Atomic { parts: encoded_bytes.div_ceil(EDIT_PART_BYTES) }),
        _ => Some(EditLane::Refused),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lanes_match_the_shared_fixture() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let (lane, parts) = match edit_lane(row["bytes"].as_u64().unwrap() as usize).unwrap() {
                EditLane::Batch => ("batch", 1),
                EditLane::Atomic { parts } => ("atomic", parts),
                EditLane::Refused => ("refused", 0),
            };
            assert_eq!((lane, parts as u64), (row["lane"].as_str().unwrap(), row["parts"].as_u64().unwrap()));
        }
    }
}
