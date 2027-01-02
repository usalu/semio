//! 🧪️ Genuine arena issuance rejects stale leases and foreign original dispatches.
use super::*;
use super::super::super::testkit::{allocate_mesh, mesh_test_attempt};
use semio_framework_value::{RetainedCloneGrant, retained_clone::{OriginalSourceTurnIssuer, OriginalWork, OriginalWorkAuthority, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkRecipient, OriginalWorkSink}};

struct Work(OriginalSourceTurnIdentity);
impl OriginalWorkRecipient for Work {
 type Context<'turn, 'source> = ();
 fn validate_context<'turn, 'source>(&self, _: &()) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
 fn source_turn<'turn, 'source>(&self, _: &()) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { Some(self.0) }
 fn admits<'reply, 'turn, 'source>(&mut self, _: &mut (), quote: OriginalWorkQuote<'reply>, _: u64, _: u64) -> OriginalWorkQuoteComplete<'reply> where 'source: 'turn { quote.complete(Ok(true)) }
 fn settle_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
 fn recover_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.pending() }
}
fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }
fn turn<R>(identity: OriginalSourceTurnIdentity, grant: RetainedCloneGrant, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R {
 let mut authority = OriginalWorkAuthority::new(Work(identity));
 authority.with_loan(&mut (), |loan| { let mut loan = loan.reborrow(); let mut work = OriginalWork::empty(); work.recipient = Some(&mut loan);
  let (mut action, mut receipt, mut proof, mut actual) = (None, None, None, None); assert_eq!(work.prepare_for_action(128, &mut action).unwrap(), Some(true)); work.issue_performed_for_action(action, &mut receipt).unwrap();
  let value = { let mut effect = RetainedAllocationEffect::new(grant, 128, &mut actual, receipt.as_mut().unwrap()); f(&mut effect) };
  let observed = OriginalWorkSink::observed_work(receipt.as_ref().unwrap()); work.claim_performed_for_action(action, &mut receipt).unwrap();
  if observed == 0 { work.cancel_for_action(&mut action).unwrap(); } else { let mut partial = None; assert!(work.settle_partial_for_action_into(action, &mut partial).unwrap()); assert_eq!(partial.take().unwrap().total(), observed); assert!(work.commit_for_action(observed, action, &mut proof).unwrap()); work.finish_for_action(&mut proof, &mut action).unwrap(); } value
 }).unwrap()
}
fn sealed(token: Mesh3dWriteToken) -> Mesh3dLease {
 while !allocate_mesh(token).unwrap() {}
 for point in [[0.,0.,0.],[2.,0.,0.],[0.,3.,0.]] { mesh_test_attempt(|| mesh3d_write_vec3(token, Mesh3dField::Positions, point)).unwrap(); }
 for _ in 0..3 { mesh_test_attempt(|| mesh3d_write_vec3(token, Mesh3dField::Normals, [0.,0.,1.])).unwrap(); }
 for index in 0..3 { mesh_test_attempt(|| mesh3d_write_u32(token, Mesh3dField::Indices, index)).unwrap(); }
 mesh_test_attempt(|| mesh3d_seal(token)).unwrap()
}
#[test]
fn real_arena_epoch_and_source_fence_reject_stale_claims() {
 let turns = OriginalSourceTurnIssuer::new(); let first = turns.issue().unwrap(); let successor = turns.issue().unwrap(); let id = first.identity();
 let mut old_token = None; let mut old = None;
 assert!(turn(id, RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant() }, |effect| Mesh3dIssuedResourceIdentity::begin(9, 1, 7, Mesh3dSchema::triangle_mesh(3, 3), &mut old_token, &mut old, effect)).unwrap().is_none()); assert!(old_token.is_none() && old.is_none());
 for _ in 0..10_000 { if old.is_some() { break; } turn(id, grant(), |effect| Mesh3dIssuedResourceIdentity::begin(9, 1, 7, Mesh3dSchema::triangle_mesh(3, 3), &mut old_token, &mut old, effect).unwrap()); } let old_token = old_token.unwrap(); let mut old = old.unwrap();
 mesh_test_attempt(|| mesh3d_abort(old_token)).unwrap(); for _ in 0..100_000 { if mesh_test_attempt(|| mesh3d_abort_step(old_token, grant())).unwrap().complete { break; } }
 let mut new_token = None; let mut next = None;
 for _ in 0..10_000 { if next.is_some() { break; } turn(id, grant(), |effect| Mesh3dIssuedResourceIdentity::begin(9, 1, 7, Mesh3dSchema::triangle_mesh(3, 3), &mut new_token, &mut next, effect).unwrap()); } let new_token = new_token.unwrap(); let mut next = next.unwrap();
 assert!(next.identity().cache_epoch > old.identity().cache_epoch); let mut lease = Some(sealed(new_token)); let mut owner = None;
 assert!(turn(id, grant(), |effect| old.claim(&mut lease, &mut owner, effect)).is_err()); assert!(lease.is_some() && owner.is_none());
 assert!(turn(successor.identity(), grant(), |effect| next.claim(&mut lease, &mut owner, effect)).is_err());
 assert!(turn(id, RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() }, |effect| next.claim(&mut lease, &mut owner, effect)).unwrap().is_none()); assert!(lease.is_some() && owner.is_none());
 for _ in 0..10_000 { if owner.is_some() { break; } turn(id, grant(), |effect| next.claim(&mut lease, &mut owner, effect).unwrap()); } assert!(lease.is_none() && owner.is_some());
 turn(id, grant(), |effect| old.close(effect).unwrap()); turn(id, grant(), |effect| next.close(effect).unwrap()); drop(old); drop(next);
 let mut owner = owner.unwrap(); for _ in 0..100_000 { if owner.terminal_is_empty() { break; } match owner.close_step(grant()) { Ok(_) | Err(Mesh3dFault::Busy) => {}, Err(error) => panic!("{error:?}") } } assert!(owner.terminal_is_empty());
}

