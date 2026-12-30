//! 🧪️ Complete original refusal owners obey independent corpus accounting and physical close laws.
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::ValueError;
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use semio_framework_diagnostic::Fault;
use semio_framework_job::{Generation,OperationId,StepBudget,RetainedCloneGrant,RetainedCloneProgress,root_cancel_token};
use semio_framework_value::{ValueRefusalKind,retirement::controlled::ControlledRetirement};
use semio_framework_value_testing_allocator as _;
#[derive(Debug,semio_framework_value::RetireOwned)]
struct DomainFixture{code:String,message:String,operand:u64,retained:RetainedCloneProgress}
impl semio_framework_job::OriginalDomainProjection for DomainFixture{
 fn projection_identity(&self)->usize{self.message.as_ptr()as usize}
 fn projection_view(&self,path:&[usize])->Result<semio_framework_job::OriginalDomainView<'_>,ValueError>{use semio_framework_job::OriginalDomainView as V;Ok(match path{[]=>V::IntrinsicObject(4),[0]=>V::IntrinsicText(&self.code),[1]=>V::IntrinsicText(&self.message),[2]=>V::IntrinsicNumber(semio_framework_value::Number::UInt(self.operand)),[3]=>V::IntrinsicObject(4),[3,index]if *index<4=>V::IntrinsicNumber(semio_framework_value::Number::UInt([self.retained.copied_items,self.retained.copied_bytes,self.retained.retained_capacity_bytes,self.retained.released_bytes][*index]as u64)),_=>return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original fixture projection path changed"))})}
 fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>{match path{[]=>["code","message","operand","retainedProgress"].get(index).copied(),[3]=>["copiedItems","copiedBytes","retainedCapacityBytes","releasedBytes"].get(index).copied(),_=>None}.ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"original fixture projection key changed"))}
}
impl semio_framework_job::OriginalDomainFailure for DomainFixture{
 fn domain_code(&self)->&str{&self.code}
 fn domain_message(&self)->&str{&self.message}
 fn domain_retained_progress(&self)->RetainedCloneProgress{self.retained}
}

