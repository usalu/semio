use super::*;

#[test]
fn rust_limits_match_segmented_download_contract() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let contract = &fixture["contract"];
    assert_eq!(contract["chunkBytes"].as_u64(), Some(SEGMENTED_DOWNLOAD_CHUNK_BYTES as u64));
    assert_eq!(contract["maximumTotalBytes"].as_u64(), Some(SEGMENTED_DOWNLOAD_MAXIMUM_TOTAL_BYTES as u64));
    assert_eq!(
        contract["maximumOutstandingChunks"].as_u64().unwrap() * SEGMENTED_DOWNLOAD_CHUNK_BYTES as u64,
        SEGMENTED_DOWNLOAD_MAXIMUM_TOTAL_BYTES as u64,
    );
}