#[test]
fn issued_arena_retires_each_live_phase_without_losing_source() {
 let turns = OriginalSourceTurnIssuer::new(); let first = turns.issue().unwrap(); let foreign = turns.issue().unwrap(); let source = first.identity();
 for phase in 0..3 {
  let mut token = None; let mut issuer = None;
  for _ in 0..10_000 { if issuer.is_some() { break; } turn(source, grant(), |effect| Mesh3dIssuedResourceIdentity::begin(9, 1, 7, Mesh3dSchema::triangle_mesh(3, 3), &mut token, &mut issuer, effect).unwrap()); }
  let token = token.unwrap(); let mut issuer = issuer.unwrap();
  assert!(turn(foreign.identity(), grant(), |effect| issuer.close(effect)).is_err());
  if phase == 0 {
   mesh_test_attempt(|| mesh3d_abort(token)).unwrap();
   let denied = mesh_test_attempt(|| mesh3d_abort_step(token, RetainedCloneGrant { maximum_items: 0, ..grant() })).unwrap(); assert!(!denied.complete);
   let mut done = false; for _ in 0..100_000 { if mesh_test_attempt(|| mesh3d_abort_step(token, grant())).unwrap().complete { done = true; break; } } assert!(done);
  } else {
   let mut lease = Some(sealed(token));
   if phase == 1 {
    let lease = lease.take().unwrap(); mesh_test_attempt(|| mesh3d_begin_close(lease)).unwrap();
    let denied = mesh_test_attempt(|| mesh3d_close_step(lease, RetainedCloneGrant { maximum_items: 0, ..grant() })).unwrap(); assert!(!denied.complete);
    let mut done = false; for _ in 0..100_000 { if mesh_test_attempt(|| mesh3d_close_step(lease, grant())).unwrap().complete { done = true; break; } } assert!(done);
   } else {
    let mut owner = None; for _ in 0..10_000 { if owner.is_some() { break; } turn(source, grant(), |effect| issuer.claim(&mut lease, &mut owner, effect).unwrap()); }
    let mut owner = owner.unwrap(); let denied = mesh_test_attempt(|| owner.close_step(RetainedCloneGrant { maximum_items: 0, ..grant() })).unwrap(); assert!(!denied.complete);
    for _ in 0..100_000 { if owner.terminal_is_empty() { break; } mesh_test_attempt(|| owner.close_step(grant())).unwrap(); } assert!(owner.terminal_is_empty());
   }
  }
  turn(source, grant(), |effect| issuer.close(effect).unwrap()); assert!(issuer.terminal_is_empty());
 }
}