/// 📦️ Actual paid type erasure preserves the original domain and retires through one finite caller.
#[test]
fn original_turn_failure_domain_admission_preserves_full_source_and_paid_close(){
 use semio_framework_job::{OriginalDomainReservation,admit_original_domain_failure,original_domain_failure_demand,close_original_effect_step,OriginalDomainView as V};
 use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
 let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/📦️domain.json")).unwrap();
 for copy in [1,3,64]{
  let stock=failure_source_stock();let((mut caller,mut original),initial)=semio_framework_trace::observe_heap_allocations_on_this_thread(||(OriginalJobFixtureCaller::admit(OperationId(71),Generation(3),stock,||Some(1000),1500,32768),Some(DomainFixture{code:corpus["domain"]["code"].as_str().unwrap().into(),message:corpus["domain"]["message"].as_str().unwrap().into(),operand:corpus["domain"]["operand"].as_str().unwrap().parse().unwrap(),retained:progress(&corpus["domain"]["retainedProgress"])})));
  let(mut born,mut freed)=(initial.requested_bytes,initial.released_bytes);let pointer=original.as_ref().unwrap().message.as_ptr();let identity=caller.turn(stock,|cx|Ok(cx.original_recipient_identity())).unwrap();let mut failure=None;let mut reservation=OriginalDomainReservation::<DomainFixture>::new();
  for row in corpus["cases"].as_array().unwrap(){let loan=RetainedCloneGrant{maximum_items:row["items"].as_u64().unwrap()as usize,maximum_capacity_bytes:row["capacity"].as_u64().unwrap()as usize,maximum_depth:row["depth"].as_u64().unwrap()as usize,..stock};caller.turn(stock,|cx|{let before=cx.retained_progress();let fuel=cx.fuel_remaining();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(loan,|actual|reservation.prepare(actual)));let prepared=result?;assert_eq!(prepared,row["prepare"].as_bool().unwrap());assert!(!heap.overflowed);if prepared{assert_eq!(heap.requested_bytes,original_domain_failure_demand::<DomainFixture>().capacity_bytes);assert_eq!(heap.released_bytes,0);assert_eq!(cx.fuel_remaining(),fuel-1);assert_eq!(cx.retained_progress().retained_capacity_bytes-before.retained_capacity_bytes,heap.requested_bytes);assert_eq!(cx.retained_progress().copied_bytes,before.copied_bytes);}else{assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.fuel_remaining(),fuel);assert_eq!(cx.retained_progress(),before);}assert_eq!(original.as_ref().unwrap().message.as_ptr(),pointer);born+=heap.requested_bytes;freed+=heap.released_bytes;assert_eq!(cx.original_recipient_identity(),identity);Ok(())}).unwrap();}
  caller.turn(stock,|cx|{assert!(reservation.with_body(cx,|_,slot|{*slot=original.take();Ok(())})?.is_some());let before=cx.retained_progress();let fuel=cx.fuel_remaining();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||admit_original_domain_failure(&mut reservation,cx));failure=result?;assert!(original.is_none());assert!(reservation.terminal_is_empty());assert!(!heap.overflowed);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.fuel_remaining(),fuel-1);assert_eq!(cx.retained_progress().copied_items,before.copied_items+1);assert_eq!(cx.retained_progress().retained_capacity_bytes,before.retained_capacity_bytes);Ok(())}).unwrap();
  let failure=failure.unwrap();let domain=failure.primary_domain().unwrap();assert_eq!(domain.message().as_ptr(),pointer);assert_eq!(domain.projection().projection_identity(),pointer as usize);assert_eq!(domain.retained_progress(),progress(&corpus["domain"]["retainedProgress"]));assert!(failure.receipt_refusal.is_none());let((projection_identity,operand,key),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{use semio_framework_job::OriginalDomainProjection;(failure.projection_identity(),failure.projection_view(&[0,1,2]).unwrap(),failure.projection_key(&[0,1],2).unwrap())});assert_eq!(projection_identity,&failure as*const _ as usize);assert!(matches!(operand,V::IntrinsicNumber(semio_framework_value::Number::UInt(9007199254740993))));assert_eq!(key,"operand");assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
  let(mut closing,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ControlledRetirement::new(failure).unwrap_or_else(|_|panic!("domain fixture controlled retirement unsupported")));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));caller.cancel().cancel_now();
  for turn in 0..32768{if closing.terminal_is_empty(){break}let loan=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy.max(closing.selected_demand(copy).unwrap().copy_bytes),..stock};caller.turn(stock,|cx|{let before=cx.retained_progress();let fuel=cx.fuel_remaining();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(loan,|actual|close_original_effect_step(actual,closing.selected_demand(copy)?,|effect|closing.step(copy,effect)).map(|step|step.progress())));let effects=result?;assert_eq!((heap.requested_bytes,heap.released_bytes),(effects.retained_capacity_bytes,effects.released_bytes));assert_eq!(cx.retained_progress(),before.checked_add(effects)?);assert_eq!(cx.fuel_remaining(),fuel-u64::try_from(closing.last_turn_work()).unwrap());born+=heap.requested_bytes;freed+=heap.released_bytes;assert!(turn<32767);assert!(cx.is_cancelled());assert_eq!(cx.original_recipient_identity(),identity);Ok(())}).unwrap();}
  assert!(closing.terminal_is_empty());let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(closing));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
  for turn in 0..128{if caller.terminal_is_empty(){break}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.retire_step(stock));let effects=result.unwrap().progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(effects.retained_capacity_bytes,effects.released_bytes));born+=heap.requested_bytes;freed+=heap.released_bytes;assert!(turn<127);}assert!(caller.terminal_is_empty());assert_eq!(born,freed);let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(caller));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 }
}
fn failure_source_stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:134217728,maximum_capacity_bytes:268435456,maximum_release_bytes:536870912,maximum_depth:4096}}
#[test]
fn original_prepared_native_work_preserves_child_and_overrun_with_prepaid_custody(){
 use semio_framework_job::{OriginalJobFixtureCaller,OriginalJobDecodeOwner,close_original_effect_step,receive_original_receiving_work};
 use semio_framework_value::{OriginalRetirementFailure,RetainedWorkOutcome,RetainedWorkPoll,retained_clone::{RetainedCloneClose,RetainedCloneStep}};
 let law:serde_json::Value=serde_json::from_str(include_str!("../../../🌱️value/♻️retirement/🧬️contract/🧪️tests/failure-storage.json")).unwrap();let stock=failure_source_stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(91063),Generation(7),stock,||Some(1),u64::MAX,100000);let mut decoder=OriginalJobDecodeOwner::empty();let mut ready=false;
 for turn in 0..64{
  caller.turn_with_decoder(stock,&mut decoder,|cx|{
   let mut out=None;cx.with_native_receiving(&mut out,|control,grant|{ready=control.has_retirement_failure_storage();if !ready{if let RetainedWorkPoll::Complete(birth)=control.prepare_failure_storage(grant){birth.result.map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"original failure storage birth refused"))?;}}Ok(())})?;drop(out);Ok(())
  }).unwrap();if ready{break}assert!(turn<63);
 }
 let original=OriginalRetirementFailure::from_primary_and_work(ValueError::literal(ValueRefusalKind::Canceled,"child owner"),ValueError::literal(ValueRefusalKind::WorkLimit,"child settlement"));let pointers=(original.primary().unwrap().message.as_ptr(),original.work_refusal().unwrap().message.as_ptr());let mut source=Some(original);let mut operations=0u64;let quote=law["actualWork"].as_u64().unwrap();let actual=law["overrunWork"].as_u64().unwrap();let fuel=caller.fuel_remaining();
 let(failure,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn_with_decoder(stock,&mut decoder,|cx|{
  let mut out=None;let mut settled=None;cx.with_native_receiving(&mut out,|control,_|{let before=control.actual_work();settled=Some(control.run_prepared_work(quote,|original|{original.checkpoint().unwrap();for _ in 0..actual{operations+=1}RetainedWorkOutcome::<bool,_>{result:Err(source.take().unwrap()),work:u128::from(actual)}},|_|Default::default()).expect("the original recipient retains its prepaid collision node"));assert_eq!(control.actual_work()-before,u128::from(actual));Ok(())})?;drop(out);
  let turn=settled.expect("the original receiving scope ran the prepared child");let turn=RetainedWorkOutcome{result:turn.result.map(|value|{assert!(value);RetainedCloneStep::Complete(Default::default())}),work:0};receive_original_receiving_work(cx,turn)?;Ok(())
 }).unwrap_err());assert!(!heap.overflowed);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(operations,actual);assert!(fuel-caller.fuel_remaining()>=actual);assert!(source.is_none());
 let original=failure.primary_retirement().unwrap();assert!(original.work_refusal().is_some());let child=original.child().unwrap();assert_eq!((child.primary().unwrap().message.as_ptr(),child.work_refusal().unwrap().message.as_ptr()),pointers);
 let mut failure=Some(failure);let mut retirement=RetainedCloneClose::default();caller.cancel().cancel_now();
 for turn in 0..100000{if failure.is_none()&&retirement.is_empty(){break}caller.turn(stock,|cx|{
  let body=cx.retained_grant().maximum_copy_bytes;let demand=retirement.next_owner_demands::<OriginalTurnFailure>(failure.is_some(),&None,body)?;
  semio_framework_job::close_original_effect_step(cx,demand,|effect|{if !retirement.is_empty(){return retirement.step_granted(body,effect).map_err(semio_framework_job::OriginalTurnPrimary::from)}let turn=retirement.begin_granted(&mut failure,effect);semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(semio_framework_job::OriginalTurnPrimary::from).map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))),work:turn.work})})?;Ok(())
 }).unwrap();assert!(turn<99999);}assert!(failure.is_none()&&retirement.is_empty());
 for turn in 0..100000{if decoder.terminal_is_empty(){break}caller.turn(stock,|cx|{let demand=decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())}).unwrap();assert!(turn<99999);}assert!(decoder.terminal_is_empty());caller.retire(stock);
}
#[test]
fn original_retirement_turn_failure_retains_nested_causes_override_and_original_funded_close(){
 use semio_framework_job::{OriginalJobFixtureCaller,OriginalDomainProjection,OriginalDomainView as V,close_original_effect_step};
 use semio_framework_value::{OriginalRetirementFailure,RetainedWorkOutcome,retained_clone::{RetainedCloneClose,RetainedCloneStep}};
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/retirement.json")).unwrap();
 let cause=|row:&serde_json::Value|ValueError::new(ValueRefusalKind::from_wire(row["kind"].as_str().unwrap()).unwrap(),row["message"].as_str().unwrap().to_owned()).with_retained_progress(progress(&row["retainedProgress"]));
 let((original,pointers),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{
  let outer=&law["retirement"];let nested=&outer["child"];
  let child=OriginalRetirementFailure::from_owned_parts(Some(cause(&nested["primary"])),Some(cause(&nested["workRefusal"])),Some(cause(&nested["receiptRefusal"])),Some(cause(&nested["allocationRefusal"]).into()),None,None);
  let original=OriginalRetirementFailure::from_owned_parts(Some(cause(&outer["primary"])),Some(cause(&outer["workRefusal"])),Some(cause(&outer["receiptRefusal"])),Some(cause(&outer["allocationRefusal"]).into()),Some(Box::new(child)),Some(progress(&outer["progressOverride"])));
  let child=original.child().unwrap();let pointers=[original.primary().unwrap().message.as_ptr(),original.work_refusal().unwrap().message.as_ptr(),original.receipt_refusal().unwrap().message.as_ptr(),original.allocation_refusal().unwrap().owned().unwrap().message.as_ptr(),child.primary().unwrap().message.as_ptr(),child.work_refusal().unwrap().message.as_ptr(),child.receipt_refusal().unwrap().message.as_ptr(),child.allocation_refusal().unwrap().owned().unwrap().message.as_ptr()];
  (original,pointers)
 });assert!(!heap.overflowed);let mut born=heap.requested_bytes;let mut released=heap.released_bytes;
 assert_eq!(original.retained_progress(),progress(&law["retirement"]["retainedProgress"]));assert_eq!(original.child().unwrap().retained_progress(),progress(&law["retirement"]["child"]["retainedProgress"]));assert_eq!(original.primary().unwrap().retained_progress(),progress(&law["retirement"]["primary"]["retainedProgress"]));
 let(failure,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||OriginalTurnFailure::from(original));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{
  assert!(matches!(failure.projection_view(&[0,0]).unwrap(),V::IntrinsicText("retirement")));
  for(index,key)in["primary","workRefusal","receiptRefusal","allocationRefusal"].iter().enumerate(){assert_eq!(failure.projection_key(&[0,1],index).unwrap(),*key);assert!(matches!(failure.projection_view(&[0,1,index,1]).unwrap(),V::IntrinsicText(text)if text.as_ptr()==pointers[index]));assert!(matches!(failure.projection_view(&[0,1,4,index,1]).unwrap(),V::IntrinsicText(text)if text.as_ptr()==pointers[index+4]));}
  assert_eq!(failure.projection_key(&[0,1],5).unwrap(),"progressOverride");assert!(matches!(failure.projection_view(&[0,1,4,4]).unwrap(),V::IntrinsicNull));assert_eq!(failure.primary_retirement().unwrap().child().unwrap().retained_progress(),progress(&law["retirement"]["child"]["retainedProgress"]));
 });assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 let stock=failure_source_stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(91062),Generation(7),stock,||Some(1),u64::MAX,100000);born+=caller.born_bytes();let mut original=Some(failure);let mut retirement=RetainedCloneClose::default();caller.cancel().cancel_now();
 for turn in 0..100000{
  if original.is_none()&&retirement.is_empty(){break}
  let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(stock,|cx|{
   let body=cx.retained_grant().maximum_copy_bytes;let demand=retirement.next_owner_demands::<OriginalTurnFailure>(original.is_some(),&None,body)?;
   close_original_effect_step(cx,demand,|effect|{if !retirement.is_empty(){return retirement.step_granted(body,effect).map_err(semio_framework_job::OriginalTurnPrimary::from)}let turn=retirement.begin_granted(&mut original,effect);semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{work:turn.work,result:turn.result.map_err(semio_framework_job::OriginalTurnPrimary::from).map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default())))})})?;Ok(())
  }));result.unwrap();assert!(!heap.overflowed);let receipt=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<99999);
 }
 assert!(original.is_none()&&retirement.is_empty());released+=caller.retire(stock);assert_eq!(born,released);
}
/// 🎟️ One cancelled fixture caller funds every effect-shaped close of its owners and retires with them.
struct CloseCaller(Option<semio_framework_job_testing_caller::OriginalJobFixtureCaller>);
impl CloseCaller{
 fn new(operation:u64)->Self{let caller=semio_framework_job_testing_caller::OriginalJobFixtureCaller::admit(OperationId(operation),Generation(7),failure_source_stock(),||Some(1),u64::MAX,100000);caller.cancel().cancel_now();Self(Some(caller))}
 fn run<T:semio_framework_value::retirement::RetireOwned>(&mut self,owner:&mut ControlledRetirement<T>,loan:RetainedCloneGrant,body:usize)->RetainedCloneProgress{
  let(effects,heap)=self.0.as_mut().unwrap().turn(failure_source_stock(),|cx|{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(loan,|same|semio_framework_job::close_original_effect_step(same,owner.selected_demand(body)?,|effect|owner.step(body,effect)).map(|step|step.progress())));Ok((result?,heap))}).unwrap();
  assert_eq!((heap.requested_bytes,heap.released_bytes),(effects.retained_capacity_bytes,effects.released_bytes));effects
 }
 fn step_body<T:semio_framework_value::retirement::RetireOwned>(&mut self,owner:&mut ControlledRetirement<T>,loan:RetainedCloneGrant,body:usize)->RetainedCloneProgress{
  let quote=owner.selected_demand(body).unwrap();let funded=RetainedCloneGrant{maximum_copy_bytes:loan.maximum_copy_bytes.max(quote.copy_bytes),maximum_capacity_bytes:loan.maximum_capacity_bytes.max(quote.capacity_bytes),maximum_release_bytes:loan.maximum_release_bytes.max(quote.release_bytes),maximum_depth:loan.maximum_depth.max(quote.depth),..loan};
  let effects=self.run(owner,funded,body);assert!(effects.fits(funded));effects
 }
 fn step<T:semio_framework_value::retirement::RetireOwned>(&mut self,owner:&mut ControlledRetirement<T>,loan:RetainedCloneGrant)->RetainedCloneProgress{self.step_body(owner,loan,loan.maximum_copy_bytes)}
 fn denied<T:semio_framework_value::retirement::RetireOwned>(&mut self,owner:&mut ControlledRetirement<T>,loan:RetainedCloneGrant){assert_eq!(self.run(owner,loan,loan.maximum_copy_bytes),RetainedCloneProgress::default());}
}
impl Drop for CloseCaller{fn drop(&mut self){if let Some(caller)=self.0.take(){if !std::thread::panicking(){caller.retire(failure_source_stock());}}}}
/// 🏦️ Settles a synchronous original action under the bank and inspects its Work verdict.
fn bank_outcome<T,E>(bank:&mut semio_framework_value_testing_effect_bank::EffectBank,issued:RetainedCloneGrant,maximum:u64,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<T,E>)->semio_framework_value::RetainedWorkOutcome<T,E>{
 let turn=bank.run_outcome(issued,maximum,run);bank.take_admitted();turn
}
fn corpus()->serde_json::Value{serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()}
fn grant(value:&serde_json::Value)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:value["maximumItems"].as_u64().unwrap()as usize,maximum_copy_bytes:value["maximumCopyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:value["maximumCapacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:value["maximumReleaseBytes"].as_u64().unwrap()as usize,maximum_depth:value["maximumDepth"].as_u64().unwrap()as usize}}
fn progress(value:&serde_json::Value)->RetainedCloneProgress{RetainedCloneProgress{copied_items:value["copiedItems"].as_u64().unwrap()as usize,copied_bytes:value["copiedBytes"].as_u64().unwrap()as usize,retained_capacity_bytes:value["retainedCapacityBytes"].as_u64().unwrap()as usize,released_bytes:value["releasedBytes"].as_u64().unwrap()as usize}}

