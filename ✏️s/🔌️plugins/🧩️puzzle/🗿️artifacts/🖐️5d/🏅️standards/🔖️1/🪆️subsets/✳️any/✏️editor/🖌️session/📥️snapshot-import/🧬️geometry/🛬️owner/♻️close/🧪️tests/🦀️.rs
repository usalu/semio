//! 🧪️ Decoder teardown selects owners in dependency order and keeps the original Source bound.

use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

#[test]
fn geometry_decoder_retirement_orders_recovery_receivers_and_aliases() {
    let list: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in list.as_array().unwrap() {
        let receiver = row["receiver"].as_object().map(|value| (value["pending"].as_bool().unwrap(), value["empty"].as_bool().unwrap()));
        assert_eq!(format!("{:?}", frontier(receiver, row["wire"].as_bool(), row["alias"].as_bool().unwrap())), row["next"].as_str().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn geometry_decoder_retirement_refuses_foreign_and_open_sources() {
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(941), Generation(1), grant, || Some(0), u64::MAX, 1_000_000);
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(941), Generation(1), grant, || Some(0), u64::MAX, 1_000_000);
    let mut owner = GeometryWireOwner::default();
    let binding = caller.refreshed_turn(grant, |cx| {
        let binding = OriginalSourceBinding::borrow(cx);
        assert!(owner.retire_media_decoder(cx, binding, 4096).is_err());
        Ok(binding)
    }).unwrap();
    owner.begin_close();
    foreign.refreshed_turn(grant, |cx| {
        assert!(owner.retire_media_decoder(cx, binding, 4096).is_err());
        Ok(())
    }).unwrap();
    caller.refreshed_turn(grant, |cx| {
        assert!(owner.retire_media_decoder(cx, binding, 4096)?);
        Ok(())
    }).unwrap();
    assert!(owner.terminal_is_empty());
    caller.retire(grant);
    foreign.retire(grant);
}
