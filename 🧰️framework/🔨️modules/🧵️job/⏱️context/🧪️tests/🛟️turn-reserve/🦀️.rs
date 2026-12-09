//! 🛟️ A turn reserve hands a later phase its funded floor of items and release bytes and its own payload page grant however much the earlier phases take, and an idle turn keeps everything for its earlier phases. See `🔣️.json`.
use semio_framework_job::{JobPayloadStep,OriginalJobFixtureCaller,OperationId,Generation,OriginalTurnFailure,TurnFloor};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
use serde_json::Value;

fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:100000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128}}

#[test]
fn a_reserve_keeps_a_later_phase_funded_in_items_release_bytes_and_its_payload_page_grant(){
 let law:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let n=|value:&Value,key:&str|value[key].as_u64().unwrap() as usize;
 let turn=RetainedCloneGrant{maximum_items:n(&law,"turn_items"),maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:n(&law,"turn_release"),maximum_depth:128};
 for case in law["cases"].as_array().unwrap(){
  let name=case["name"].as_str().unwrap();
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(7612),Generation(3),stock(),||Some(0),u64::MAX,1000000);
  caller.turn(turn,|cx|{
   let reserve=cx.reserve_turn_floor(TurnFloor{items:n(case,"reserve"),release_bytes:n(case,"reserve_release")});
   let spent=n(case,"earlier_items").min(cx.retained_grant().maximum_items);let released=n(case,"earlier_release").min(cx.retained_grant().maximum_release_bytes);
   cx.consume_retained(RetainedCloneProgress{copied_items:spent,released_bytes:released,..Default::default()})?;
   if case["earlier_takes_page"].as_bool().unwrap(){cx.grant_payload_page()}
   assert_eq!((spent,released),(n(case,"earlier_spent"),n(case,"earlier_release_spent")),"{name}");
   cx.release_turn_reserve(reserve);
   assert_eq!((cx.retained_grant().maximum_items,cx.retained_grant().maximum_release_bytes),(n(case,"later_items"),n(case,"later_release")),"{name}");
   assert_eq!(!cx.payload_page_granted(),case["later_page_free"].as_bool().unwrap(),"{name}");
   Ok::<_,OriginalTurnFailure>(())
  }).unwrap();
  caller.retire(turn);
 }
}
