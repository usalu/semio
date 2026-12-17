//! ♻️ One close batch spends at most its work quota, retires every owner exactly as before, and a moving clock ends a batch earlier than the standing clock does.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_framework_value::retirement::{RetirementCursor,RetirementStep};
struct Many{count:u64}
impl RetireOwned for Many{
 type RetirementCursor=ManyCursor;
 fn retirement_seed(self)->ManyCursor{ManyCursor{count:self.count}}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(std::mem::size_of::<ManyCursor>())}
 fn controlled_retirement_supported()->bool{true}
}
struct ManyCursor{count:u64}
impl ManyCursor{
 fn close_step(&mut self,_body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->RetirementStep{
  if self.count==0{return RetirementStep::Complete(0)}
  let charged=match semio_framework_value::record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};
  self.count-=1;
  RetirementStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<u64>(),..Default::default()},charged)
 }
}
impl RetirementCursor for ManyCursor{
 semio_framework_value::native_retirement_reply!();
 fn next_computational_work(&self,_body:usize)->Result<u64,ValueError>{Ok(if self.terminal_is_empty(){0}else{1})}
 fn next_work_byte_demand(&self)->Result<usize,ValueError>{Ok(std::mem::size_of::<u64>())}
 fn next_close_byte_demand(&self)->Option<usize>{Some(0)}
 fn terminal_release_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self>())}
 fn terminal_is_empty(&self)->bool{self.count==0}
}
thread_local!{static CLOCK:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}
fn moving_clock()->Option<u64>{CLOCK.with(|clock|{let now=clock.get()+400;clock.set(now);Some(now)})}
fn batches_of(mut caller:OriginalWorkFixture,owners:u64)->Vec<close_census::CloseBatch>{
 let stock=OriginalWorkFixture::stock();let mut closing=WorkClosing::default();closing.stage(Many{count:owners});drop(close_census::take());
 for _ in 0..4096{if closing.is_empty(){break}caller.turn(stock,|cx|cx.with_original_retirement(|cx|closing.close_batch(cx))).unwrap();}
 assert!(closing.is_empty(),"every owner retires");caller.finish();close_census::take()
}
#[test]
fn a_close_batch_spends_at_most_its_work_quota_and_retires_every_owner(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🛑️close-batch/🔣️.json")).unwrap();let owners=law["owners"].as_u64().unwrap();let (actions_ceiling,work_ceiling)=(law["actionsPerBatchCeiling"].as_u64().unwrap_or(owners),law["workPerBatchCeiling"].as_u64().unwrap_or(u64::MAX));
 let batches=batches_of(OriginalWorkFixture::new(),owners);
 let (actions,work)=(batches.iter().map(|b|u64::from(b.actions)).sum::<u64>(),batches.iter().map(|b|b.work).sum::<u64>());
 assert!(actions>=owners,"no owner action is skipped: {actions} actions for {owners} owners");assert!(work>=owners*law["unitWork"].as_u64().unwrap(),"the batches carry the work of every owner");
 assert!(batches.iter().all(|b|u64::from(b.actions)<=actions_ceiling&&b.work<=work_ceiling),"a batch exceeds its quota: {}",close_census::report(&batches,4));
 assert!(batches.len()as u64>=owners/actions_ceiling,"the quota spreads the close over several turns");
}
#[test]
fn a_moving_clock_ends_a_close_batch_before_the_standing_clock_does(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🛑️close-batch/🔣️.json")).unwrap();let owners=law["owners"].as_u64().unwrap();
 let standing=batches_of(OriginalWorkFixture::new(),owners);CLOCK.with(|clock|clock.set(0));
 let moving=batches_of(OriginalWorkFixture::with_source(semio_framework_job::OperationId(991),semio_framework_job::Generation(17),OriginalWorkFixture::stock(),moving_clock,u64::MAX,1<<20),owners);
 let (longest_standing,longest_moving)=(standing.iter().map(|b|b.actions).max().unwrap(),moving.iter().map(|b|b.actions).max().unwrap());
 assert!(longest_moving<longest_standing,"the {} us brake ends a batch earlier than the standing clock: {longest_moving} against {longest_standing} actions",law["brakeMicros"]);
}
