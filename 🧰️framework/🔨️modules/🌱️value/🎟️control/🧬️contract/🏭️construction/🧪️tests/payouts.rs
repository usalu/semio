//! 🧪️ Exercises original construction payout custody and retry.
use semio_framework_value_control_contract::*;
mod work;
use work::ConstructionTestWork;

fn test_completion_payout(loan:&mut OriginalConstructionLoan<'_>,work:&mut crate::OriginalWork<'_>,demand:RetirementDemand,interrupted:bool,operation:impl FnOnce(&OriginalConstructionLoan<'_>,&OriginalConstructionActionWitness<'_>,&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>)->(Option<OriginalConstructionAction>,Option<crate::OriginalWorkActionProof>,Option<crate::OriginalWorkActionIdentity>,OriginalConstructionAcceptStatus){
 let(mut payout,mut action,mut receipt,mut proof,mut actual)=(None,None,None,None,None);loan.begin(demand,&mut payout,&crate::OriginalWorkBorrow::new(work)).unwrap();loan.quote(payout.as_mut().unwrap()).unwrap();let grant=loan.recover_grant(payout.as_mut().unwrap()).unwrap().unwrap().unwrap();assert_eq!(work.prepare_for_action(1,&mut action).unwrap(),Some(true));work.issue_performed_for_action(action,&mut receipt).unwrap();let progress={let witness=loan.witness(payout.as_ref().unwrap()).unwrap();let mut effect=crate::RetainedAllocationEffect::new(grant,1,&mut actual,receipt.as_mut().unwrap());operation(loan,&witness,&mut effect).result.unwrap().unwrap()};work.claim_performed_for_action(action,&mut receipt).unwrap();let mut partial=None;assert!(work.settle_partial_for_action_into(action,&mut partial).unwrap());assert!(partial.as_ref().unwrap().source_refusal().is_none());drop(partial);assert!(work.commit_for_action(1,action,&mut proof).unwrap());let posted=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||loan.post(payout.as_mut().unwrap(),progress,None)));if interrupted{assert!(posted.is_err())}else{posted.unwrap().unwrap()}let status=loan.recover_accept(payout.as_mut().unwrap()).unwrap().unwrap();(payout,proof,action,status)
}
fn test_finish_completion_payout(loan:&mut OriginalConstructionLoan<'_>,work:&mut crate::OriginalWork<'_>,payout:&mut Option<OriginalConstructionAction>,proof:&mut Option<crate::OriginalWorkActionProof>,action:&mut Option<crate::OriginalWorkActionIdentity>){loan.finish_accepted(payout).unwrap();work.finish_for_action(proof,action).unwrap()}
fn test_retire_published_completion(loan:&mut OriginalConstructionLoan<'_>,work:&mut crate::OriginalWork<'_>,slot:&mut Option<OriginalConstructionCompletion>){
 let(mut payout,mut action,mut receipt,mut proof,mut actual)=(None,None,None,None,None);let demand=slot.as_ref().unwrap().release_demand();loan.begin(demand,&mut payout,&crate::OriginalWorkBorrow::new(work)).unwrap();loan.quote(payout.as_mut().unwrap()).unwrap();let grant=loan.recover_grant(payout.as_mut().unwrap()).unwrap().unwrap().unwrap();assert_eq!(work.prepare_for_action(1,&mut action).unwrap(),Some(true));work.issue_performed_for_action(action,&mut receipt).unwrap();let(progress,heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||{let mut effect=crate::RetainedAllocationEffect::new(grant,1,&mut actual,receipt.as_mut().unwrap());loan.retire_completion(slot,payout.as_ref().unwrap(),&mut effect).result.unwrap().unwrap()});assert_eq!(progress.released_bytes,demand.release_bytes);assert_eq!(heap,(0,demand.release_bytes));work.claim_performed_for_action(action,&mut receipt).unwrap();let mut partial=None;assert!(work.settle_partial_for_action_into(action,&mut partial).unwrap());assert!(partial.as_ref().unwrap().source_refusal().is_none());drop(partial);assert!(work.commit_for_action(1,action,&mut proof).unwrap());loan.post(payout.as_mut().unwrap(),progress,None).unwrap();assert_eq!(loan.recover_accept(payout.as_mut().unwrap()).unwrap(),Some(OriginalConstructionAcceptStatus::Accepted));test_finish_completion_payout(loan,work,&mut payout,&mut proof,&mut action);
}
fn test_handback_refusal(loan:&mut OriginalConstructionLoan<'_>,work:&mut crate::OriginalWork<'_>,slot:&mut Option<OriginalConstructionCompletion>,pointer:*const u8){
 let(mut payout,mut action,mut receipt,mut proof,mut output,mut actual)=(None,None,None,None,None,None);let demand=OriginalConstructionCompletion::refusal_handback_demand();loan.begin(demand,&mut payout,&crate::OriginalWorkBorrow::new(work)).unwrap();loan.quote(payout.as_mut().unwrap()).unwrap();let grant=loan.recover_grant(payout.as_mut().unwrap()).unwrap().unwrap().unwrap();assert_eq!(work.prepare_for_action(1,&mut action).unwrap(),Some(true));work.issue_performed_for_action(action,&mut receipt).unwrap();
 {let mut effect=crate::RetainedAllocationEffect::new(grant,0,&mut actual,receipt.as_mut().unwrap());let turn=loan.handback_refused_completion(slot,payout.as_ref().unwrap(),&mut output,&mut effect);assert!(turn.result.unwrap().is_none());assert_eq!(turn.work,0)}assert!(output.is_none());assert_eq!(slot.as_ref().unwrap().refusal().unwrap().message.as_ptr(),pointer);
 let(progress,heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||{let mut effect=crate::RetainedAllocationEffect::new(grant,1,&mut actual,receipt.as_mut().unwrap());loan.handback_refused_completion(slot,payout.as_ref().unwrap(),&mut output,&mut effect).result.unwrap().unwrap()});assert_eq!(progress.copied_bytes,demand.copy_bytes);assert_eq!(progress.released_bytes,0);assert_eq!(heap,(0,0));assert!(slot.is_none());assert_eq!(output.as_ref().unwrap().message.as_ptr(),pointer);work.claim_performed_for_action(action,&mut receipt).unwrap();let mut partial=None;assert!(work.settle_partial_for_action_into(action,&mut partial).unwrap());assert!(partial.as_ref().unwrap().source_refusal().is_none());drop(partial);assert!(work.commit_for_action(1,action,&mut proof).unwrap());loan.post(payout.as_mut().unwrap(),progress,None).unwrap();assert_eq!(loan.recover_accept(payout.as_mut().unwrap()).unwrap(),Some(OriginalConstructionAcceptStatus::Accepted));test_finish_completion_payout(loan,work,&mut payout,&mut proof,&mut action);drop(output);
}
#[test]
fn construction_completion_retains_original_and_interrupted_payout_refusals(){
 struct Producer{original:Option<ValueError>,payout:Option<ValueError>}
 impl OriginalConstructionRecipient for Producer{
  type Context<'a,'b>=() where 'b:'a;
  fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError> where 'b:'a{Ok(())}
  fn source_turn<'a,'b>(&self,_:&())->Option<crate::OriginalSourceTurnIdentity> where 'b:'a{None}
  fn grant<'r,'a,'b>(&mut self,_:&mut (),q:OriginalConstructionGrant<'r>)->OriginalConstructionGrantComplete<'r> where 'b:'a{q.complete(Ok(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:1,..Default::default()}))}
  fn accept<'r,'a,'b>(&mut self,_:&mut (),r:OriginalConstructionAccept<'r>)->OriginalConstructionAcceptComplete<'r> where 'b:'a{if let Some(error)=self.original.take(){r.complete(Err(error))}else if let Some(error)=self.payout.take(){let _recorded=r.complete(Err(error));panic!("original payout interrupted after recording refusal")}else{r.complete(Ok(()))}}
  fn submitted<'a,'b>(&self,_:&())->RetainedCloneProgress where 'b:'a{Default::default()}
 }
 let original_error=ValueError::new(ValueRefusalKind::Canceled,String::from("original actual refusal"));let original_pointer=original_error.message.as_ptr();let payout_error=ValueError::new(ValueRefusalKind::WorkLimit,String::from("independent payout refusal"));let payout_pointer=payout_error.message.as_ptr();let mut authority=OriginalConstructionAuthority::new(Producer{original:Some(original_error),payout:Some(payout_error)});let mut payer=crate::OriginalWorkAuthority::new(ConstructionTestWork);let(mut original,mut sealed,mut payout_failure,mut retried)=(None,None,None,None);
 payer.with_loan(&mut None,|work_loan|{let mut work_loan=work_loan.reborrow();let mut work=crate::OriginalWork::empty();work.recipient=Some(&mut work_loan);authority.with_loan(&mut (),|loan|{
  loan.begin(Default::default(),&mut original,&crate::OriginalWorkBorrow::new(&mut work)).unwrap();loan.quote(original.as_mut().unwrap()).unwrap();loan.recover_grant(original.as_mut().unwrap()).unwrap().unwrap().unwrap();loan.post(original.as_mut().unwrap(),Default::default(),None).unwrap();assert_eq!(loan.recover_accept(original.as_mut().unwrap()).unwrap(),Some(OriginalConstructionAcceptStatus::Refused));
  let(mut denied,mut denied_work,mut denied_receipt,mut denied_actual)=(None,None,None,None);let demand=OriginalConstructionCompletion::demand();loan.begin(demand,&mut denied,&crate::OriginalWorkBorrow::new(&mut work)).unwrap();loan.quote(denied.as_mut().unwrap()).unwrap();let grant=loan.recover_grant(denied.as_mut().unwrap()).unwrap().unwrap().unwrap();assert_eq!(work.prepare_for_action(1,&mut denied_work).unwrap(),Some(true));work.issue_performed_for_action(denied_work,&mut denied_receipt).unwrap();{let witness=loan.witness(denied.as_ref().unwrap()).unwrap();let mut effect=crate::RetainedAllocationEffect::new(grant,0,&mut denied_actual,denied_receipt.as_mut().unwrap());let turn=loan.stage_completion(&mut original,&mut sealed,&witness,&mut effect);assert!(turn.result.unwrap().is_none());assert_eq!(turn.work,0)}assert!(sealed.is_none());assert_eq!(original.as_ref().unwrap().recorded_accept_status(),Some(OriginalConstructionAcceptStatus::Refused));work.claim_performed_for_action(denied_work,&mut denied_receipt).unwrap();work.cancel_for_action(&mut denied_work).unwrap();loan.cancel(denied.as_mut().unwrap(),false,Default::default(),None).unwrap();loan.finish(&mut denied).unwrap();let(mut rejected,mut proof,mut action,status)=test_completion_payout(loan,&mut work,OriginalConstructionCompletion::demand(),true,|loan,witness,effect|loan.stage_completion(&mut original,&mut sealed,witness,effect));assert_eq!(status,OriginalConstructionAcceptStatus::Refused);assert!(!loan.publish_completion(sealed.as_mut().unwrap(),rejected.as_mut().unwrap(),&crate::OriginalWorkBorrow::new(&mut work),proof.as_ref().unwrap()).unwrap());assert!(sealed.as_ref().unwrap().refusal().is_none());assert_eq!(rejected.as_ref().unwrap().recorded_accept_status(),Some(OriginalConstructionAcceptStatus::Refused));work.finish_for_action(&mut proof,&mut action).unwrap();
  let(mut paid,mut proof,mut action,status)=test_completion_payout(loan,&mut work,OriginalConstructionCompletion::demand(),false,|loan,witness,effect|loan.stage_completion(&mut rejected,&mut payout_failure,witness,effect));assert_eq!(status,OriginalConstructionAcceptStatus::Accepted);assert!(loan.publish_completion(payout_failure.as_mut().unwrap(),paid.as_mut().unwrap(),&crate::OriginalWorkBorrow::new(&mut work),proof.as_ref().unwrap()).unwrap());assert_eq!(payout_failure.as_ref().unwrap().refusal().unwrap().message.as_ptr(),payout_pointer);test_finish_completion_payout(loan,&mut work,&mut paid,&mut proof,&mut action);
  let(mut paid,mut proof,mut action,status)=test_completion_payout(loan,&mut work,OriginalConstructionCompletion::restage_demand(),false,|loan,witness,effect|loan.restage_completion(&mut sealed,&mut retried,payout_failure.as_ref().unwrap(),witness,effect));assert_eq!(status,OriginalConstructionAcceptStatus::Accepted);assert!(loan.publish_completion(retried.as_mut().unwrap(),paid.as_mut().unwrap(),&crate::OriginalWorkBorrow::new(&mut work),proof.as_ref().unwrap()).unwrap());assert_eq!(retried.as_ref().unwrap().refusal().unwrap().message.as_ptr(),original_pointer);assert_eq!(payout_failure.as_ref().unwrap().refusal().unwrap().message.as_ptr(),payout_pointer);test_finish_completion_payout(loan,&mut work,&mut paid,&mut proof,&mut action);test_handback_refusal(loan,&mut work,&mut retried,original_pointer);test_retire_published_completion(loan,&mut work,&mut payout_failure);
 }).unwrap()}).unwrap();assert!(authority.into_recipient().is_ok());
}
#[test]
fn refused_accept_settles_through_finish_refused_and_drops_without_assert(){
 struct Refuser;
 impl OriginalConstructionRecipient for Refuser{
  type Context<'a,'b>=() where 'b:'a;
  fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError> where 'b:'a{Ok(())}
  fn source_turn<'a,'b>(&self,_:&())->Option<crate::OriginalSourceTurnIdentity> where 'b:'a{None}
  fn grant<'r,'a,'b>(&mut self,_:&mut (),q:OriginalConstructionGrant<'r>)->OriginalConstructionGrantComplete<'r> where 'b:'a{q.complete(Ok(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:1,..Default::default()}))}
  fn accept<'r,'a,'b>(&mut self,_:&mut (),r:OriginalConstructionAccept<'r>)->OriginalConstructionAcceptComplete<'r> where 'b:'a{r.complete(Err(ValueError::literal(ValueRefusalKind::Canceled,"recipient refuses the posted progress")))}
  fn submitted<'a,'b>(&self,_:&())->RetainedCloneProgress where 'b:'a{Default::default()}
 }
 let mut payer=crate::OriginalWorkAuthority::new(ConstructionTestWork);let mut authority=OriginalConstructionAuthority::new(Refuser);let mut slot=None;
 payer.with_loan(&mut None,|work_loan|{let mut work_loan=work_loan.reborrow();let mut work=crate::OriginalWork::empty();work.recipient=Some(&mut work_loan);authority.with_loan(&mut (),|loan|{
  loan.begin(Default::default(),&mut slot,&crate::OriginalWorkBorrow::new(&mut work)).unwrap();loan.quote(slot.as_mut().unwrap()).unwrap();loan.recover_grant(slot.as_mut().unwrap()).unwrap().unwrap().unwrap();loan.post(slot.as_mut().unwrap(),Default::default(),None).unwrap();
  assert_eq!(loan.recover_accept(slot.as_mut().unwrap()).unwrap(),Some(OriginalConstructionAcceptStatus::Refused));assert!(loan.finish_accepted(&mut slot).is_err());assert!(loan.finish(&mut slot).is_err());
  let refusal=loan.finish_refused(&mut slot).unwrap();assert!(format!("{refusal:?}").contains("refuses the posted progress"));assert!(slot.is_none());assert!(loan.finish_refused(&mut slot).is_err());
 }).unwrap()}).unwrap();assert!(authority.into_recipient().is_ok());
}

