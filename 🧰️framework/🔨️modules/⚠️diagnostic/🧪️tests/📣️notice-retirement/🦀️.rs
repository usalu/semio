//! 📣️ A retained notice gives back every byte it holds, under exactly the grants its retirement quotes.
use crate::notice::Notice;
use super::fault_wire_cursor_tests::controlled_step;
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
use semio_framework_value::{retained_clone::RetainedCloneGrant,retirement::controlled::ControlledRetirement};

#[test]
fn a_notice_closes_to_zero_heap(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 for row in law["notices"].as_array().unwrap(){
  let text=|key:&str|row[key].as_str().unwrap();
  let params:Vec<(&str,String)>=row["params"].as_array().unwrap().iter().map(|pair|(pair[0].as_str().unwrap(),pair[1].as_str().unwrap().to_owned())).collect();
  let(notice,born)=observe(||Notice::new(text("code"),&params,text("en"),text("de")));
  let held=born.requested_bytes-born.released_bytes;
  let(mut closing,heap)=observe(||ControlledRetirement::retain(notice));
  assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
  let(mut requested,mut released)=(0,0);
  for _ in 0..4096{
   if closing.terminal_is_empty(){break;}
   let demand=closing.next_demand(8192).unwrap();
   let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
   let((),heap)=observe(||{controlled_step(&mut closing,8192,grant).unwrap();});
   requested+=heap.requested_bytes;
   released+=heap.released_bytes;
  }
  assert!(closing.terminal_is_empty());
  assert_eq!(released-requested,held,"{}",text("code"));
  let((),heap)=observe(||drop(closing));
  assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 }
}
