#[cfg(test)] mod tests {
use semio_framework_value_paged::{PagedBytes,PaidPagedBytesCopy};
use semio_framework_value_clone_source::RetainedCloneSource;
use semio_framework_value_clone_source_testing::FixtureSourceBirth;
use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
use semio_framework_value_control_contract::{RetainedAllocationEffect,RetainedWorkPoll,RetainedWorkOutcome,ValueError};
use semio_framework_value_retained_clone::retained_clone::RetainedCloneGrant;
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1048576,maximum_copy_bytes:16777216,maximum_capacity_bytes:16777216,maximum_release_bytes:33554432,maximum_depth:256};
fn turn<R>(bank:&mut EffectBank,grant:RetainedCloneGrant,work:u64,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{let mut result=None;let(poll,_)=bank.run(grant,work,|effect|{let before=effect.performed_work();result=Some(f(effect));let work=effect.performed_work()-before;RetainedWorkPoll::Complete(RetainedWorkOutcome::<(),ValueError>{result:Ok(()),work})});assert_ne!(bank.take_admitted(),Some(false));match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap(),_=>panic!("pending")};result.unwrap()}
#[test]
fn copies_exact_bytes_and_closes_at_each_cut(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../🧰️framework/🔨️modules/🌱️value/📦️paged/📖️read/🧪️tests/contiguous.json")).unwrap();let seed:Vec<u8>=law["seed"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();let expected=seed.repeat(law["repetitions"].as_u64().unwrap() as usize);
 for cut in law["cuts"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as usize).chain(std::iter::once(usize::MAX)){
  let original=PagedBytes::<16384>::try_from_slice(&expected).unwrap();let mut source=RetainedCloneSource::from_owner(original);let mut copy=PaidPagedBytesCopy::new(16384);let mut bank=EffectBank::new(Wallet::new(STOCK,1<<50));let mut turns=0;
  while turns<cut && !copy.is_complete(){let result=turn(&mut bank,STOCK,32,|e|copy.advance(source.borrow(),e));result.result.unwrap();turns+=1;assert!(turns<100000);}
  if cut==usize::MAX{assert!(turns>1);assert_eq!(copy.completed_bytes(),Some(expected.as_slice()));}
  turn(&mut bank,STOCK,1048576,|e|copy.begin_close(e)).result.unwrap();
  for _ in 0..10000{if copy.terminal_is_empty(){break}match turn(&mut bank,STOCK,1048576,|e|copy.close_step(4096,e)){RetainedWorkPoll::Complete(x)=>{x.result.unwrap();},RetainedWorkPoll::Pending{..}=>{}}}assert!(copy.terminal_is_empty());while !source.terminal_is_empty(){source.close_once().unwrap();}
 }
}
#[test]
fn denied_capacity_preserves_source_and_completed_output_transfers(){
 let expected=vec![7u8;1234];let mut source=RetainedCloneSource::from_owner(PagedBytes::<16384>::try_from_slice(&expected).unwrap());let mut copy=PaidPagedBytesCopy::new(16384);let mut bank=EffectBank::new(Wallet::new(STOCK,1<<50));
 turn(&mut bank,STOCK,32,|e|copy.advance(source.borrow(),e)).result.unwrap();
 let denied=RetainedCloneGrant{maximum_capacity_bytes:0,..STOCK};let result=turn(&mut bank,denied,32,|e|copy.advance(source.borrow(),e));assert_eq!(result.result.unwrap().progress().retained_capacity_bytes,0);assert_eq!(copy.copied_bytes(),0);
 for _ in 0..10000{if copy.is_complete(){break}let before=copy.copied_bytes();let result=turn(&mut bank,STOCK,32,|e|copy.advance(source.borrow(),e));assert!(result.work<=32);result.result.unwrap();assert!(copy.copied_bytes()>=before);}
 assert!(copy.is_complete());let mut output=None;let quote=copy.take_demand().unwrap();assert!(quote.copy_bytes>0);turn(&mut bank,STOCK,32,|e|copy.take(&mut output,e)).result.unwrap();assert_eq!(output.as_deref(),Some(expected.as_slice()));
 let mut handed=semio_framework_value_paged::retirement::controlled::ControlledRetirement::new(output.take().unwrap()).unwrap_or_else(|_|panic!("handoff retirement"));let mut released=0;
 for _ in 0..10000{if handed.terminal_is_empty(){break}match turn(&mut bank,STOCK,1048576,|e|handed.step(4096,e)){RetainedWorkPoll::Complete(x)=>{released+=x.result.unwrap().progress().released_bytes;},RetainedWorkPoll::Pending{..}=>{}}}assert!(handed.terminal_is_empty());assert!(released>=expected.len());
 for _ in 0..10000{if copy.terminal_is_empty(){break}let demand=copy.close_demand(4096).unwrap();let work=copy.close_work_demand(4096).unwrap();assert!(demand.depth<=STOCK.maximum_depth);assert!(work<=1048576);match turn(&mut bank,STOCK,1048576,|e|copy.close_step(4096,e)){RetainedWorkPoll::Complete(x)=>{x.result.unwrap();},RetainedWorkPoll::Pending{..}=>{}}}assert!(copy.terminal_is_empty());while !source.terminal_is_empty(){source.close_once().unwrap();}
}

}
