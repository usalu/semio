//! 🌳️ Reads of a child share one root and release it once.

use super::*;
/// 👁️ LAW: a child view that merely aliases a root another live holder keeps retires by returning its alias in bounded turns; only the last owner pays the deep release, and the live holder keeps its root.
#[test]
fn a_view_aliasing_a_live_root_retires_by_dropping_its_alias_in_bounded_turns(){
 let root=std::sync::Arc::new(ChildContentRoot::default());
 let live=ChildContentView{root:Some(root.clone())};
 let mut retirement=ChildContentReadRetirement::new(ChildContentView{root:Some(root.clone())});
 assert_eq!(std::sync::Arc::strong_count(&root),3);
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:1<<20,maximum_depth:4};
 for _ in 0..8{if retirement.terminal_is_empty(){break}semio_framework_value_clone_source_testing::drive::drive(grant,1<<10,|effect|{let result=retirement.step(grant.maximum_copy_bytes,effect);semio_framework_value::RetirementPollExit::settle(effect,result)}).result.expect("bounded alias return");}
 assert!(retirement.terminal_is_empty());
 assert_eq!(std::sync::Arc::strong_count(&root),2);
 assert!(live.root.is_some());
}
