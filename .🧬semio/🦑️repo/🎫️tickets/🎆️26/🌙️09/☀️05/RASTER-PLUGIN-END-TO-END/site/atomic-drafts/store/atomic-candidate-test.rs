//! 🧪️ The neutral candidate vectors, paid closure and stale/cancelled owners.
use super::*;
use semio_framework_value::{RetainedCloneGrant,RetainedAllocationEffect};
use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity,OriginalWork,OriginalWorkAuthority,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkRecipient,OriginalWorkSink};

const GRANT:RetainedCloneGrant=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
struct Producer{maximum:u64}
impl OriginalWorkRecipient for Producer{
 type Context<'turn,'source>=() where 'source:'turn;
 fn validate_context<'turn,'source>(&self,_:&())->Result<(),ValueError>where 'source:'turn{Ok(())}
 fn source_turn<'turn,'source>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 'source:'turn{None}
 fn admits<'reply,'turn,'source>(&mut self,_:&mut (),quote:OriginalWorkQuote<'reply>,observed:u64,additional:u64)->OriginalWorkQuoteComplete<'reply>where 'source:'turn{quote.complete(Ok(observed.checked_add(additional).is_some_and(|total|total<=self.maximum)))}
 fn settle_partial<'reply,'turn,'source>(&mut self,context:&mut (),check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply>where 'source:'turn{check.complete(self.validate_context(context))}
 fn recover_partial<'reply,'turn,'source>(&mut self,context:&mut (),check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply>where 'source:'turn{check.complete(self.validate_context(context))}
}
fn turn<T>(grant:RetainedCloneGrant,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->T)->T{
 let maximum=32;let mut authority=OriginalWorkAuthority::new(Producer{maximum});
 let result=authority.with_loan(&mut (),|loan|{let mut loan=loan.reborrow();let mut work=OriginalWork::empty();work.recipient=Some(&mut loan);let mut action=None;let mut proof=None;assert_eq!(work.prepare_for_action(maximum,&mut action).unwrap(),Some(true));let mut receipt=None;work.issue_performed_for_action(action,&mut receipt).unwrap();let mut actual=None;let output=operation(&mut RetainedAllocationEffect::new(grant,maximum,&mut actual,receipt.as_mut().unwrap()));let performed=OriginalWorkSink::observed_work(receipt.as_ref().unwrap());work.claim_performed_for_action(action,&mut receipt).unwrap();if performed==0{work.cancel_for_action(&mut action).unwrap()}else{let mut partial=None;assert!(work.settle_partial_for_action_into(action,&mut partial).unwrap());let partial=partial.take().unwrap();assert_eq!(partial.total(),performed);assert!(work.commit_for_action(performed,action,&mut proof).unwrap());work.finish_for_action(&mut proof,&mut action).unwrap()}output}).unwrap();assert!(!authority.has_live_actions());result
}
struct Original<'a>{edit:&'a str,ids:Vec<&'a str>}
struct Committed<'a>{edit:&'a str,ids:Vec<Option<&'a str>>,forwards:usize}
impl OriginalGroup for Original<'_>{fn edit_id(&self)->&str{self.edit}fn count(&self)->usize{self.ids.len()}fn mutation_id(&self,index:usize)->Option<&str>{self.ids.get(index).copied()}}
impl CommittedGroup for Committed<'_>{fn edit_id(&self)->&str{self.edit}fn count(&self)->usize{self.ids.len()}fn forward_count(&self)->usize{self.forwards}fn mutation_id(&self,index:usize)->Option<&str>{self.ids.get(index).copied().flatten()}}
fn epoch(value:&str)->CandidateEpoch{let fields:Vec<_>=value.split(',').map(|part|part.parse::<u64>().unwrap()).collect();CandidateEpoch{issuance:fields[0],authority:fields[1] as usize,revision:fields[2]}}
fn ids(value:&str)->Vec<&str>{if value.is_empty(){vec![]}else{value.split(',').collect()}}
#[test]
fn neutral_vectors_are_paid_closed_and_epoch_scoped(){
 for line in include_str!("atomic-candidate.tsv").lines(){let parts:Vec<_>=line.split('\t').collect();assert_eq!(parts.len(),9);
  let original=Original{edit:parts[1],ids:ids(parts[3])};let committed=Committed{edit:parts[2],ids:ids(parts[4]).into_iter().map(|value|if value=="~"{None}else{Some(value)}).collect(),forwards:parts[5].parse().unwrap()};let bound=epoch(parts[6]);let current=epoch(parts[7]);let mut gate=None;
  turn(RetainedCloneGrant::default(),|effect|AtomicIdGate::begin(&original,&committed,bound,&mut gate,effect).unwrap());assert!(gate.is_none());
  turn(GRANT,|effect|AtomicIdGate::begin(&original,&committed,bound,&mut gate,effect).unwrap());let mut gate=gate.unwrap();assert_eq!(gate.result(bound),None);
  for _ in 0..100_000{if !gate.pending(){break}turn(GRANT,|effect|gate.step(current,effect).unwrap());}
  assert!(!gate.pending());assert_eq!(gate.result(current),None);turn(GRANT,|effect|gate.retire(current,effect).unwrap());
  let expected=match parts[8]{"match"=>AtomicIdResult::MatchedIdsOnly,"different"=>AtomicIdResult::Different,"stale"=>AtomicIdResult::Stale,_=>panic!("fixture")};assert_eq!(gate.result(current),Some(expected),"{}",parts[0]);
 }
}
#[test]
fn cancellation_after_match_and_revision_change_before_return_never_publish_match(){
 let original=Original{edit:"edit",ids:vec!["a"]};let committed=Committed{edit:"edit",ids:vec![Some("a")],forwards:1};let bound=CandidateEpoch{issuance:1,authority:2,revision:3};
 for cancel in [true,false]{let mut gate=None;turn(GRANT,|effect|AtomicIdGate::begin(&original,&committed,bound,&mut gate,effect).unwrap());let mut gate=gate.unwrap();
  let batched=turn(GRANT,|effect|gate.step_many(bound,64,effect).unwrap()).progress();assert!(batched.copied_items>1);
  for _ in 0..100{if !gate.pending(){break}turn(GRANT,|effect|gate.step(bound,effect).unwrap());}assert!(!gate.pending());assert_eq!(gate.result(bound),None);
  if cancel{turn(GRANT,|effect|gate.cancel(effect).unwrap());}
  let current=if cancel{bound}else{CandidateEpoch{revision:4,..bound}};turn(GRANT,|effect|gate.retire(current,effect).unwrap());assert_eq!(gate.result(current),Some(if cancel{AtomicIdResult::Cancelled}else{AtomicIdResult::Stale}));
 }
}
