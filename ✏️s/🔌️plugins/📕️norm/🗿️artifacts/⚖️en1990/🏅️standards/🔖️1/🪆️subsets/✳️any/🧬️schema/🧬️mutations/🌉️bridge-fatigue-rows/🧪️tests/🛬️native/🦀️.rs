//! 🛬️ The real bridge SLS leaf receives its committed payload under original decoding custody.
use semio_framework_value_native_receiving_original::NativeReceivingOriginal;
use crate::insert_bridge_sls::InsertBridgeSls;
use semio_framework_job::{Generation,OperationId,OriginalTurnFailure,OriginalTurnPrimary,StepContext,receive_original_retained_work};
use semio_framework_value::{DslValue,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,ValueError,ValueRefusalKind};
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

const BODY:usize=4096;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}
fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:2_000_000,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:4096}}
fn refused(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn receive_turn(cx:&mut StepContext<'_>,owner:&mut NativeReceivingOriginal<DslValue,InsertBridgeSls>)->Result<RetainedCloneProgress,OriginalTurnFailure>{
 let issued=cx.retained_grant();let units=cx.fuel_remaining();let mut scope=None;let mut stepped=None;
 let(ran,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_native_receiving(&mut scope,|control,grant|{
  let witness=control.source_witness()?;stepped=Some(owner.advance(control,witness,grant.maximum_copy_bytes,units,grant));Ok(())
 }));
 if !ran?{assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));return Ok(Default::default())}
 let scope=scope.ok_or_else(||refused("native receiving scope vanished"))?;
 if scope.source_refusal.is_some()||scope.call.is_err(){return Err(refused("native receiving scope refused").with_retained_progress(scope.retained_progress()).into())}
 let(result,work)=match stepped.ok_or_else(||refused("native receiving step vanished"))?{
  RetainedWorkPoll::Pending{work}=>(Ok(Default::default()),work),
  RetainedWorkPoll::Complete(turn)=>(turn.result.map(|step|step.progress()).map_err(|error|{
   let progress=error.retained_progress();let cause=error.primary();
   cause.primary.as_ref().or(cause.quote_refusal.as_ref()).or(cause.allocation_refusal.as_ref()).or(cause.work_refusal.as_ref()).or(cause.work_overrun.as_ref()).or(cause.receipt_refusal.as_ref())
    .cloned().unwrap_or_else(||refused("native receiving failed without a cause")).with_retained_progress(progress)
  }),turn.work),
 };
 let progress=match &result{Ok(progress)=>*progress,Err(error)=>error.retained_progress()};
 assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));
 let receipt=cx.consume_receiving_retained(issued,progress);cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
 match result{Ok(progress)=>{receipt?;Ok(progress)},Err(error)=>Err(OriginalTurnFailure{receipt_refusal:receipt.err(),..OriginalTurnFailure::from(error)})}
}
fn take_turn(cx:&mut StepContext<'_>,owner:&mut NativeReceivingOriginal<DslValue,InsertBridgeSls>,output:&mut Option<InsertBridgeSls>)->Result<(),OriginalTurnFailure>{
 let grant=cx.retained_grant();
 let Some((poll,performed))=cx.with_original_effect(grant,|_,effect|owner.take(output,effect))? else{return Ok(())};
 let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}};
 receive_original_retained_work(cx,RetainedWorkOutcome{result:turn.result.map_err(OriginalTurnPrimary::Receiving),work:turn.work.max(performed)})?;Ok(())
}
fn payload()->(&'static str,DslValue){
 let text=semio_framework_test_fixtures::repo_text!("✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🌉️insert-bridge-sls/✅apply/🔣️.mutation.json");
 let parsed=semio_framework_pack_json::parse(text,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
 let mut value=semio_framework_pack_json::to_dsl_value(&parsed);
 assert_eq!(value.get("mutation").and_then(DslValue::as_str),Some("insertBridgeSls"));
 let DslValue::Object(fields)=&mut value else{panic!("actual mutation object");};fields.retain(|(key,_)|key!="mutation");
 (text,value)
}
fn receives_and_closes_at(prefix:usize){
 let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let bytes=std::hint::black_box(vec![0_u8;73]);std::hint::black_box(&bytes);drop(bytes);});
 assert_eq!((heap.requested_bytes,heap.released_bytes),(73,73));

  let(text,input)=payload();let mut independent:serde_json::Value=serde_json::from_str(text).unwrap();
  assert_eq!(independent.as_object_mut().unwrap().remove("mutation"),Some(serde_json::Value::String("insertBridgeSls".into())));
  let expected:InsertBridgeSls=serde_json::from_value(independent).unwrap();
  let mut fixture=OriginalWorkFixture::with_source(OperationId(199001),Generation(1),stock(),||Some(1),u64::MAX,2_000_000);
  let source=fixture.admit_source(input,grant());
  let mut owner=NativeReceivingOriginal::<DslValue,InsertBridgeSls>::new(source);
  for step in 0..100_000{
   if step==prefix||owner.output_ready(){break;}
   let before=owner.demands(BODY,u64::MAX).unwrap();
   let idle=fixture.turn(RetainedCloneGrant{maximum_items:0,..grant()},|cx|receive_turn(cx,&mut owner)).unwrap();
   assert_eq!(idle,RetainedCloneProgress::default());
   assert_eq!(owner.demands(BODY,u64::MAX).unwrap(),before);
   fixture.turn(grant(),|cx|receive_turn(cx,&mut owner)).unwrap();
  }
  if prefix==usize::MAX{
   assert!(owner.output_ready());
   let mut output=None;
   fixture.turn(grant(),|cx|take_turn(cx,&mut owner,&mut output)).unwrap();
   let actual=output.unwrap();assert_eq!(actual,expected);fixture.retire_owned(actual,grant());
  }
  for _ in 0..4096{if !owner.advance_pending()||owner.output_ready(){break;}fixture.turn(grant(),|cx|receive_turn(cx,&mut owner)).unwrap();}
  assert!(!owner.advance_pending()||owner.output_ready());
  if prefix==0{fixture.retire_owned(owner,grant());}else{fixture.retire_receiver(owner,grant());}
  fixture.finish();

}
macro_rules! prefix_tests{($($name:ident:$prefix:expr),*)=>{$(#[test]fn $name(){receives_and_closes_at($prefix)})*}}
prefix_tests!{
 original_bridge_sls_receiving_closes_before_any_step:0,
 original_bridge_sls_receiving_closes_after_one_step:1,
 original_bridge_sls_receiving_closes_after_three_steps:3,
 original_bridge_sls_receiving_closes_after_eleven_steps:11,
 original_bridge_sls_receiving_closes_after_sixty_four_steps:64,
 original_bridge_sls_receiving_closes_after_one_hundred_twenty_eight_steps:128,
 original_bridge_sls_receiving_matches_serde_and_closes_complete:usize::MAX
}
