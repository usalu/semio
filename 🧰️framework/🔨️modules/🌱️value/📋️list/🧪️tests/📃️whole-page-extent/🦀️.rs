use super::*;

/// 📃️ An open stream edit funded to one item refuses the second push, while whole-page funding admits every streamed push; the cases are language-neutral.
#[test]
fn whole_page_extent_lets_an_open_list_keep_growing_page_by_page() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📃️whole-page-extent.json")).unwrap();
    let page = fixture["pageItems"].as_u64().unwrap() as usize;
    let pushes = fixture["streamedPushes"].as_u64().unwrap() as usize;
    assert_eq!(fixture["maximum"].as_u64().unwrap(), 64);
    let list = PagedList::<u64, 64>::with_page_items(page);
    for case in fixture["extents"].as_array().unwrap() {
        let extent = case["extent"].as_u64().unwrap() as usize;
        let expected = case["expected"].as_u64().unwrap() as usize;
        assert_eq!(list.whole_page_extent(extent), expected, "extent {extent}");
        assert_eq!(expected, extent.div_ceil(page).saturating_mul(page).min(64), "extent {extent} against the independent formula");
    }
    let mut exact = PagedList::<u64, 64>::with_page_items(page);
    while !exact.has_reserved_slot() { assert!(exact.reserve_exact_capacity_one_cold(1, usize::MAX).unwrap().progressed); }
    assert!(exact.push_reserved(0).is_ok());
    assert_eq!(exact.capacity(), 1);
    assert!(exact.next_capacity_allocation_bytes(2).is_err(), "an exactly funded partial final page cannot extend");
    let mut whole = PagedList::<u64, 64>::with_page_items(page);
    let funded = whole.whole_page_extent(1);
    while !whole.has_reserved_slot() { assert!(whole.reserve_exact_capacity_one_cold(funded, usize::MAX).unwrap().progressed); }
    for value in 0..pushes {
        assert!(whole.push_reserved(value as u64).is_ok(), "streamed push {value}");
        assert_eq!(whole.next_capacity_allocation_bytes(value + 1).unwrap(), None);
    }
    assert_eq!(whole.len(), pushes);
    assert_eq!(whole.capacity(), funded);
}
