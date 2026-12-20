//! 🧪️ Provenance digest and cancellation laws.

use super::{untrusted_content_sha256, untrusted_content_sha256_cancellable};

#[test]
fn provenance_hash_keeps_concatenated_bytes_and_observes_cancellation() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows {
        let parts: Vec<_> = row["parts"].as_array().unwrap().iter()
            .map(|part| part[0].as_str().unwrap().repeat(part[1].as_u64().unwrap() as usize))
            .collect();
        let parts: Vec<_> = parts.iter().map(|part| part.as_bytes()).collect();
        let wanted = row["sha256"].as_str().unwrap();
        assert_eq!(untrusted_content_sha256(&parts), wanted);
        assert_eq!(untrusted_content_sha256_cancellable(&parts, || false).as_deref(), Some(wanted));
        let cancel_at = row["cancelAt"].as_u64().unwrap();
        let mut checkpoints = 0;
        assert!(untrusted_content_sha256_cancellable(&parts, || {
            checkpoints += 1;
            checkpoints == cancel_at
        }).is_none());
        assert_eq!(checkpoints, cancel_at);
    }
}
