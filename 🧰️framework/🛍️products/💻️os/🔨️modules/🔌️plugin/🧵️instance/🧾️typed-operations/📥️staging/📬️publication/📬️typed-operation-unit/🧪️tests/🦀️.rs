//! 🧪️ Empty ephemeral backing remains owned until its original release is paid.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};

#[test]
fn empty_download_lane_retires_its_original_backing_once() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    assert_eq!(fixture["denied"], "preserve");
    assert_eq!(fixture["paid"], "retire-once");
    let capacity = fixture["capacity"].as_u64().unwrap() as usize;
    let stock = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(10303), Generation(1), stock, || Some(0), u64::MAX, 100000);
    let mut value = Vec::<u8>::new();
    let binding = caller.turn(stock, |cx| {
        cx.original_source_parent()?;
        value = Vec::with_capacity(capacity);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: value.capacity(), ..Default::default() })?;
        cx.consume_fuel(1); Ok(semio_framework_job::OriginalSourceBinding::borrow(cx))
    }).unwrap();
    let pointer = value.as_ptr(); let actual = value.capacity();
    let denied = RetainedCloneGrant { maximum_release_bytes: 0, ..stock };
    assert!(!caller.turn(denied, |cx| Ok(retire_download_empty_vector(&mut value, binding, denied, cx).unwrap())).unwrap());
    assert_eq!((value.as_ptr(), value.capacity()), (pointer, actual));
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(10304), Generation(1), stock, || Some(0), u64::MAX, 100000);
    assert!(foreign.turn(stock, |cx| Ok(retire_download_empty_vector(&mut value, binding, stock, cx).is_err())).unwrap());
    foreign.retire(stock);
    assert!(caller.turn(stock, |cx| Ok(retire_download_empty_vector(&mut value, binding, stock, cx).unwrap())).unwrap());
    assert_eq!(value.capacity(), 0);
    assert_eq!(caller.receipt().released_bytes, actual);
    assert!(caller.turn(stock, |cx| Ok(retire_download_empty_vector(&mut value, binding, stock, cx).unwrap())).unwrap());
    let mut zero_sized = Vec::<()>::new();
    assert!(caller.turn(stock, |cx| Ok(retire_download_empty_vector(&mut zero_sized, binding, stock, cx).unwrap())).unwrap());
    assert_eq!(caller.receipt().released_bytes, 0);
    caller.retire(stock);
}