/// 🛟️ An error injected mid-turn leaves actions in every phase; abandoning settles them all so the issuer retires and nothing panics on drop.
#[test]
fn abandon_settles_actions_held_by_an_errored_turn_in_every_phase(){
 struct Acceptor;
 impl OriginalConstructionRecipient for Acceptor{
  type Context<'a,'b>=() where 'b:'a;
  fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError> where 'b:'a{Ok(())}
  fn source_turn<'a,'b>(&self,_:&())->Option<crate::OriginalSourceTurnIdentity> where 'b:'a{None}
  fn grant<'r,'a,'b>(&mut self,_:&mut (),q:OriginalConstructionGrant<'r>)->OriginalConstructionGrantComplete<'r> where 'b:'a{q.complete(Ok(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:1,..Default::default()}))}
  fn accept<'r,'a,'b>(&mut self,_:&mut (),r:OriginalConstructionAccept<'r>)->OriginalConstructionAcceptComplete<'r> where 'b:'a{r.complete(Ok(()))}
  fn submitted<'a,'b>(&self,_:&())->RetainedCloneProgress where 'b:'a{Default::default()}
 }
 let mut payer=crate::OriginalWorkAuthority::new(ConstructionTestWork);let mut authority=OriginalConstructionAuthority::new(Acceptor);
 payer.with_loan(&mut None,|work_loan|{let mut work_loan=work_loan.reborrow();let mut work=crate::OriginalWork::empty();work.recipient=Some(&mut work_loan);authority.with_loan(&mut (),|loan|{
  let borrow=crate::OriginalWorkBorrow::new(&mut work);let(mut fresh,mut granted,mut accepted,mut pending)=(None,None,None,None);
  loan.begin(Default::default(),&mut fresh,&borrow).unwrap();
  loan.begin(Default::default(),&mut granted,&borrow).unwrap();loan.quote(granted.as_mut().unwrap()).unwrap();loan.recover_grant(granted.as_mut().unwrap()).unwrap().unwrap().unwrap();
  loan.begin(Default::default(),&mut accepted,&borrow).unwrap();loan.quote(accepted.as_mut().unwrap()).unwrap();loan.recover_grant(accepted.as_mut().unwrap()).unwrap().unwrap().unwrap();loan.post(accepted.as_mut().unwrap(),Default::default(),None).unwrap();
  loan.begin(Default::default(),&mut pending,&borrow).unwrap();loan.quote(pending.as_mut().unwrap()).unwrap();
  assert!(loan.has_live_actions());
  loan.abandon(&mut fresh);loan.abandon(&mut granted);loan.abandon(&mut accepted);loan.abandon(&mut pending);
  assert!(fresh.is_none()&&granted.is_none()&&accepted.is_none()&&pending.is_none()&&!loan.has_live_actions());
  let mut completion=None;loan.abandon_completion(&mut completion);assert!(completion.is_none());
 }).unwrap()}).unwrap();assert!(authority.into_recipient().is_ok());
}

