//! 🧪️ An unused original wire closes before work without surrendering bytes on refusal.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};

#[test]
fn unused_original_wire_is_retired_before_work_only_when_paid() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️unused-original-wire.json")).unwrap();
    let bytes = fixture["input"].as_str().unwrap().as_bytes();
    let stock = semio_framework_value::RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(10303), Generation(1), stock, || Some(0), u64::MAX, 100000);
    let mut wire = None;
    caller.turn(stock, |cx| {
        let (mut original, progress) = semio_framework::action_bus::RetainedToolWireInput::admit_original(bytes.len(), bytes.len(), cx.retained_grant())?.unwrap();
        original.admit_page(semio_framework::action_bus::ToolWirePage::try_copy_from(bytes).unwrap()).map_err(|_| ValueError::invariant("wire fixture"))?;
        original.seal().map_err(|_| ValueError::invariant("wire fixture seal"))?;
        cx.consume_retained(progress)?; cx.consume_fuel(1); wire = Some(original); Ok(())
    }).unwrap();
    let pointer = wire.as_ref().unwrap().page(0).unwrap().as_ptr();
    let released = wire.as_ref().unwrap().next_close_release_byte_demand().unwrap();
    assert!(released > 0);
    let denied = semio_framework_value::RetainedCloneGrant { maximum_release_bytes: 0, ..stock };
    assert!(!caller.turn(denied, |cx| retire_unused_original_wire(&mut wire, cx)).unwrap());
    assert_eq!(wire.as_ref().unwrap().page(0).unwrap().as_ptr(), pointer);
    assert_eq!(fixture["denied"], "preserve");
    assert!(!caller.turn(stock, |cx| retire_unused_original_wire(&mut wire, cx)).unwrap());
    assert_eq!(caller.receipt().released_bytes, released);
    assert!(wire.as_ref().unwrap().terminal_is_empty());
    assert!(!caller.turn(stock, |cx| retire_unused_original_wire(&mut wire, cx)).unwrap());
    assert!(wire.is_none());
    assert!(caller.turn(stock, |cx| retire_unused_original_wire(&mut wire, cx)).unwrap());
    assert_eq!(fixture["paid"], "retire-once"); caller.retire(stock);
}
