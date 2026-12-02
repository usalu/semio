//! ♻️ Retiring a sealed persistent list costs items per page, never per element.
use super::tests::{wallet,list};
use super::*;
use crate::retirement::controlled::ControlledRetirement;
fn retire<T:RetireOwned>(value:T,trace:bool)->(usize,usize){
 let mut owner=ControlledRetirement::new(value).map_err(|(error,_)|error).unwrap();let mut steps=0;let mut items=0;
 while !owner.terminal_is_empty(){
  let copy=owner.next_copy_byte_demand().unwrap();let release=owner.next_release_byte_demand().unwrap();let capacity=owner.next_capacity_byte_demand(copy.max(4096)).unwrap();let depth=owner.next_depth_demand().unwrap();
  let grant=wallet::cap(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy.max(4096),maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:depth});
  let step=wallet::controlled(&mut owner,grant).result.unwrap();
  if trace{println!("step {steps}: copy={copy} cap={capacity} rel={release} depth={depth} -> {:?}",step.progress());}
  items+=step.progress().copied_items;steps+=1;assert!(steps<1_000_000);
 }
 (steps,items)
}
/// 🌳️ LAW: a sealed persistent list of 545 rows retires in a bounded number of items proportional to its pages (35 leaves, 3 branches, 1 root; 3 items per page plus a fixed root frame), where the per-row ladder cost 6693 items.
#[test]
fn a_sealed_persistent_list_retires_in_items_proportional_to_its_pages(){
 for(count,bound)in [(545usize,3*39+20),(40,3*4+20)]{
  let _bank=wallet::case(count);
  let(steps,items)=retire(list(count),false);
  assert_eq!(steps,items);
  assert!(items<=bound,"{count} rows retired in {items} items, bound {bound}");
 }
}