#[test]
fn construction_completion_retries_refused_receipts_without_another_completion(){
 struct Producer{refusals:usize}
 impl OriginalConstructionRecipient for Producer{
  type Context<'a,'b>=() where 'b:'a;
  fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError> where 'b:'a{Ok(())}
  fn source_turn<'a,'b>(&self,_:&())->Option<crate::OriginalSourceTurnIdentity> where 'b:'a{None}
  fn grant<'r,'a,'b>(&mut self,_:&mut (),q:OriginalConstructionGrant<'r>)->OriginalConstructionGrantComplete<'r> where 'b:'a{
   let demand=q.demand();
   q.complete(Ok(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth,..Default::default()}))
  }
  fn accept<'r,'a,'b>(&mut self,_:&mut (),r:OriginalConstructionAccept<'r>)->OriginalConstructionAcceptComplete<'r> where 'b:'a{
   let progress=r.progress();
   let rejected=progress.copied_bytes==OriginalConstructionCompletion::demand().copy_bytes||progress.copied_bytes==OriginalConstructionCompletion::payout_retry_demand().copy_bytes;
   if rejected&&self.refusals>0{self.refusals-=1;r.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"fixture payout refusal")))}else{r.complete(Ok(()))}
  }
  fn submitted<'a,'b>(&self,_:&())->RetainedCloneProgress where 'b:'a{Default::default()}
 }
 let mut payer=crate::OriginalWorkAuthority::new(ConstructionTestWork);
 let mut authority=OriginalConstructionAuthority::new(Producer{refusals:2});
 payer.with_loan(&mut None,|work_loan|{
  let mut work_loan=work_loan.reborrow();
  let mut work=crate::OriginalWork::empty();
  work.recipient=Some(&mut work_loan);
  authority.with_loan(&mut (),|loan|{
   let(mut original,mut sealed)=(None,None);
   loan.begin(Default::default(),&mut original,&crate::OriginalWorkBorrow::new(&mut work)).unwrap();
   let identity=original.as_ref().unwrap().identity();
   loan.quote(original.as_mut().unwrap()).unwrap();
   loan.recover_grant(original.as_mut().unwrap()).unwrap().unwrap().unwrap();
   loan.post(original.as_mut().unwrap(),Default::default(),None).unwrap();
   loan.recover_accept(original.as_mut().unwrap()).unwrap().unwrap();
   for attempt in 0..3{
    let demand=if attempt==0{OriginalConstructionCompletion::demand()}else{OriginalConstructionCompletion::payout_retry_demand()};
    let(mut payout,mut proof,mut action,status)=test_completion_payout(loan,&mut work,demand,false,|loan,witness,effect|{
     if attempt==0{return loan.stage_completion(&mut original,&mut sealed,witness,effect)}
     let before=effect.performed_work();
     let result=loan.restamp_refused_payout(sealed.as_mut().unwrap(),witness,effect);
     crate::RetainedWorkOutcome{result,work:effect.performed_work()-before}
    });
    let accepted=status==OriginalConstructionAcceptStatus::Accepted;
    assert_eq!(accepted,attempt==2);
    assert_eq!(loan.publish_completion(sealed.as_mut().unwrap(),payout.as_mut().unwrap(),&crate::OriginalWorkBorrow::new(&mut work),proof.as_ref().unwrap()).unwrap(),accepted);
    if accepted{
     test_finish_completion_payout(loan,&mut work,&mut payout,&mut proof,&mut action);
     break;
    }
    work.finish_retained_for_action(&mut proof,&mut action).unwrap();
    let(mut transfer,mut receipt,mut transfer_proof,mut marker,mut failure)=(None,None,None,None,None);
    assert_eq!(work.prepare_for_action(1,&mut transfer).unwrap(),Some(true));
    work.issue_performed_for_action(transfer,&mut receipt).unwrap();
    let demand=OriginalConstructionCompletion::payout_refusal_demand();
    let mut grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes-1,maximum_depth:demand.depth,..Default::default()};
    let borrow=crate::OriginalWorkBorrow::new(&mut work);
    let mut effect=crate::RetainedAllocationEffect::new(grant,1,&mut marker,receipt.as_mut().unwrap());
    assert!(loan.return_refused_payout(sealed.as_mut().unwrap(),&mut payout,&mut failure,&borrow,proof.as_ref().unwrap(),&mut effect).unwrap().is_none());
    assert!(payout.is_some()&&failure.is_none()&&!sealed.as_ref().unwrap().payout_retry_ready());
    grant.maximum_copy_bytes=demand.copy_bytes;
    let mut effect=crate::RetainedAllocationEffect::new(grant,1,&mut marker,receipt.as_mut().unwrap());
    let progress=loan.return_refused_payout(sealed.as_mut().unwrap(),&mut payout,&mut failure,&borrow,proof.as_ref().unwrap(),&mut effect).unwrap().unwrap();
    assert_eq!(progress.copied_bytes,demand.copy_bytes);
    assert!(payout.is_none()&&sealed.as_ref().unwrap().payout_retry_ready());
    assert_eq!(failure.take().unwrap().message,"fixture payout refusal");
    work.claim_performed_for_action(transfer,&mut receipt).unwrap();
    let mut partial=None;
    assert!(work.settle_partial_for_action_into(transfer,&mut partial).unwrap());
    assert!(work.commit_for_action(1,transfer,&mut transfer_proof).unwrap());
    work.finish_for_action(&mut transfer_proof,&mut transfer).unwrap();
   }
   assert_eq!(sealed.as_ref().unwrap().action_identity(),Some(identity));
   test_retire_published_completion(loan,&mut work,&mut sealed);
  }).unwrap()
 }).unwrap();
 assert!(authority.into_recipient().is_ok());
}