#[test]
fn original_turn_failure_work_refusal_retains_all_cause_owners_and_paid_close(){
 use semio_framework_job::{OriginalDomainProjection,OriginalReceivingPrimary,OriginalTurnPrimary,close_original_effect_step};
 use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
 let law:serde_json::Value=serde_json::from_str(include_str!("../⛽️commit/fixture.json")).unwrap();let value=|name:&str|ValueError::new(ValueRefusalKind::InvariantViolated,law[name].as_str().unwrap().to_owned());
 let progress=RetainedCloneProgress{copied_items:law["effectItems"].as_u64().unwrap()as usize,..Default::default()};
 let overrun=value("secondWork");let overrun_pointer=overrun.message.as_ptr();let primary=OriginalReceivingPrimary::from_fields(Some(value("primary")),Some(value("quote")),Some(value("allocation")),None,Some(overrun),None,None,None,None,progress);
 let mut failure=OriginalTurnFailure::from(OriginalTurnPrimary::Receiving(primary));failure.receipt_refusal=Some(value("receipt"));failure.context_refusal=Some(value("context"));let work=value("work");let second=value("secondWork");
 let primary=failure.primary_receiving().unwrap();let pointers=[primary.primary.as_ref().unwrap().message.as_ptr(),primary.quote_refusal.as_ref().unwrap().message.as_ptr(),primary.allocation_refusal.as_ref().unwrap().message.as_ptr(),failure.receipt_refusal.as_ref().unwrap().message.as_ptr(),failure.context_refusal.as_ref().unwrap().message.as_ptr(),work.message.as_ptr(),second.message.as_ptr()];
 let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||failure.with_work_refusal(work));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let failure=result.unwrap();assert_eq!(failure.work_refusal().unwrap().message.as_ptr(),pointers[5]);assert_eq!(failure.projection_key(&[],3).unwrap(),"workRefusal");assert_eq!(failure.projection_key(&[0,1],3).unwrap(),"workOverrun");assert!(matches!(failure.projection_view(&[0,1,3,1]).unwrap(),semio_framework_job::OriginalDomainView::IntrinsicText(text)if text.as_ptr()==overrun_pointer));
 let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||failure.with_work_refusal(second));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(failure,second)=result.unwrap_err();assert_eq!(second.message.as_ptr(),pointers[6]);let primary=failure.primary_receiving().unwrap();assert_eq!([primary.primary.as_ref().unwrap().message.as_ptr(),primary.quote_refusal.as_ref().unwrap().message.as_ptr(),primary.allocation_refusal.as_ref().unwrap().message.as_ptr(),failure.receipt_refusal.as_ref().unwrap().message.as_ptr(),failure.context_refusal.as_ref().unwrap().message.as_ptr(),failure.work_refusal().unwrap().message.as_ptr()],[pointers[0],pointers[1],pointers[2],pointers[3],pointers[4],pointers[5]]);assert_eq!(failure.effects,progress);
 let stock=failure_source_stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(727),Generation(3),stock,||Some(1),u64::MAX,100000);let mut close=ControlledRetirement::retain((failure,second));caller.cancel().cancel_now();for _ in 0..32768{if close.terminal_is_empty(){break}caller.turn(stock,|cx|{let demand=close.selected_demand(4096)?;let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||close_original_effect_step(cx,demand,|effect|close.step(4096,effect)));let p=result?.progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_capacity_bytes,p.released_bytes));Ok(())}).unwrap();}assert!(close.terminal_is_empty());caller.retire(stock);
}
/// 🧭️ Actual failed child accounting keeps the semantic pointer and complete overdraw refusal.
#[test]
fn original_turn_failure_debit_preserves_both_owned_causes(){
 use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
 let corpus=corpus();for row in corpus["cases"].as_array().unwrap(){let expected=progress(&row["primary"]["retainedProgress"]);let primary=ValueError::new(ValueRefusalKind::from_wire(row["primary"]["kind"].as_str().unwrap()).unwrap(),row["primary"]["message"].as_str().unwrap()).with_retained_progress(expected);let pointer=primary.message.as_ptr();let stock=failure_source_stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(71),Generation(3),stock,||Some(1),1500,32768);let mut failure=None;
  caller.turn(stock,|cx|cx.with_original_work_loan(1,10,|cx|{let result=cx.with_retained_loan(grant(&row["grant"]),|cx|{let before=cx.retained_progress();let(value,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||OriginalTurnFailure::debit_original(primary,cx));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(value.primary.message().as_ptr(),pointer);assert_eq!(value.primary.retained_progress(),expected);assert_eq!(cx.retained_progress(),before.checked_add(expected)?);assert_eq!(cx.fuel_remaining(),1);assert_eq!(value.receipt_refusal.as_ref().map(|error|error.kind.as_str()),row["expectedReceiptKind"].as_str());if let Some(error)=&value.receipt_refusal{assert_eq!(error.retained_progress(),expected)}failure=Some(value);Ok(())});assert!(result.is_ok());Ok(())})).unwrap();
  let mut owner=ControlledRetirement::new(failure.take().unwrap()).unwrap_or_else(|_|panic!("original failure retirement unsupported"));let closing=grant(&corpus["closeGrant"]);caller.cancel().cancel_now();for turn in 0..100000{if owner.terminal_is_empty(){break}caller.turn(stock,|cx|{let quote=owner.selected_demand(closing.maximum_copy_bytes)?;let funded=RetainedCloneGrant{maximum_copy_bytes:closing.maximum_copy_bytes.max(quote.copy_bytes),maximum_capacity_bytes:closing.maximum_capacity_bytes.max(quote.capacity_bytes),maximum_release_bytes:closing.maximum_release_bytes.max(quote.release_bytes),maximum_depth:closing.maximum_depth.max(quote.depth),..closing};let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(funded,|same|{let demand=owner.selected_demand(closing.maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(same,demand,|effect|owner.step(closing.maximum_copy_bytes,effect)).map(|step|step.progress())}));let effects=result?;assert_eq!((heap.requested_bytes,heap.released_bytes),(effects.retained_capacity_bytes,effects.released_bytes));assert!(turn<99999);Ok(())}).unwrap();}assert!(owner.terminal_is_empty());let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));caller.retire(stock);
 }
}

