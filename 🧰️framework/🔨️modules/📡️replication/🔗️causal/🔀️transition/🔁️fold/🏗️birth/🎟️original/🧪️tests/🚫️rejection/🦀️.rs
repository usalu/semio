use super::*;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
const FOLD_BATCH_MAXIMUM_ITEMS: usize = HistoryFoldJob::<()>::ORIGINAL_MAXIMUM_BATCH_ITEMS;
const FOLD_BATCH_ITEM_COPY_BYTES: usize = HistoryFoldJob::<()>::TEST_BATCH_ITEM_COPY_BYTES;
const FOLD_BATCH_ITEM_CAPACITY_BYTES: usize = HistoryFoldJob::<()>::TEST_BATCH_ITEM_CAPACITY_BYTES;
const FOLD_BATCH_ITEM_RELEASE_BYTES: usize = HistoryFoldJob::<()>::TEST_BATCH_ITEM_RELEASE_BYTES;
use semio_framework_value_native_owned::native_decoding::{OriginalWorkAuthority,OriginalWorkRecipient,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalSourceTurnIdentity,OriginalConstructionAuthority,OriginalConstructionRecipient,OriginalConstructionGrant,OriginalConstructionGrantComplete,OriginalConstructionAccept,OriginalConstructionAcceptComplete};
struct Physical{left:RetainedCloneGrant,submitted:RetainedCloneProgress}
fn debit(g:&mut RetainedCloneGrant,p:RetainedCloneProgress){assert!(p.fits(*g));g.maximum_items-=p.copied_items;g.maximum_copy_bytes-=p.copied_bytes;g.maximum_capacity_bytes-=p.retained_capacity_bytes;g.maximum_release_bytes-=p.released_bytes;}
struct PhysicalDriver;
impl OriginalConstructionRecipient for PhysicalDriver{
 type Context<'t,'s>=Physical where 's:'t;
 fn validate_context<'t,'s>(&self,_:&Physical)->Result<(),ValueError> where 's:'t{Ok(())}
 fn source_turn<'t,'s>(&self,_:&Physical)->Option<OriginalSourceTurnIdentity> where 's:'t{None}
 fn grant<'a,'t,'s>(&mut self,c:&mut Physical,reply:OriginalConstructionGrant<'a>)->OriginalConstructionGrantComplete<'a> where 's:'t{reply.complete(Ok(c.left))}
 fn accept<'a,'t,'s>(&mut self,c:&mut Physical,reply:OriginalConstructionAccept<'a>)->OriginalConstructionAcceptComplete<'a> where 's:'t{let(g,p)=(reply.grant(),reply.progress());let result=(||{assert!(p.fits(g));c.submitted=c.submitted.checked_add(p)?;debit(&mut c.left,p);Ok::<(),ValueError>(())})();reply.complete(result)}
 fn submitted<'t,'s>(&self,c:&Physical)->RetainedCloneProgress where 's:'t{c.submitted}
}
struct Work(u64);
struct WorkDriver;
impl OriginalWorkRecipient for WorkDriver{
 type Context<'t,'s>=Work where 's:'t;
 fn validate_context<'t,'s>(&self,_:&Work)->Result<(),ValueError> where 's:'t{Ok(())}
 fn source_turn<'t,'s>(&self,_:&Work)->Option<OriginalSourceTurnIdentity> where 's:'t{None}
 fn admits<'r,'t,'s>(&mut self,c:&mut Work,q:OriginalWorkQuote<'r>,observed:u64,extra:u64)->OriginalWorkQuoteComplete<'r> where 's:'t{q.complete(Ok(observed.checked_add(extra).is_some_and(|n|n<=c.0)))}
 fn settle_partial<'r,'t,'s>(&mut self,_:&mut Work,c:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{c.complete(Ok(()))}
 fn recover_partial<'r,'t,'s>(&mut self,_:&mut Work,c:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{c.pending()}
}
fn receiving<T>(native:&mut NativeDecodeControl<'_>,physical:&mut Physical,work:&mut Work,call:impl FnOnce(&mut NativeDecodeControl<'_>)->T)->T{
 OriginalWorkAuthority::new(WorkDriver).with_loan(work,|work|native.with_work_recipient(work,|native|OriginalConstructionAuthority::new(PhysicalDriver).with_loan(physical,|physical|native.with_construction_recipient(physical,|native|Ok::<_,ValueError>(call(native))))?)).unwrap().unwrap()
}
fn policy(value:&serde_json::Value)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:value["items"].as_u64().unwrap()as usize,maximum_copy_bytes:value["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:value["capacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:value["releaseBytes"].as_u64().unwrap()as usize,maximum_depth:value["depth"].as_u64().unwrap()as usize}}
fn close_value<T:RetireOwned>(value:T,left:&mut RetainedCloneGrant,work:&mut u64){
 let mut owner=ControlledRetirement::new(value).ok().unwrap();
 for _ in 0..100000{if owner.terminal_is_empty(){return}let turn=semio_framework_value_clone_source_testing::drive::drive(*left,1<<16,|effect|owner.step(4096,effect));let(step,used)=(turn.result.unwrap(),turn.work);let used=u64::try_from(used).unwrap();assert!(used<=*work);*work-=used;debit(left,step.progress());}
 panic!("original rejection value did not retire")
}
#[test]
fn actual_rejection_takes_the_same_cause_only_after_closed_control_and_qualified_receiving(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../rejection.json")).unwrap();
  let fold_law: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
  let work_cases = fold_law["originalStepWork"]["cases"].as_array().unwrap();
  assert_eq!(HistoryFoldJob::<()>::ORIGINAL_STEP_WORK, work_cases[1]["available"].as_u64().unwrap());
 for case in law["cases"].as_array().unwrap(){
  let mut physical=Physical{left:policy(&law["stock"]),submitted:Default::default()};let mut fuel=law["stock"]["work"].as_u64().unwrap();let mut cleanup=policy(&law["cleanup"]);let mut cleanup_work=law["cleanup"]["work"].as_u64().unwrap();
  let failing=case["result"]!="value";let cause=failing.then(||semio_framework_replication_error::ProtocolError::Malformed{what:"original-fold",offset:7,detail:"complete original cause".into()});let pointer=cause.as_ref().map(|cause|match cause{semio_framework_replication_error::ProtocolError::Malformed{detail,..}=>detail.as_ptr(),_=>unreachable!()});
  let held=std::sync::Arc::new(std::sync::Mutex::new(cause));drop(held.lock().unwrap());let lent=held.clone();let mut runner=Some(move|_control|async move{match lent.lock().unwrap().take(){Some(cause)=>Err::<(),_>(cause),None=>Ok(())}});let mut job=None;let mut accept=|_|true;let mut native=NativeDecodeControl::new(physical.left.maximum_capacity_bytes,&mut accept);
  let(turn,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||receiving(&mut native,&mut physical,&mut Work(fuel),|native|HistoryFoldJob::admit_original(&mut runner,&mut job,native)));assert_eq!((allocated,released),(turn.progress.retained_capacity_bytes,turn.progress.released_bytes));assert!(turn.receipt_refusal.is_none());assert_eq!(turn.result.unwrap().unwrap(),true);fuel-=u64::try_from(turn.work).unwrap();
  let job=job.as_mut().unwrap();
   for boundary in work_cases {
    let available = boundary["available"].as_u64().unwrap();
    let (turn, performed) = receiving(&mut native, &mut physical, &mut Work(available), |native| {
     let before = native.actual_work();
     let turn = job.step_original(native, 4096, 1);
     (turn, native.actual_work() - before)
    });
    assert!(turn.receipt_refusal.is_none());
    assert!(matches!(turn.result.unwrap().unwrap(), HistoryFoldJobStep::Pending { .. }));
    assert_eq!(turn.work, u128::from(boundary["bodyPerformed"].as_u64().unwrap()));
    assert_eq!(performed, u128::from(boundary["nativePerformed"].as_u64().unwrap()));
    fuel -= u64::try_from(performed).unwrap();
   }
  if case["controlClosed"].as_bool().unwrap(){
   for _ in 0..100000{
    if job.original_rejection_ready()||job.original_output_ready(){break}
    let(turn,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||receiving(&mut native,&mut physical,&mut Work(fuel),|native|job.step_original(native,4096,1)));assert_eq!((allocated,released),(turn.progress.retained_capacity_bytes,turn.progress.released_bytes));assert!(turn.receipt_refusal.is_none());assert!(turn.result.unwrap().is_ok());fuel=fuel.checked_sub(u64::try_from(turn.work).unwrap()).unwrap();
   }
   assert!(job.original_rejection_ready()||job.original_output_ready());
  }
  let mut output=if case["destinationEmpty"].as_bool().unwrap(){None}else{Some(semio_framework_replication_error::ProtocolError::Malformed{what:"receiver",offset:3,detail:"existing owner".into()})};
  let before=physical.submitted;
  let turn=receiving(&mut native,&mut physical,&mut Work(fuel),|native|job.take_original_rejection(&mut output,native));assert!(turn.receipt_refusal.is_none());let taken=match turn.result.unwrap(){Ok(taken)=>taken,Err(error)=>{close_value(error,&mut cleanup,&mut cleanup_work);false}};fuel=fuel.checked_sub(u64::try_from(turn.work).unwrap()).unwrap();
  assert_eq!(taken,case["taken"].as_bool().unwrap());if !taken{assert_eq!(physical.submitted,before)}
  if taken{let semio_framework_replication_error::ProtocolError::Malformed{what,offset,detail}=output.as_ref().unwrap()else{panic!("whole original cause changed")};assert_eq!((*what,*offset),("original-fold",7));assert_eq!(Some(detail.as_ptr()),pointer)}
  if let Some(cause)=output.take(){close_value(cause,&mut cleanup,&mut cleanup_work)}
  if !case["destinationEmpty"].as_bool().unwrap(){
   let denied=job.take_original_rejection_retiring(&mut output,&native,cleanup,0);assert_eq!(denied.result.unwrap(),RetainedCloneProgress::default());assert_eq!(denied.work,0);assert!(output.is_none()&&job.original_rejection_ready());
   let turn=job.take_original_rejection_retiring(&mut output,&native,cleanup,cleanup_work);let progress=turn.result.unwrap();cleanup_work-=u64::try_from(turn.work).unwrap();debit(&mut cleanup,progress);
   let semio_framework_replication_error::ProtocolError::Malformed{detail,..}=output.as_ref().unwrap()else{panic!("actual retiring cause changed")};assert_eq!(Some(detail.as_ptr()),pointer);
   close_value(output.take().unwrap(),&mut cleanup,&mut cleanup_work);
  }
  for _ in 0..100000{if job.terminal_is_empty(){break}let turn=semio_framework_value_clone_source_testing::drive::drive(cleanup,1<<16,|effect|job.close_original(&mut native,4096,effect));let(step,work)=(turn.result.unwrap(),turn.work);cleanup_work=cleanup_work.checked_sub(u64::try_from(work).unwrap()).unwrap();debit(&mut cleanup,step.progress());}assert!(job.terminal_is_empty());
  let _=fuel;
 }
}
#[test]
fn insufficient_batch_stock_preserves_the_job_and_one_item_retry_advances(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../rejection.json")).unwrap();
 let mut physical=Physical{left:policy(&law["stock"]),submitted:Default::default()};let mut cleanup=policy(&law["cleanup"]);let mut cleanup_work=law["cleanup"]["work"].as_u64().unwrap();
 let mut runner=Some(|_control:HistoryFoldControl|std::future::pending::<Result<(),semio_framework_replication_error::ProtocolError>>());let mut job=None;let mut accept=|_|true;let mut native=NativeDecodeControl::new(physical.left.maximum_capacity_bytes,&mut accept);
 let birth=receiving(&mut native,&mut physical,&mut Work(1<<20),|native|HistoryFoldJob::admit_original(&mut runner,&mut job,native));assert_eq!(birth.result.unwrap().unwrap(),true);
 let job=job.as_mut().unwrap();let demand=job.original_step_demand(4096,1).unwrap();
 physical.left=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
 let before=physical.submitted;let denied=receiving(&mut native,&mut physical,&mut Work(1<<22),|native|job.step_original(native,4096,64));assert!(denied.result.is_none()&&denied.receipt_refusal.is_none());assert_eq!(denied.work,0);assert_eq!(physical.submitted,before);
 let retry=receiving(&mut native,&mut physical,&mut Work(1<<22),|native|job.step_original(native,4096,1));assert!(retry.receipt_refusal.is_none());assert!(matches!(retry.result,Some(Ok(HistoryFoldJobStep::Pending{..}))));assert!(retry.work>0);
 for _ in 0..100000{if job.terminal_is_empty(){break}let turn=semio_framework_value_clone_source_testing::drive::drive(cleanup,1<<16,|effect|job.close_original(&mut native,4096,effect));let(step,work)=(turn.result.unwrap(),turn.work);cleanup_work=cleanup_work.checked_sub(u64::try_from(work).unwrap()).unwrap();debit(&mut cleanup,step.progress());}assert!(job.terminal_is_empty());
}
/// 🚀️ Runs one tracked-local fold natively with `items` retained items per receiving step and returns its output with the turns it took.
fn native_fold(items:usize,count:usize)->(Vec<String>,u64){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../rejection.json")).unwrap();
 let mut stock=policy(&law["stock"]);stock.maximum_capacity_bytes*=16;let mut physical=Physical{left:stock,submitted:Default::default()};let mut cleanup=policy(&law["cleanup"]);let mut cleanup_work=law["cleanup"]["work"].as_u64().unwrap();
 let sources=std::sync::Arc::new((0..count).map(|index|format!("edit-{index}")).collect::<Vec<String>>());let lent=sources.clone();
 let mut runner=Some(move|control:HistoryFoldControl|async move{
  let mut ids=control.vector::<String>(count).await?;
  for source in lent.iter(){control.pulse().await?;let id=control.track(copy_history_text(source,&control).await?).unwrap_or_else(|_|unreachable!("strings are controlled")).await;control.push_vec(&mut ids,id.take()).await?;}
  Ok::<Vec<String>,semio_framework_replication_error::ProtocolError>(ids.take())
 });
 let mut job=None;let mut accept=|_|true;let mut native=NativeDecodeControl::new(physical.left.maximum_capacity_bytes,&mut accept);
 let turn=receiving(&mut native,&mut physical,&mut Work(1<<20),|native|HistoryFoldJob::admit_original(&mut runner,&mut job,native));assert_eq!(turn.result.unwrap().unwrap(),true);
 let job=job.as_mut().unwrap();let (mut turns,mut output)=(0u64,None);
 while !job.original_output_ready(){
  assert!(job.original_step_items()<=items.max(1)&&turns<200000,"fold stalled");turns+=1;
  let work=HistoryFoldJob::<Vec<String>>::original_batched_step_work(items);
  let(turn,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||receiving(&mut native,&mut physical,&mut Work(work),|native|job.step_original(native,4096,items)));
  assert_eq!((allocated,released),(turn.progress.retained_capacity_bytes,turn.progress.released_bytes),"turn {turns}: the receipt does not account every allocation of the step");
  assert!(turn.receipt_refusal.is_none(),"turn {turns}: {:?}",turn.receipt_refusal);assert!(turn.result.unwrap().is_ok());
 }
 let turn=receiving(&mut native,&mut physical,&mut Work(1<<20),|native|job.take_original_output(&mut output,native));assert!(turn.receipt_refusal.is_none());assert!(turn.result.unwrap().unwrap());
 for _ in 0..100000{if job.terminal_is_empty(){break}let turn=semio_framework_value_clone_source_testing::drive::drive(cleanup,1<<16,|effect|job.close_original(&mut native,4096,effect));let(step,work)=(turn.result.unwrap(),turn.work);cleanup_work=cleanup_work.checked_sub(u64::try_from(work).unwrap()).unwrap();debit(&mut cleanup,step.progress());}
 assert!(job.terminal_is_empty());
 (output.unwrap(),turns)
}
#[test]
fn batched_original_steps_account_every_allocation_and_equal_the_one_item_fold(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../../../📦️batch/batch.json")).unwrap();
 assert_eq!(law["maximumItems"].as_u64().unwrap() as usize,FOLD_BATCH_MAXIMUM_ITEMS);assert_eq!(law["itemCopyBytes"].as_u64().unwrap() as usize,FOLD_BATCH_ITEM_COPY_BYTES);assert_eq!(law["itemCapacityBytes"].as_u64().unwrap() as usize,FOLD_BATCH_ITEM_CAPACITY_BYTES);assert_eq!(law["itemReleaseBytes"].as_u64().unwrap() as usize,FOLD_BATCH_ITEM_RELEASE_BYTES);
 for count in [0usize,1,3,12,48]{
  let (reference,reference_turns)=native_fold(1,count);assert_eq!(reference.len(),count);
  for items in [64usize,256,FOLD_BATCH_MAXIMUM_ITEMS]{
   let (batched,turns)=native_fold(items,count);
   assert_eq!(batched,reference,"count {count} items {items}");
   assert!(turns<=reference_turns&&(count<12||turns*10<=reference_turns),"count {count} items {items}: {turns} turns against {reference_turns} one-item turns");
  }
 }
}
