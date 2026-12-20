//! 🫗️ A decoder scope that keeps its unspent items held cannot starve the turns that must close it: the stalled gate frees them.
use super::{caller,stock,testkit};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};

#[test]
fn an_idle_scope_holding_the_last_source_items_is_freed_by_the_stalled_gate(){
 let mut caller=caller();caller.birth_returns(stock());let mut decoder=caller.admitted_decoder();
 let wide=RetainedCloneGrant{maximum_items:100000,..stock()};
 let mut done=false;
 for _ in 0..64{if done{break}caller.turn_with_decoder(wide,&mut decoder,|cx|{
  if !cx.original_receiving_scope_held()&&!cx.admit_original_receiving_scope()?{return Ok(())}
  let snapshot=testkit::return_budget_snapshot(cx);assert!(snapshot.held_items>1000,"the resident scope holds its unspent share of the Source stock: {}",snapshot.held_items);
  let items=snapshot.raw_remaining()?.0.maximum_items-snapshot.held_items;cx.consume_retained(RetainedCloneProgress{copied_items:items,..Default::default()})?;
  assert_eq!(cx.retained_grant().maximum_items,0,"the Source stock left after its held scope is spent: {}",cx.retained_axes_text());assert!(cx.retained_axes_text().contains("source_stock=0/"));
  cx.relieve_original_stock()?;let snapshot=testkit::return_budget_snapshot(cx);
  assert_eq!(snapshot.held_items,0,"the idle scope returns its unspent items: {}",cx.retained_axes_text());assert!(snapshot.raw_remaining()?.0.maximum_items>0);
  cx.relieve_original_stock()?;
  done=true;Ok(())
 }).unwrap();}
 assert!(done);super::close(caller,decoder);
}

/// 🪙️ A held scope keeps its existing stock when admission is requested again.
#[test]
fn held_receiving_scope_does_not_claim_stock_twice(){
 let mut caller=caller();caller.birth_returns(stock());let mut decoder=caller.admitted_decoder();
 let wide=RetainedCloneGrant{maximum_items:100000,..stock()};
 let mut done=false;
 for _ in 0..64{if done{break}caller.turn_with_decoder(wide,&mut decoder,|cx|{
  if !cx.original_receiving_scope_held()&&!cx.admit_original_receiving_scope()?{return Ok(())}
  let serial=cx.original_receiving_scope_serial().unwrap();
  let held=testkit::return_budget_snapshot(cx).held_items;
  assert!(held>0);
  assert!(!cx.admit_original_receiving_scope()?);
  assert_eq!(cx.original_receiving_scope_serial(),Some(serial));
  assert_eq!(testkit::return_budget_snapshot(cx).held_items,held);
  done=true;Ok(())
 }).unwrap();}
 assert!(done);super::close(caller,decoder);
}
