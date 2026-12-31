//! 🧪️ Failed page allocations retain both original copy and capacity receipts.
use super::allocation_failure;

#[test]
fn allocation_failure_preserves_the_shared_receipt_vectors() {
    for row in include_str!("../🧫️fixtures/🧾️receipt/🔣️.tsv").lines().filter(|line| !line.starts_with('#') && !line.is_empty()) {
        let fields: Vec<usize> = row.split('\t').map(|value| value.parse().unwrap()).collect();
        let progress = allocation_failure(fields[0], fields[1]);
        assert_eq!((progress.copied_items, progress.copied_bytes, progress.retained_capacity_bytes, progress.released_bytes), (fields[2], fields[0], fields[1], 0));
    }
}