/// 🍂️ Distinct original prose survives denied retirement and every narrow funded close frontier.
#[test]
fn original_turn_failure_paid_retirement_preserves_denied_sources(){
 let corpus=corpus();for copy in corpus["copyGrants"].as_array().unwrap(){let((failure,pointers),initial)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let primary=ValueError::new(ValueRefusalKind::UnsupportedOwner,"Primary original semantic cause 源🌊");let secondary=ValueError::new(ValueRefusalKind::InvariantViolated,"Distinct original receipt refusal 源🌊");let pointers=(primary.message.as_ptr(),secondary.message.as_ptr());({let original=OriginalTurnFailure::from(primary);OriginalTurnFailure{receipt_refusal:Some(secondary),context_refusal:None,..original}},pointers)});let mut born=initial.requested_bytes;let mut freed=initial.released_bytes;let(mut owner,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ControlledRetirement::new(failure).unwrap_or_else(|_|panic!("original pair retirement unsupported")));born+=heap.requested_bytes;freed+=heap.released_bytes;assert_eq!(heap.requested_bytes,0);assert_eq!(heap.released_bytes,0);let closing=RetainedCloneGrant{maximum_copy_bytes:copy.as_u64().unwrap()as usize,..grant(&corpus["closeGrant"])};
  let mut caller=CloseCaller::new(91400);for denied in [RetainedCloneGrant{maximum_items:0,..closing},RetainedCloneGrant{maximum_depth:0,..closing}]{caller.denied(&mut owner,denied);let original=owner.original().unwrap();assert_eq!((original.primary.message().as_ptr(),original.receipt_refusal.as_ref().unwrap().message.as_ptr()),pointers);}
  for turn in 0..100000{if owner.terminal_is_empty(){break}let effects=caller.step_body(&mut owner,grant(&corpus["closeGrant"]),closing.maximum_copy_bytes);born+=effects.retained_capacity_bytes;freed+=effects.released_bytes;assert!(turn<99999,"original failure retirement blocked at copy{} demand{:?} work{}",closing.maximum_copy_bytes,owner.selected_demand(closing.maximum_copy_bytes),owner.last_turn_work())}assert!(owner.terminal_is_empty());assert_eq!(born,freed);let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 }
}

/// 🧳️ Full application diagnostics move into the same failure owner and retire every original field.
#[test]
fn original_turn_failure_preserves_full_diagnostic_custody(){
 use semio_framework_value::FromValue;
 let corpus=corpus();for copy in corpus["copyGrants"].as_array().unwrap(){
  let((failure,pointers),initial)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{
   let wire=&corpus["faultWire"];let value:semio_framework_value::DslValue=serde_json::from_value(wire["primary"].clone()).unwrap();let primary=Fault::from_value(value).unwrap();let secondary=ValueError::new(ValueRefusalKind::InvariantViolated,wire["receiptRefusal"]["message"].as_str().unwrap()).with_retained_progress(progress(&wire["receiptRefusal"]["retainedProgress"]));let pointers=(primary.message.as_ptr(),primary.code.0.as_ptr(),primary.causes.as_ptr(),primary.scope.as_ref()as *const _,secondary.message.as_ptr());
   ({let original=OriginalTurnFailure::from(primary);OriginalTurnFailure{receipt_refusal:Some(secondary),context_refusal:None,..original}},pointers)
  });
  let(mut born,mut freed)=(initial.requested_bytes,initial.released_bytes);let(mut owner,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ControlledRetirement::new(failure).unwrap_or_else(|_|panic!("original diagnostic custody unsupported")));born+=heap.requested_bytes;freed+=heap.released_bytes;let closing=RetainedCloneGrant{maximum_copy_bytes:copy.as_u64().unwrap()as usize,..grant(&corpus["closeGrant"])};
  let mut caller=CloseCaller::new(91400);for denied in[RetainedCloneGrant{maximum_items:0,..closing},RetainedCloneGrant{maximum_depth:0,..closing}]{caller.denied(&mut owner,denied);let original=owner.original().unwrap();let fault=original.primary_fault().unwrap();assert!(original.primary_value().is_none());assert_eq!((fault.message.as_ptr(),fault.code.0.as_ptr(),fault.causes.as_ptr(),fault.scope.as_ref()as *const _,original.receipt_refusal.as_ref().unwrap().message.as_ptr()),pointers);assert_eq!(fault.param("selection"),Some("face:71"));assert!(fault.retryable);assert_eq!(fault.span.as_ref().unwrap().line,3);assert_eq!(fault.source.as_ref().unwrap().offset,Some(31));assert_eq!(fault.source.as_ref().unwrap().byte,Some(93));assert_eq!(fault.source.as_ref().unwrap().depth,Some(7));assert_eq!(fault.retained_progress(),progress(&corpus["faultWire"]["primary"]["retainedProgress"]));}
  for turn in 0..100000{if owner.terminal_is_empty(){break}let effects=caller.step_body(&mut owner,grant(&corpus["closeGrant"]),closing.maximum_copy_bytes);born+=effects.retained_capacity_bytes;freed+=effects.released_bytes;assert!(turn<99999,"original failure retirement blocked at copy{} demand{:?} work{}",closing.maximum_copy_bytes,owner.selected_demand(closing.maximum_copy_bytes),owner.last_turn_work())}assert!(owner.terminal_is_empty());assert_eq!(born,freed);let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 }
}

#[test]
fn original_turn_failure_preserves_three_complete_owned_causes(){
 use semio_framework_value::FromValue;
 let corpus=corpus();for copy in [1,3,64]{
  let((failure,pointers),initial)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{
   let wire=&corpus["contextWire"];let primary=Fault::from_value(serde_json::from_value(wire["primary"].clone()).unwrap()).unwrap();
   let receipt=ValueError::new(ValueRefusalKind::from_wire(wire["receiptRefusal"]["kind"].as_str().unwrap()).unwrap(),wire["receiptRefusal"]["message"].as_str().unwrap()).with_retained_progress(progress(&wire["receiptRefusal"]["retainedProgress"]));
   let context=ValueError::new(ValueRefusalKind::from_wire(wire["contextRefusal"]["kind"].as_str().unwrap()).unwrap(),wire["contextRefusal"]["message"].as_str().unwrap()).with_retained_progress(progress(&wire["contextRefusal"]["retainedProgress"]));
   let pointers=(primary.message.as_ptr(),primary.scope.as_ref()as *const _,receipt.message.as_ptr(),context.message.as_ptr());({let original=OriginalTurnFailure::from(primary);OriginalTurnFailure{receipt_refusal:Some(receipt),context_refusal:Some(context),..original}},pointers)
  });
  let(mut born,mut freed)=(initial.requested_bytes,initial.released_bytes);let(mut owner,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ControlledRetirement::new(failure).unwrap_or_else(|_|panic!("original three-cause retirement unsupported")));born+=heap.requested_bytes;freed+=heap.released_bytes;
  let closing=RetainedCloneGrant{maximum_copy_bytes:copy,..grant(&corpus["closeGrant"])};
  let mut caller=CloseCaller::new(91400);for denied in [RetainedCloneGrant{maximum_items:0,..closing},RetainedCloneGrant{maximum_depth:0,..closing}]{caller.denied(&mut owner,denied);let held=owner.original().unwrap();let primary=held.primary_fault().unwrap();assert_eq!((primary.message.as_ptr(),primary.scope.as_ref()as *const _,held.receipt_refusal.as_ref().unwrap().message.as_ptr(),held.context_refusal.as_ref().unwrap().message.as_ptr()),pointers);assert_eq!(held.context_refusal.as_ref().unwrap().kind,ValueRefusalKind::WorkLimit);}
  for turn in 0..100000{if owner.terminal_is_empty(){break}let effects=caller.step_body(&mut owner,grant(&corpus["closeGrant"]),closing.maximum_copy_bytes);born+=effects.retained_capacity_bytes;freed+=effects.released_bytes;assert!(turn<99999,"original failure retirement blocked at copy{} demand{:?} work{}",closing.maximum_copy_bytes,owner.selected_demand(closing.maximum_copy_bytes),owner.last_turn_work())}assert!(owner.terminal_is_empty());assert_eq!(born,freed);let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 }
}

