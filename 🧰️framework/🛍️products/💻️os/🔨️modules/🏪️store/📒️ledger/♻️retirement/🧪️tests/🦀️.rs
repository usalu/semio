//! ❄️ Cold operation rows retire in one item each, without birthing a cursor, and release exactly their heap.
use super::*;
use semio_framework_value::OwnedValueRetirementFactory;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_framework_value_clone_source_testing::drive as poll_drive;
use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;

fn drain(rows: Vec<String>) -> (usize, usize, usize) {
    let factory: Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<String>> = Arc::new(OwnedValueRetirementFactory::<String>::default());
    let (mut owner, _) = observe(|| ArtifactStoreOperationRowsRetirement::new(rows, factory));
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    poll_drive::warm();
    let (mut items, mut born, mut released) = (0usize, 0usize, 0usize);
    while !owner.terminal_is_empty() {
        let (outcome, heap) = observe(|| poll_drive::drive(grant, 1 << 16, |effect| owner.close_step(grant.maximum_copy_bytes, effect)));
        let progress = outcome.result.unwrap().progress();
        assert!(progress.fits(grant));
        assert_eq!(heap, (progress.retained_capacity_bytes, progress.released_bytes));
        items += progress.copied_items;
        born += heap.0;
        released += heap.1;
        assert!(items < 4096);
    }
    (items, born, released)
}

#[test]
fn cold_operation_rows_retire_one_item_each_without_a_cursor_and_release_their_exact_heap() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/❄️cold-operation-rows.json")).unwrap();
    let rows = law["rows"].as_array().unwrap().iter().map(|row| { let mut text = String::with_capacity(row.as_str().unwrap().len() + 3); text.push_str(row.as_str().unwrap()); text }).collect::<Vec<_>>();
    let heap = rows.iter().map(String::capacity).sum::<usize>() + rows.capacity() * size_of::<String>();
    let count = rows.len();
    let (empty_items, empty_born, empty_released) = drain(Vec::new());
    let (items, born, released) = drain(rows);
    assert_eq!(items - empty_items, count * law["itemsPerRow"].as_u64().unwrap() as usize + law["backingReleaseItems"].as_u64().unwrap() as usize);
    assert_eq!(born - empty_born, count * law["bornBytesPerRow"].as_u64().unwrap() as usize);
    assert_eq!(released - empty_released, heap);
}
