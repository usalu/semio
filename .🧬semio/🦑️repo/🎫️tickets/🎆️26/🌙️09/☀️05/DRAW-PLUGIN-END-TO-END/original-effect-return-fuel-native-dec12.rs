//! 🧪 Verifies the actual bound Source limits an original effect's Work loan.
use semio_framework_job_context::{Generation, OperationId, OriginalTurnFailure, RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
fn now() -> Option<u64> { Some(0) }
fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 64 } }
#[test]
fn actual_bound_return_stock_limits_the_effect_loan_and_retires() {
 let grant=stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(930177),Generation(1),grant,now,u64::MAX,65536);
 caller.renew_each_turn(65536,1 << 24);
 let mut decoder=caller.receipted_decoder(grant);
 caller.fixture_succeed_return_stock(grant,17).unwrap();
 caller.bare_turn(grant,|cx|{
  assert!(cx.return_budget_ref().is_some_and(|budget|budget.get().is_bound()));
  let visible=cx.fuel_remaining();assert_eq!(visible,17);
  let before=cx.retained_progress();
  let (available,work)=cx.with_original_effect(grant,|_,effect|effect.remaining_work_units())?.expect("effect admitted");
  assert_eq!(available?,visible);assert_eq!(work,0);assert_eq!(cx.retained_progress(),before);
  Ok::<_,OriginalTurnFailure>(())
 }).unwrap();
 caller.fixture_succeed_return_stock(grant,256).unwrap();
 caller.bare_turn(grant,|cx|{
  assert_eq!(cx.fuel_remaining(),256);
  let (admitted,work)=cx.with_original_effect(grant,|_,effect|effect.performed(256))?.expect("effect admitted");
  assert!(admitted?);assert_eq!(work,256);
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})?;
  cx.consume_work(work);assert_eq!(cx.fuel_remaining(),0);
  Ok::<_,OriginalTurnFailure>(())
 }).unwrap();
 caller.fixture_succeed_return_stock(grant,65536).unwrap();
 caller.close_decoder(&mut decoder,grant);caller.retire_exact();
}