#[path="../📦️domain/🤝️closure/🧪️tests/🦀️.rs"]
mod original_closure_tests;

/// 🛬️ Full receiving causes move inline and borrow their exact original fields without a post-refusal allocation.
#[test]
fn original_turn_failure_receiving_preserves_five_owned_causes(){
 use semio_framework_job::{OriginalReceivingPrimary,OriginalDomainProjection,OriginalDomainView as V};
 use semio_framework_value_native_owned::native_decoding::NativeConstructionStepFailure;
 let corpus=corpus();let wire=&corpus["receivingWire"];let row=&wire["primary"]["original"];
 let cause=|value:&serde_json::Value|ValueError::new(ValueRefusalKind::from_wire(value["kind"].as_str().unwrap()).unwrap(),value["message"].as_str().unwrap()).with_retained_progress(progress(&value["retainedProgress"]));
 for copy in [1,3,64]{
  let((original,receipt,context,pointers),initial)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let primary=cause(&row["primary"]);let quote=cause(&row["quoteRefusal"]);let allocation=cause(&row["allocationRefusal"]);let receipt=cause(&wire["receiptRefusal"]);let context=cause(&wire["contextRefusal"]);let pointers=[primary.message.as_ptr(),quote.message.as_ptr(),allocation.message.as_ptr(),receipt.message.as_ptr(),context.message.as_ptr()];(OriginalReceivingPrimary::from_fields(Some(primary),Some(quote),Some(allocation),None,None,None,None,None,None,progress(&row["retainedProgress"])),receipt,context,pointers)});
  let(failure,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let mut failure=OriginalTurnFailure::from(NativeConstructionStepFailure{progress:original.progress,primary:Some(original),receipt_refusal:Some(receipt)});failure.context_refusal=Some(context);failure});assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
  let original=failure.primary_receiving().unwrap();assert_eq!([original.primary.as_ref().unwrap().message.as_ptr(),original.quote_refusal.as_ref().unwrap().message.as_ptr(),original.allocation_refusal.as_ref().unwrap().message.as_ptr(),failure.receipt_refusal.as_ref().unwrap().message.as_ptr(),failure.context_refusal.as_ref().unwrap().message.as_ptr()],pointers);
  let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{assert!(matches!(failure.projection_view(&[0,0]).unwrap(),V::IntrinsicText("receiving")));for(index,name)in ["primary","quoteRefusal","allocationRefusal"].iter().enumerate(){assert_eq!(failure.projection_key(&[0,1],index).unwrap(),*name);assert!(matches!(failure.projection_view(&[0,1,index,1]).unwrap(),V::IntrinsicText(message)if message.as_ptr()==pointers[index]));}assert_eq!(failure.projection_key(&[0,1],3).unwrap(),"retainedProgress");});assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
  let(mut born,mut freed)=(initial.requested_bytes,initial.released_bytes);let mut owner=ControlledRetirement::retain(failure);let closing=RetainedCloneGrant{maximum_copy_bytes:copy,..grant(&corpus["closeGrant"])};
  let mut caller=CloseCaller::new(91400);for denied in [RetainedCloneGrant{maximum_items:0,..closing},RetainedCloneGrant{maximum_depth:0,..closing}]{caller.denied(&mut owner,denied);assert_eq!(owner.original().unwrap().primary_receiving().unwrap().primary.as_ref().unwrap().message.as_ptr(),pointers[0]);}
  for turn in 0..100000{if owner.terminal_is_empty(){break}let effects=caller.step_body(&mut owner,grant(&corpus["closeGrant"]),closing.maximum_copy_bytes);born+=effects.retained_capacity_bytes;freed+=effects.released_bytes;assert!(turn<99999,"original failure retirement blocked at copy{} demand{:?} work{}",closing.maximum_copy_bytes,owner.selected_demand(closing.maximum_copy_bytes),owner.last_turn_work())}assert!(owner.terminal_is_empty());assert_eq!(born,freed);assert_eq!(semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(owner)).1,Default::default());
 }
}

/// 🧾️ One real original caller retains the cumulative copy span independently of its last primary receipt.
#[test]
fn original_turn_failure_enclosing_effects_preserve_last_primary_and_same_caller_close(){
 use semio_framework_job::{OriginalJobFixtureCaller,OriginalDomainView as V};
 let law=corpus();let row=&law["effectSpan"];let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:1048576,maximum_capacity_bytes:1048576,maximum_release_bytes:1048576,maximum_depth:4096};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(91061),Generation(7),stock,||Some(1000),1500,65536);let mut target=[0u8;24];let source=[7u8;24];
 let(mut failure,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(stock,|cx|{
  let before=cx.retained_progress();let recipient=cx.original_recipient_identity();for range in [0..8,8..17]{target[range.clone()].copy_from_slice(&source[range.clone()]);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:range.len(),..Default::default()})?;}
  target[17..].copy_from_slice(&source[17..]);let last=RetainedCloneProgress{copied_items:1,copied_bytes:7,..Default::default()};cx.consume_retained(last)?;
  let mut failure=OriginalTurnFailure::from(ValueError::literal(ValueRefusalKind::InvalidValue,"Last original semantic 源").with_retained_progress(last));let after=cx.retained_progress();failure.effects=RetainedCloneProgress{copied_items:after.copied_items.checked_sub(before.copied_items).unwrap(),copied_bytes:after.copied_bytes.checked_sub(before.copied_bytes).unwrap(),retained_capacity_bytes:after.retained_capacity_bytes.checked_sub(before.retained_capacity_bytes).unwrap(),released_bytes:after.released_bytes.checked_sub(before.released_bytes).unwrap()};assert_eq!(cx.original_recipient_identity(),recipient);Ok(failure)
 }).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(target,source);assert_eq!(failure.primary.retained_progress().copied_bytes,row["last"]["copiedBytes"].as_u64().unwrap()as usize);assert_eq!(failure.retained_progress().copied_bytes,row["whole"]["copiedBytes"].as_u64().unwrap()as usize);assert_eq!(caller.receipt(),failure.retained_progress());
 let pointer=failure.primary.message().as_ptr();let projected=semio_framework_job::project_original_turn_failure(&failure,&[1,1]).unwrap();assert!(matches!(projected,V::IntrinsicNumber(semio_framework_value::Number::UInt(24))));assert_eq!(failure.primary.message().as_ptr(),pointer);
 failure.receipt_refusal=Some(ValueError::literal(ValueRefusalKind::InvariantViolated,"Distinct original receipt refusal"));failure.context_refusal=Some(ValueError::literal(ValueRefusalKind::WorkLimit,"Distinct original context refusal"));
 let mut owner=ControlledRetirement::retain(failure);for _ in 0..100000{if owner.terminal_is_empty(){break}caller.turn(stock,|cx|{let demand=owner.next_demand(7)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(7,effect))?;Ok(())}).unwrap();}assert!(owner.terminal_is_empty());caller.retire(stock);
}

