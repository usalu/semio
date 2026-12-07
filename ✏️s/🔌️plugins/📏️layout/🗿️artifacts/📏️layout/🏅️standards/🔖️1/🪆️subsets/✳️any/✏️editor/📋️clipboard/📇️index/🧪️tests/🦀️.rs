use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step, default_now_us};
use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};

const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

#[test]
fn paged_original_slots_preserve_fixture_order_and_retire() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut list = ClipboardIndex::<1024>::new(fixture["pageItems"].as_u64().unwrap() as usize);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(731), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
    let mut denied = Some(99);
    let no_capacity = RetainedCloneGrant { maximum_capacity_bytes: 0, ..GRANT };
    assert!(!caller.turn(no_capacity, |cx| list.append(&mut denied, cx)).unwrap());
    assert_eq!(denied, Some(99));
    assert!(list.is_empty());
    for value in fixture["input"].as_array().unwrap() {
        let mut donor = Some(value.as_u64().unwrap() as usize);
        for _ in 0..128 {
            if caller.turn(GRANT, |cx| list.append(&mut donor, cx)).unwrap() { break; }
        }
        assert!(donor.is_none());
    }
    for pair in fixture["swaps"].as_array().unwrap() {
        let left = pair[0].as_u64().unwrap() as usize;
        let right = pair[1].as_u64().unwrap() as usize;
        for _ in 0..128 {
            if caller.turn(GRANT, |cx| list.swap(left, right, cx)).unwrap() { break; }
        }
    }
    for (index, expected) in fixture["expected"].as_array().unwrap().iter().enumerate() {
        let mut actual = None;
        for _ in 0..128 {
            if caller.turn(GRANT, |cx| list.read(index, &mut actual, cx)).unwrap() { break; }
        }
        assert_eq!(actual, Some(expected.as_u64().unwrap() as usize));
    }
    let mut owner = ControlledRetirement::new(list).unwrap_or_else(|_| panic!("Clipboard index retirement"));
    for _ in 0..4096 {
        if owner.terminal_is_empty() { break; }
        caller.retirement_turn(GRANT, |cx| { let demand = owner.selected_demand(4096)?; close_original_effect_step(cx, demand, |effect| owner.step(4096, effect))?; Ok(()) }).unwrap();
    }
    assert!(owner.terminal_is_empty());
    caller.retire(STOCK);
}