/// 🎟️ Original typed Box custody preserves exact physical backing under every denial.
fn assert_original_diagnostic_box<T:semio_framework_value::retirement::RetireOwned>(make:impl Fn()->Box<T>,law:&serde_json::Value){
 use semio_framework_value::retirement::{RetireOwned,original_box::BoxOriginal};
 use semio_framework_value_testing_allocator::{observe_retirement_allocations,refuse_one_allocation_on_this_thread};
 let grant=grant(&law["grant"]);let mut bank=semio_framework_value_testing_effect_bank::EffectBank::new(semio_framework_value_testing_effect_bank::Wallet::new(failure_source_stock(),u64::MAX));
 let(params,initial)=semio_framework_trace::observe_heap_allocations_on_this_thread(&make);
 assert!(!initial.overflowed);let mut original=Some(BoxOriginal::from_original(params));let pointer=original.as_ref().unwrap().identity();let demand=original.as_ref().unwrap().get().boxed_original_demands().unwrap().unwrap();assert_eq!(demand.copy_bytes,0);let quote=original.as_ref().unwrap().get().boxed_original_work_demand().unwrap().unwrap();
 for axis in ["items","capacity","depth"]{let mut denied=grant;match axis{"items"=>denied.maximum_items=0,"capacity"=>denied.maximum_capacity_bytes=demand.capacity_bytes-1,_=>denied.maximum_depth=0}let(turn,heap)=observe_retirement_allocations(||bank_outcome(&mut bank,denied,quote,|effect|<T as RetireOwned>::boxed_original_retirement(&mut original,effect)));assert!(turn.result.unwrap().is_none());assert_eq!(turn.work,0);assert_eq!(heap,(0,0));assert_eq!(original.as_ref().unwrap().identity(),pointer);}
 let mut refused=0;let(turn,heap)=observe_retirement_allocations(||bank_outcome(&mut bank,grant,quote,|effect|{let(turn,count)=refuse_one_allocation_on_this_thread(||<T as RetireOwned>::boxed_original_retirement(&mut original,effect));refused=count;turn}));assert_eq!(refused,1);assert_eq!(heap,(0,0));assert_eq!(turn.work,1);assert!(matches!(turn.result,Err(error)if error.kind==ValueRefusalKind::AllocationFailed));assert_eq!(original.as_ref().unwrap().identity(),pointer);
 let whole=unsafe{original.as_mut().unwrap().take_whole()};let shell=unsafe{original.as_mut().unwrap().release_empty(grant)};assert_eq!(shell.released_bytes,BoxOriginal::<T>::allocation_bytes());drop(original.take());
 let mut caller=CloseCaller::new(91402);let mut payload=ControlledRetirement::retain(Box::new(whole));for _ in 0..law["maximumTurns"].as_u64().unwrap(){if payload.terminal_is_empty(){break}caller.step(&mut payload,grant);}assert!(payload.terminal_is_empty());drop(payload);
 let(params,initial)=semio_framework_trace::observe_heap_allocations_on_this_thread(&make);assert!(!initial.overflowed);let mut owner=ControlledRetirement::retain(params);let mut born=initial.requested_bytes;let mut released=initial.released_bytes;
 for turn in 0..law["maximumTurns"].as_u64().unwrap(){if owner.terminal_is_empty(){break}let demand=owner.selected_demand(grant.maximum_copy_bytes).unwrap();for axis in ["items","release","depth"]{if axis=="release"&&demand.release_bytes==0{continue}let mut denied=grant;match axis{"items"=>denied.maximum_items=0,"release"=>denied.maximum_release_bytes=demand.release_bytes-1,_=>denied.maximum_depth=0}caller.denied(&mut owner,denied);}
  let p=caller.step(&mut owner,grant);born+=p.retained_capacity_bytes;released+=p.released_bytes;assert!(turn+1<law["maximumTurns"].as_u64().unwrap());
 }assert!(owner.terminal_is_empty());let(_,heap)=observe_retirement_allocations(||drop(owner));assert_eq!(heap,(0,0));assert_eq!(born,released);
}
fn diagnostic_box_law()->serde_json::Value{let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/params-box.json")).unwrap();let schema:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/params-box.schema.json")).unwrap();for(key,value)in law.as_object().unwrap(){assert_eq!(&schema["properties"][key]["const"],value)}law}
/// 🎟️ Real boxed parameters close their individual String, row, Vec and original shell allocations.
#[test]
fn original_fault_params_box_has_fallible_zero_copy_custody_and_exact_backing_close(){let law=diagnostic_box_law();for row in law["cases"].as_array().unwrap(){assert_original_diagnostic_box(||Box::new(semio_framework_diagnostic::FaultParams(row.as_array().unwrap().iter().map(|pair|(pair[0].as_str().unwrap().to_owned(),pair[1].as_str().unwrap().to_owned())).collect())),&law)}}
/// 🎯️ Each original scope field transfers once before the same original Box can release.
#[test]
fn original_fault_scope_box_has_fallible_zero_copy_custody_and_exact_backing_close(){let law=diagnostic_box_law();for row in law["scopeCases"].as_array().unwrap(){assert_original_diagnostic_box(||Box::new(semio_framework_diagnostic::FaultScope{plugin_id:row["pluginId"].as_str().map(str::to_owned),app_id:row["appId"].as_str().map(str::to_owned),instance_id:row["instanceId"].as_str().map(str::to_owned),module:row["module"].as_str().map(str::to_owned),body_key:row["bodyKey"].as_str().map(str::to_owned)}),&law)}}

#[test]fn receiving_projection_preserves_complete_allocation_and_paid_original_close(){
 use semio_framework_job::{OriginalJobFixtureCaller,OriginalDomainProjection,OriginalDomainView as V,OriginalReceivingPrimary,close_original_effect_step};
 use semio_framework_value::{RetainedWorkOutcome,retained_clone::{RetainedCloneClose,RetainedCloneStep}};
 use semio_framework_value_retained_clone::NativeAllocationFailure;
 use semio_framework_value_native_owned::native_decoding::NativeDecodeAllocationOutcome;
 let law=corpus();let row=&law["receivingComposite"];let make=|v:&serde_json::Value|ValueError::new(ValueRefusalKind::from_wire(v["kind"].as_str().unwrap()).unwrap(),v["message"].as_str().unwrap().to_owned()).with_retained_progress(progress(&v["retainedProgress"]));
 let((failure,pointers),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let allocation_error=make(&row["allocationFailure"]["forwardedPost"]);let native_error=make(&row["receiptRefusal"]);let receipt=make(&row["receiptRefusal"]);let pointers=[allocation_error.message.as_ptr(),native_error.message.as_ptr(),receipt.message.as_ptr()];let mut allocation=NativeAllocationFailure::default();allocation.forwarded_post=Some(allocation_error.into());allocation.progress.admitted_bytes=5;let native=NativeDecodeAllocationOutcome{request:None,admitted:true,primary:None,quote_refusal:Some(native_error.into()),extent_refusal:None,settlement_refusal:None,actual:Some(0)};let original=OriginalReceivingPrimary::from_fields(None,None,None,None,None,None,Some(allocation),Some(native),Some(receipt),progress(&row["retainedProgress"]));(OriginalTurnFailure::from(semio_framework_value_native_owned::native_decoding::NativeConstructionStepFailure{progress:original.progress,primary:Some(original),receipt_refusal:None}),pointers)});let(mut born,mut released)=(heap.requested_bytes,heap.released_bytes);
 let(_,witness)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let v=Vec::<u8>::with_capacity(73);std::hint::black_box(&v);drop(v)});assert_eq!((witness.requested_bytes,witness.released_bytes),(73,73));
 let(_,projection)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{assert_eq!(failure.projection_key(&[0,1],0).unwrap(),"allocationFailure");assert_eq!(failure.projection_key(&[0,1],1).unwrap(),"nativeAllocation");assert_eq!(failure.projection_key(&[0,1],2).unwrap(),"receiptRefusal");for(path,pointer)in [(&[0,1,0,6,1][..],pointers[0]),(&[0,1,1,4,1][..],pointers[1]),(&[0,1,2,1][..],pointers[2])]{assert!(matches!(failure.projection_view(path).unwrap(),V::IntrinsicText(text)if text.as_ptr()==pointer));}assert!(matches!(failure.projection_view(&[0,1,1,7]).unwrap(),V::IntrinsicNumber(semio_framework_value::Number::UInt(0))));});assert_eq!((projection.requested_bytes,projection.released_bytes),(0,0));
 let stock=failure_source_stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(91063),Generation(7),stock,||Some(1),100000,100000);born+=caller.born_bytes();let mut original=Some(failure);let mut retirement=RetainedCloneClose::default();caller.cancel().cancel_now();for turn in 0..100000{if original.is_none()&&retirement.is_empty(){break}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(stock,|cx|{let body=cx.retained_grant().maximum_copy_bytes;let demand=retirement.next_owner_demands::<OriginalTurnFailure>(original.is_some(),&None,body)?;close_original_effect_step(cx,demand,|effect|{if !retirement.is_empty(){return retirement.step_granted(body,effect).map_err(semio_framework_job::OriginalTurnPrimary::from)}let turn=retirement.begin_granted(&mut original,effect);semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{work:turn.work,result:turn.result.map_err(semio_framework_job::OriginalTurnPrimary::from).map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default())))})})?;Ok(())}));result.unwrap();let receipt=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<99999)}assert!(original.is_none()&&retirement.is_empty());released+=caller.retire(stock);assert_eq!(born,released);
}

#[test]fn retained_retirement_allocation_is_not_projected_without_its_original_vault(){use semio_framework_job::project_original_retirement_failure;use semio_framework_value_retained_clone::{NativeAllocationRefusal,NativeAllocationRefusalVault,OriginalRetirementFailure};let mut vault=NativeAllocationRefusalVault::default();let original=ValueError::new(ValueRefusalKind::Canceled,"original retained job allocation".to_owned());let pointer=original.message.as_ptr();let handle=vault.retain(original).unwrap();let retirement=OriginalRetirementFailure::from_allocation_refusal(NativeAllocationRefusal::Retained(handle));let(projected,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||project_original_retirement_failure(&retirement,&[]));let error=match projected{Err(error)=>error,Ok(_)=>panic!("unresolved original handle projected")};assert_eq!(error.kind,ValueRefusalKind::UnsupportedOwner);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(_,_,_,allocation,child,progress_override)=retirement.into_parts();assert!(child.is_none()&&progress_override.is_none());let NativeAllocationRefusal::Retained(handle)=allocation.unwrap() else{unreachable!()};let original=vault.take(handle).unwrap();assert_eq!(original.message.as_ptr(),pointer);let stock=grant(&corpus()["closeGrant"]);let mut caller=CloseCaller::new(91401);for value in [error,original]{let mut owner=ControlledRetirement::retain(value);for turn in 0..100000{if owner.terminal_is_empty(){break}caller.step(&mut owner,stock);assert!(turn<99999)}assert!(owner.terminal_is_empty())}}
#[test]
fn cancelled_domain_cause_is_captured_and_published_only_in_actual_retirement(){
 use semio_framework_job::{OriginalDomainReservation,admit_original_domain_failure};use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
 fn funded(caller:&mut OriginalJobFixtureCaller,grant:RetainedCloneGrant,body:impl FnOnce(&mut StepContext<'_>)->Result<(),OriginalTurnFailure>){let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,body));result.unwrap();let receipt=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));}
 let stock=failure_source_stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(73),Generation(3),stock,||Some(1000),1500,32768);let mut foreign=OriginalJobFixtureCaller::admit(OperationId(73),Generation(3),stock,||Some(1000),1500,32768);let mut reservation=OriginalDomainReservation::<DomainFixture>::new();let mut original=Some(DomainFixture{code:String::new(),message:String::new(),operand:73,retained:Default::default()});let mut published=None;
 caller.cancel().cancel_now();funded(&mut caller,stock,|cx|{let before=cx.retained_progress();assert!(!reservation.prepare(cx)?);assert_eq!(cx.retained_progress(),before);assert!(cx.with_original_retirement(|cx|reservation.prepare(cx))?);let mut ran=false;assert!(cx.with_original_retirement(|cx|reservation.with_body(cx,|_,_|{ran=true;Ok(())}))?.is_none());assert!(!ran);assert!(!reservation.capture_original(cx,||original.take().unwrap())?);assert!(original.is_some());assert!(cx.with_original_retirement(|cx|reservation.capture_original(cx,||original.take().unwrap()))?);assert!(admit_original_domain_failure(&mut reservation,cx)?.is_none());assert!(reservation.pending_original().is_some());Ok(())});
 let frame=reservation.allocation_identity();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||foreign.turn(stock,|cx|cx.with_original_retirement(|cx|admit_original_domain_failure(&mut reservation,cx))));assert!(matches!(result,Err(error)if error.primary_value().is_some_and(|error|error.kind==ValueRefusalKind::InvariantViolated)));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(foreign.receipt(),RetainedCloneProgress::default());assert_eq!(reservation.allocation_identity(),frame);assert_eq!(reservation.pending_original().unwrap().operand,73);foreign.retire(stock);
 funded(&mut caller,stock,|cx|{published=cx.with_original_retirement(|cx|admit_original_domain_failure(&mut reservation,cx))?;assert!(reservation.terminal_is_empty());Ok(())});
 let mut closing=Some(ControlledRetirement::retain(published.take().unwrap()));for turn in 0..10000{if closing.as_ref().unwrap().terminal_is_empty(){break}funded(&mut caller,stock,|cx|cx.with_original_retirement(|cx|{let owner=closing.as_mut().unwrap();semio_framework_job::close_original_effect_step(cx,owner.selected_demand(stock.maximum_copy_bytes)?,|effect|owner.step(stock.maximum_copy_bytes,effect))?;Ok(())}));assert!(turn<9999)}assert!(closing.as_ref().unwrap().terminal_is_empty());drop(closing.take());caller.retire(stock);
}

#[test]
fn typed_native_frame_projection_borrows_the_original_output() {
 use semio_framework_job_failure::{OriginalDomainView, OriginalNativeFrameOutcome, OriginalNativeFrameSource, OriginalNativeFrameStatus, OriginalTurnPrimary, key_original_turn_failure, project_original_turn_failure};
 use semio_framework_value::RetainedWorkOutcome;
 use semio_framework_value_native_owned::native_decoding::NativeCallFailure;
 let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️fixtures/🛬️native-source/🔣️.json")).unwrap();
 for row in fixture["typedCases"].as_array().unwrap() {
  let output = OriginalNativeFrameOutcome::from(RetainedWorkOutcome { result: Ok(OriginalNativeFrameStatus::Idle), work: 3 });
  let call = if row["callSucceeded"] == true { Ok(output) } else { Err(NativeCallFailure {
   output: (row["outputPresent"] == true).then_some(output),
   operation: None, context: None, receipt_refusal: None,
  }) };
  let value=|key:&str|row[key].as_str().map(|message|ValueError::new(ValueRefusalKind::InvariantViolated,message.to_owned()));
  let source = OriginalNativeFrameSource { call, source_refusal: None, scope_refusal: value("scopeRefusal"), observation_refusal: value("observationRefusal"), settlement_refusal: value("settlementRefusal") };
  let failure = OriginalTurnFailure::from(OriginalTurnPrimary::NativeFrameSource(source));
  let keys = row["expectedKeys"].as_array().unwrap();
  for (index, key) in keys.iter().enumerate() {
   assert_eq!(key_original_turn_failure(&failure, &[0, 1], index).unwrap(), key.as_str().unwrap());
  }
  if let Some(index) = keys.iter().position(|key| key.as_str() == Some("outcome")) {
   assert!(matches!(project_original_turn_failure(&failure, &[0, 1, index, 0]).unwrap(), OriginalDomainView::IntrinsicText("idle")));
   assert!(matches!(project_original_turn_failure(&failure, &[0, 1, index, 1]).unwrap(), OriginalDomainView::IntrinsicNumber(semio_framework_value::Number::UInt(3))));
  }
  assert!(key_original_turn_failure(&failure, &[0, 1], keys.len()).is_err());
 }
}

#[test]
fn native_source_original_projection_keeps_all_independent_causes(){
 use semio_framework_job::{OriginalNativeReceivingOutcome,OriginalTurnPrimary,OriginalJobFixtureCaller,key_original_turn_failure};
 use semio_framework_value_native_owned::native_decoding::NativeCallFailure;
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../🧪️fixtures/🛬️native-source/🔣️.json")).unwrap();
 for (index,case) in corpus["cases"].as_array().unwrap().iter().enumerate(){
  let value=|key:&str|case[key].as_str().map(|message|ValueError::new(ValueRefusalKind::InvariantViolated,message.to_owned()));
  let call=if case["callSucceeded"].as_bool().unwrap(){Ok(())}else{Err(NativeCallFailure{output:case["outputPresent"].as_bool().unwrap().then_some(()),operation:value("operation"),context:value("context"),receipt_refusal:value("receiptRefusal")})};
  let original=OriginalNativeReceivingOutcome{call,source_refusal:value("sourceRefusal"),scope_refusal:value("scopeRefusal"),observation_refusal:value("observationRefusal"),settlement_refusal:value("settlementRefusal")};
  let original=if original.is_refused(){original.into_result().unwrap_err()}else{original};
  let failure=OriginalTurnFailure::from(OriginalTurnPrimary::NativeSource(original));
  let expected=case["expectedKeys"].as_array().unwrap();
  for (ordinal,key) in expected.iter().enumerate(){assert_eq!(key_original_turn_failure(&failure,&[0,1],ordinal).unwrap(),key.as_str().unwrap());}
  assert!(key_original_turn_failure(&failure,&[0,1],expected.len()).is_err());
  let stock=failure_source_stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(91200+index as u64),Generation(7),stock,||Some(1),u64::try_from(stock.maximum_copy_bytes).unwrap(),u64::try_from(stock.maximum_items).unwrap());
  let mut owner=ControlledRetirement::retain(failure);
  for _ in 0..stock.maximum_items{if owner.terminal_is_empty(){break}caller.turn(stock,|cx|{let demand=owner.next_demand(7)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(7,effect))?;Ok(())}).unwrap();}
  assert!(owner.terminal_is_empty());caller.retire(stock);
 }
}

#[test]
fn retirement_native_scope_retains_original_owners_together(){
 use semio_framework_job::{OriginalNativeReceivingOutcome,OriginalTurnPrimary,OriginalJobFixtureCaller,key_original_turn_failure};
 use semio_framework_job_failure::OriginalRetirementNativeReceivingPrimary;
 use semio_framework_value_native_owned::native_decoding::NativeCallFailure;
 let error=|message:&str|ValueError::new(ValueRefusalKind::InvariantViolated,message.to_owned());
 let original=OriginalNativeReceivingOutcome{call:Err(NativeCallFailure{output:Some(()),operation:Some(error("operation")),context:None,receipt_refusal:None}),source_refusal:Some(error("source")),scope_refusal:Some(error("scope")),observation_refusal:Some(error("observation")),settlement_refusal:Some(error("settlement"))};
 let retirement=semio_framework_value::OriginalRetirementFailure::from_primary(error("retirement"));
 let failure=OriginalTurnFailure::from(OriginalTurnPrimary::RetirementNativeReceiving(OriginalRetirementNativeReceivingPrimary{retirement,receiving:original}));
 assert_eq!(key_original_turn_failure(&failure,&[0,1],0).unwrap(),"retirement");assert_eq!(key_original_turn_failure(&failure,&[0,1],1).unwrap(),"receiving");
 for (i,key) in ["callSucceeded","outputPresent","operation","sourceRefusal","scopeRefusal","observationRefusal","settlementRefusal"].into_iter().enumerate(){assert_eq!(key_original_turn_failure(&failure,&[0,1,1],i).unwrap(),key);}
 let stock=failure_source_stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(91399),Generation(7),stock,||Some(1),u64::try_from(stock.maximum_copy_bytes).unwrap(),u64::try_from(stock.maximum_items).unwrap());let mut owner=ControlledRetirement::retain(failure);
 for _ in 0..stock.maximum_items{if owner.terminal_is_empty(){break}caller.turn(stock,|cx|{let demand=owner.next_demand(7)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(7,effect))?;Ok(())}).unwrap();}
 assert!(owner.terminal_is_empty());caller.retire(stock);
}

#[test]
fn native_retirement_source_projection_keeps_child_and_source_together(){
 use semio_framework_job::{OriginalNativeReceivingOutcome,OriginalTurnPrimary,OriginalJobFixtureCaller,key_original_turn_failure};
 use semio_framework_value::native_decoding::OriginalReceivingPrimary;use semio_framework_value_native_owned::native_decoding::NativeCallFailure;
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../🧪️fixtures/🛬️native-source/🔣️.json")).unwrap();
 for (index,case) in corpus["retirementCases"].as_array().unwrap().iter().enumerate(){
  let value=|key:&str|case[key].as_str().map(|message|ValueError::new(ValueRefusalKind::InvariantViolated,message.to_owned()));
  let child=if case["childSucceeded"].as_bool().unwrap(){Ok(())}else{Err(OriginalReceivingPrimary::from(value("childReceiving").unwrap()))};
  let call=if case["callSucceeded"].as_bool().unwrap(){Ok(child)}else{Err(NativeCallFailure{output:case["outputPresent"].as_bool().unwrap().then_some(child),operation:value("operation"),context:value("context"),receipt_refusal:value("receiptRefusal")})};
  let original=OriginalNativeReceivingOutcome{call,source_refusal:value("sourceRefusal"),scope_refusal:value("scopeRefusal"),observation_refusal:value("observationRefusal"),settlement_refusal:value("settlementRefusal")};
  let failure=OriginalTurnFailure::from(OriginalTurnPrimary::NativeRetirementSource(original));
  let expected=case["expectedKeys"].as_array().unwrap();for (ordinal,key) in expected.iter().enumerate(){assert_eq!(key_original_turn_failure(&failure,&[0,1],ordinal).unwrap(),key.as_str().unwrap());}
  assert!(key_original_turn_failure(&failure,&[0,1],expected.len()).is_err());
  let stock=failure_source_stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(91300+index as u64),Generation(7),stock,||Some(1),u64::try_from(stock.maximum_copy_bytes).unwrap(),u64::try_from(stock.maximum_items).unwrap());
  let mut owner=ControlledRetirement::retain(failure);
  for _ in 0..stock.maximum_items{if owner.terminal_is_empty(){break}caller.turn(stock,|cx|{let demand=owner.next_demand(7)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(7,effect))?;Ok(())}).unwrap();}
  assert!(owner.terminal_is_empty());caller.retire(stock);
 }
}

/// 🧳️ An unpaid fault moves intact; paid and combined failures keep their original owners.
#[test]
fn owned_plain_refusal_moves_only_unpaid_fault_and_retires_each_owner() {
 use semio_framework_value::FromValue;
 let cases:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/plain-refusal.json")).unwrap();
 let wire=corpus()["faultWire"]["primary"].clone();
 for row in cases.as_array().unwrap() {
  let name=row["name"].as_str().unwrap();
  let primary_progress=progress(&row["primaryProgress"]);
  let fault=Fault::from_value(serde_json::from_value(wire.clone()).unwrap()).unwrap().with_retained_progress(primary_progress);
  let pointers=(fault.message.as_ptr(),fault.code.0.as_ptr(),fault.causes.as_ptr());
  let mut failure=OriginalTurnFailure::from(fault);
  failure.effects=progress(&row["effects"]);
  let secondary=|name:&str|ValueError::new(ValueRefusalKind::InvariantViolated,name.to_owned());
  match row["secondary"].as_str().unwrap() {
   "receipt"=>failure.receipt_refusal=Some(secondary("receipt")),
   "context"=>failure.context_refusal=Some(secondary("context")),
   "work"=>failure.work_refusal=Some(secondary("work")),
   "none"=>{},
   _=>panic!("invalid fixture case"),
  }
  let refusal_pointer=failure.receipt_refusal.as_ref().or(failure.context_refusal.as_ref()).or(failure.work_refusal.as_ref()).map(|x|x.message.as_ptr());
  let borrowed=failure.plain_refusal().is_some();
  assert_eq!(borrowed,row["borrowedPlain"].as_bool().unwrap(),"{name}");
  let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||failure.into_plain_refusal());
  assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0),"{name}");
  let failure=match result {
   Ok(fault)=>{
    assert!(row["ownedPlain"].as_bool().unwrap(),"{name}");
    assert_eq!((fault.message.as_ptr(),fault.code.0.as_ptr(),fault.causes.as_ptr()),pointers);
    assert_eq!(fault.param("selection"),Some("face:71"));
    assert!(fault.retryable);assert_eq!(fault.span.as_ref().unwrap().line,3);
    OriginalTurnFailure::from(fault)
   }
   Err(failure)=>{
    assert!(!row["ownedPlain"].as_bool().unwrap(),"{name}");
    let fault=failure.primary_fault().unwrap();
    assert_eq!((fault.message.as_ptr(),fault.code.0.as_ptr(),fault.causes.as_ptr()),pointers);
    assert_eq!(fault.retained_progress(),primary_progress);
    assert_eq!(failure.effects,progress(&row["effects"]));
    assert_eq!(failure.receipt_refusal.as_ref().or(failure.context_refusal.as_ref()).or(failure.work_refusal.as_ref()).map(|x|x.message.as_ptr()),refusal_pointer);
    assert_eq!(fault.param("selection"),Some("face:71"));assert!(fault.retryable);
    failure
   }
  };
  let mut owner=ControlledRetirement::retain(failure);
  let mut caller=CloseCaller::new(91500);
  for turn in 0..100000 {
   if owner.terminal_is_empty(){break}
   caller.step_body(&mut owner,failure_source_stock(),4096);
   assert!(turn<99999,"{name}: paid close stalled");
  }
  assert!(owner.terminal_is_empty(),"{name}");
 }
}
