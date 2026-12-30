//! 🧪️ Original paged file to paid Vec and genuine incremental typed JSON receive.
use super::*;
use semio_framework_job::{default_now_us,Generation,OperationId,OriginalJobFixtureCaller,receive_original_receiving_work};
use semio_framework_pack_json::original_receiving::JsonTypedOutputBudget;
use semio_framework_pack_json::{retained_alias,ArtifactCanonicalJsonTree,JsonInputPolicy,OriginalJsonReceiving};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory,FactoryAuthority,FactoryOwnedRetirement,OwnedValueRetirementFactory,RetainedCloneGrant,RetainedWorkPoll,retained_clone::{RetainedOwnedProjection,RetainedCloneSourceAdmission},native_decoding::{NativeReceivingEffect,NativeReceivingEffectPoll},OriginalRetirementFailure};
use std::sync::Arc;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:65536,maximum_capacity_bytes:1048576,maximum_release_bytes:1048576,maximum_depth:128}}
fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:usize::MAX/4,maximum_copy_bytes:usize::MAX/4,maximum_capacity_bytes:usize::MAX/4,maximum_release_bytes:usize::MAX/4,maximum_depth:128}}
#[derive(Clone,Copy,PartialEq,Eq)] enum Scenario { Success, Malformed, Cancelled, CancelledReady, HostHandoff, OutputLimit }
#[test] fn paged_copy_feeds_funded_incremental_typed_json_receiver(){run(Scenario::Success)}
#[test] fn malformed_json_is_refused_and_every_owner_closes(){run(Scenario::Malformed)}
#[test] fn cancellation_during_parse_closes_every_owner(){run(Scenario::Cancelled)}
#[test] fn cancellation_after_parse_retires_unclaimed_typed_value(){run(Scenario::CancelledReady)}
#[test] fn host_owned_handoff_retires_value_and_receiver_factory(){run(Scenario::HostHandoff)}
#[test] fn typed_output_limit_refuses_before_owned_handoff(){run(Scenario::OutputLimit)}
fn run(scenario:Scenario){
 let law: serde_json::Value = serde_json::from_str(include_str!("typed-output-budget.json")).unwrap();
 let text = law["fragment"].as_str().unwrap().repeat(law["repetitions"].as_u64().unwrap() as usize);
 let mut json=serde_json::to_vec(&text).unwrap();if scenario==Scenario::Malformed{json.push(b'!');}assert!(json.len()>50000);
 let mut input=Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(Bytes::try_from_slice(&json).unwrap()));
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(993),Generation(1),stock(),default_now_us,u64::MAX,u64::MAX);caller.retain_dispatch().unwrap();let mut copy=LayoutPagedCopy::new(2*1024*1024);
 for _ in 0..100000{if caller.turn(grant(),|cx|copy.step(&mut input,cx)).unwrap(){break}}assert_eq!(copy.copied_bytes(),json.len());
 let mut bytes=None;for _ in 0..1000{if bytes.is_some(){break}caller.turn(grant(),|cx|copy.take(&mut bytes,cx)).unwrap();}assert_eq!(bytes.as_deref(),Some(json.as_slice()));
 let mut admission:Option<RetainedCloneSourceAdmission<Vec<u8>,Vec<u8>>>=None;let mut source:Option<RetainedCloneSource<Vec<u8>>>=None;let mut projection:Option<RetainedOwnedProjection<Vec<u8>>>=None;
 for _ in 0..10000{if projection.is_some(){break}caller.turn(grant(),|cx|{
  if admission.is_none()&&source.is_none(){if !paid_turn(cx,size_of::<Option<RetainedCloneSourceAdmission<Vec<u8>,Vec<u8>>>>()+size_of::<Option<Vec<u8>>>(),false)?{return Ok(())}admission=Some(RetainedCloneSource::admission_owned(bytes.take().unwrap(),()));return Ok(())}
  if let Some(owner)=admission.as_mut(){if owner.terminal_is_empty(){if paid_turn(cx,size_of::<Option<RetainedCloneSourceAdmission<Vec<u8>,Vec<u8>>>>(),false)?{admission=None}return Ok(())}let g=cx.retained_grant();let Some((turn,work))=cx.with_original_effect(g,|_,effect|match owner.phase(){"projectionStart"=>owner.project_owned(effect),"ready"=>owner.take_output(&mut source,effect),_=>owner.advance(effect)})? else{return Ok(())};receive_original_retained_work(cx,RetainedWorkOutcome{result:turn.result,work})?;return Ok(())}
  let value=source.as_ref().unwrap().try_borrow()?;let g=cx.retained_grant();let Some((result,work))=cx.with_original_effect(g,|_,effect|{let Some((alias,p))=retained_alias(value,effect)? else{return Ok(RetainedCloneStep::Progress(Default::default()))};projection=Some(alias);Ok(RetainedCloneStep::Complete(p))})? else{return Ok(())};receive_original_retained_work(cx,RetainedWorkOutcome::<_,ValueError>{result,work})?;Ok(())
 }).unwrap();}assert!(projection.is_some());
 type Factory=OwnedValueRetirementFactory<String>;let mut factory:Option<Arc<dyn ArtifactOwnedValueRetirementFactory<String>>>=None;
 for _ in 0..1000{if factory.is_some(){break}caller.turn(grant(),|cx|{use semio_framework_value::retirement::allocation_return::{admit_shared_allocation,shared_allocation_value_demand,shared_allocation_work_demand};let mut d=shared_allocation_value_demand::<Factory>()?;d.copy_bytes+=size_of::<Option<Arc<dyn ArtifactOwnedValueRetirementFactory<String>>>>();let g=cx.retained_grant();if !retained_clone_grant_admits(g,d){return Ok(())}let Some((result,work))=cx.with_original_effect(g,|_,effect|{if !effect.performed(shared_allocation_work_demand())?{return Ok(RetainedCloneStep::Progress(Default::default()))}let(owner,mut p)=admit_shared_allocation(Factory::default(),g,effect.actual()).result.map_err(|(error,_)|error)?;p.copied_bytes=d.copy_bytes;factory=Some(owner);Ok(RetainedCloneStep::Complete(p))})? else{return Ok(())};receive_original_retained_work(cx,RetainedWorkOutcome::<_,ValueError>{result,work})?;Ok(())}).unwrap();}assert!(factory.is_some());
 let mut decoder=caller.receipted_decoder(grant());let mut receiver=None;
 for _ in 0..1000{if receiver.is_some(){break}caller.turn_with_decoder(grant(),&mut decoder,|cx|{let d=OriginalJsonReceiving::<String>::constructor_demand();let mut scope=None;let mut progress=None;let ran=cx.with_native_receiving_work(&mut scope,d,|native,offered,_|{let wire=projection.take().unwrap();match OriginalJsonReceiving::admit(wire,factory.as_ref().unwrap(),b"",|v:&String|v as &dyn ArtifactCanonicalJsonTree,JsonInputPolicy::WellFormed,native,offered){Ok((owner,p))=>{receiver=Some(owner);progress=Some(p);Ok(())},Err((error,wire))=>{projection=Some(wire);Err(error)}}})?;if ran{scope.unwrap().into_result()?;cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(),progress.unwrap())?;cx.consume_fuel(1)}Ok(())}).unwrap();}
 let mut receiver=receiver.unwrap();
 let limit_key = if scenario == Scenario::OutputLimit { "refusedMaximumBytes" } else { "admittedMaximumBytes" };
 let limit = law[limit_key].as_u64().unwrap() as usize;
 let mut budget = JsonTypedOutputBudget::new(limit);
 let mut last_output_charge = 0;
 let mut turns=0;let mut failure=None;let mut cancelled=false;
 while !receiver.ready(){
  assert!(receiver.ready_output().unwrap().is_none());
  if scenario==Scenario::Cancelled&&turns>=3&&receiver.phase==semio_framework_pack_json::original_receiving::Phase::Parse{caller.cancel().cancel_now();cancelled=true;break}
  let stage = receiver.phase;
  turns+=1;assert!(turns<100000);let step=caller.turn_with_decoder(grant(),&mut decoder,|cx|{let body=cx.retained_grant().maximum_copy_bytes;let d=receiver.demands(body)?;let mut scope=None;let mut turn=None;let ran=cx.with_native_receiving_work(&mut scope,d,|native,offered,work|{let witness=native.source_witness()?;turn=Some(budget.advance(&mut receiver,native,witness,body,work,offered));Ok(())})?;if ran{scope.unwrap().into_result()?;match turn.unwrap(){RetainedWorkPoll::Pending{work}=>cx.consume_work(work),RetainedWorkPoll::Complete(turn)=>{receive_original_receiving_work(cx,turn)?;}}}Ok(())});
  let charged = budget.admitted_output_bytes();
  assert!(last_output_charge <= charged && charged <= limit);
  last_output_charge = charged;
  if let Err(error)=step {
   if scenario == Scenario::OutputLimit {
    assert_eq!(stage, semio_framework_pack_json::original_receiving::Phase::Receive);
    assert_eq!(error.primary.message(), "native decoding ownership exceeds caller limit");
   } else { assert!(scenario==Scenario::Malformed,"unexpected receiving failure: {error:?}"); }
   failure=Some(error);
   break;
  }
 }
 if receiver.ready(){
  assert!(budget.admitted_output_bytes() >= text.len());
  assert_eq!(receiver.ready_output().unwrap().unwrap().get(), &text);
 }else{
  assert!(receiver.ready_output().unwrap().is_none());
 }
 if scenario==Scenario::CancelledReady{assert!(receiver.ready());caller.cancel().cancel_now();}
 assert!(turns>1);if matches!(scenario, Scenario::Malformed | Scenario::OutputLimit){assert!(failure.is_some())}if scenario==Scenario::Cancelled{assert!(cancelled&&!receiver.ready())}
 let mut host_value=None;
 if scenario==Scenario::HostHandoff {
  let mut validation_binding = None;
  caller.turn_with_decoder(grant(), &mut decoder, |cx| {
   let borrow = receiver.ready_output()?.unwrap();
   let Some((turn, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| borrow.bind(&mut validation_binding, effect))? else {
    panic!("retained ready output did not issue validation effect")
   };
   receive_original_retained_work(cx, RetainedWorkOutcome {
    result: turn.result.map(|progress| RetainedCloneStep::Complete(progress.unwrap_or_default())),
    work,
   })?;
   assert!(receiver.ready_output()?.unwrap().matches_binding(validation_binding.as_ref().unwrap()));
   Ok(())
  }).unwrap();
  caller.retirement_turn(grant(), |cx| {
   use semio_framework_value::retained_clone::RetainedCloneBinding;
   let body = cx.retained_grant().maximum_copy_bytes;
   close_original_effect_step(cx, RetainedCloneBinding::close_demand(&validation_binding, body)?, |effect| {
    RetainedCloneBinding::close_one(&mut validation_binding, body, effect)
   })?;
   Ok(())
  }).unwrap();
  assert!(validation_binding.is_none());
  for _ in 0..100000 {if host_value.is_some(){break}caller.turn_with_decoder(grant(),&mut decoder,|cx|{let body=cx.retained_grant().maximum_copy_bytes;let d=receiver.take_owned_demands(body)?;let mut scope=None;let mut answer=None;let g=cx.retained_grant();let Some((ran,work))=cx.with_original_source_effect(g,|cx,effect|cx.with_native_receiving_work(&mut scope,d,|native,offered,_|{answer=Some(receiver.take_owned_into(&mut host_value,native,body,&mut effect.nested(offered)));Ok(())}))? else{return Ok(())};if ran?{scope.unwrap().into_result()?;let step=answer.unwrap().result?;cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(),step.progress())?;}cx.consume_fuel(u64::try_from(work).unwrap());Ok(())}).unwrap();}
  assert_eq!(host_value.as_deref(),Some(text.as_str()));
  assert!(receiver.ready_output().unwrap().is_none());
 }
 let delivered=if scenario==Scenario::Success {
 let mut result=None;for _ in 0..100000{if result.is_some(){break}caller.turn_with_decoder(grant(),&mut decoder,|cx|{let body=cx.retained_grant().maximum_copy_bytes;let d=receiver.take_original_demand(body)?;let mut scope=None;let mut answer=None;let g=cx.retained_grant();let Some((ran,work))=cx.with_original_source_effect(g,|cx,effect|cx.with_native_receiving_work(&mut scope,d,|native,offered,_|{answer=Some(receiver.take_original(native,body,&mut effect.nested(offered)));Ok(())}))? else{return Ok(())};if ran?{scope.unwrap().into_result()?;let(step,output)=answer.unwrap().result?;if output.is_some(){result=output}cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(),step.progress())?;}cx.consume_fuel(u64::try_from(work).unwrap());Ok(())}).unwrap();}let(value,issuer)=result.unwrap();assert_eq!(value,text);Some((value,issuer))}else{None};
 receiver.begin_close();let mut frame=NativeReceivingEffect::<OriginalRetirementFailure>::default();let mut selected_close=None;for _ in 0..100000{if receiver.terminal_is_empty()&&!frame.has_pending_recovery(){break}caller.turn_with_decoder(grant(),&mut decoder,|cx|cx.with_original_retirement(|cx|{let body=cx.retained_grant().maximum_copy_bytes;let d=match selected_close{Some(d)=>d,None=>{let d=receiver.close_demands(body)?;selected_close=Some(d);d}};let mut scope=None;let mut result=None;let quote=StepContext::native_retirement_quote(d,4096);let ran=cx.with_native_retirement_receiving(&mut scope,quote,|native,_,_|{let turn=if frame.has_pending_recovery(){let t=native.finish_retirement_receiving(&mut frame);RetainedWorkOutcome{result:t.result.map(RetainedCloneStep::Progress).map_err(|e|ValueError::new(semio_framework_value::ValueRefusalKind::InvariantViolated,format!("finish: {e:?}"))),work:t.work}}else{match native.receive_effect(d,4096,&mut frame,|native,effect|{let before=effect.performed_work();let source=effect.work_source_turn();let mut result=None;let invoked=semio_framework_value_control_contract::with_original_invocation(source,effect,&mut |effect|{result=Some(native.with_original_close(|loan|Ok::<_,ValueError>(receiver.close_step(loan,effect))))});let work=effect.performed_work().saturating_sub(before);let answer=match invoked{Err(error)=>Err(error.into()),Ok(())=>match result.unwrap(){Ok(RetainedWorkPoll::Complete(turn))=>turn.result,Ok(RetainedWorkPoll::Pending{..})=>Ok(RetainedCloneStep::Progress(Default::default())),Err(error)=>Err(error.into())}};RetainedWorkOutcome{result:answer,work}}){Ok(NativeReceivingEffectPoll::Pending{work})=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work},Ok(NativeReceivingEffectPoll::Complete(turn))=>RetainedWorkOutcome{result:turn.result.map_err(|f|ValueError::new(semio_framework_value::ValueRefusalKind::InvariantViolated,format!("effect: {f:?}"))),work:turn.work},Err(error)=>RetainedWorkOutcome{result:Err(error.into()),work:0}}};result=Some(turn);Ok(())})?;if ran{scope.unwrap().into_result()?;result.unwrap().result.map_err(|error|ValueError::new(semio_framework_value::ValueRefusalKind::InvariantViolated,format!("receiver close refused: phase={:?}, demand={d:?}, frame={:?}, error={error:?}",receiver.phase,frame.phase())))?;if !frame.has_pending_recovery(){selected_close=None;}}Ok(())})).unwrap();}assert!(receiver.terminal_is_empty());caller.close_decoder(&mut decoder,grant());
 if let Some((value,issuer))=delivered {
 let mut value=Some(value);let mut issuer=Some(issuer);let mut retired:Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>=None;for _ in 0..10000{if retired.is_some(){break}caller.retirement_turn(grant(),|cx|{let d=FactoryOwnedRetirement::<String>::original_admission_demands(&value);close_original_effect_step(cx,d,|effect|FactoryOwnedRetirement::<String>::admit_original(&mut value,&mut issuer,&mut retired,effect))?;Ok(())}).unwrap();}assert!(value.is_none()&&issuer.is_none());
 for _ in 0..100000{if retired.as_ref().is_some_and(|o|o.terminal_is_empty()){break}caller.retirement_turn(grant(),|cx|{let body=cx.retained_grant().maximum_copy_bytes;let owner=retired.as_mut().unwrap();close_original_effect_step(cx,owner.next_demand(body)?,|effect|semio_framework_value::close_owner(owner.as_mut(),body,effect))?;Ok(())}).unwrap();}for _ in 0..100000{if retired.is_none(){break}caller.retirement_turn(grant(),|cx|{let d=semio_framework_value::factory_ticket_demands(retired.as_ref().unwrap(),0)?;close_original_effect_step(cx,d,|effect|semio_framework_value::close_factory_ticket(&mut retired,0,effect))?;Ok(())}).unwrap();}assert!(retired.is_none());
 }
 if let Some(value)=host_value {let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new(value).unwrap_or_else(|_|panic!("host value retirement"));for _ in 0..100000{if owner.terminal_is_empty(){break}caller.retirement_turn(grant(),|cx|{let body=cx.retained_grant().maximum_copy_bytes;close_original_effect_step(cx,owner.next_demand(body)?,|effect|owner.step(body,effect))?;Ok(())}).unwrap();}assert!(owner.terminal_is_empty());}
 if let Some(error)=failure {let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new(error).unwrap_or_else(|_|panic!("failure retirement"));for _ in 0..100000{if owner.terminal_is_empty(){break}caller.retirement_turn(grant(),|cx|{let body=cx.retained_grant().maximum_copy_bytes;close_original_effect_step(cx,owner.next_demand(body)?,|effect|owner.step(body,effect))?;Ok(())}).unwrap();}assert!(owner.terminal_is_empty());}
 let mut authority=FactoryAuthority::new(factory.take().unwrap());for _ in 0..10000{if authority.terminal_is_empty(){break}caller.retirement_turn(grant(),|cx|{let body=cx.retained_grant().maximum_copy_bytes;close_original_effect_step(cx,authority.demands(body)?,|effect|authority.step(body,effect))?;Ok(())}).unwrap();}assert!(authority.terminal_is_empty());
 let mut root=source.take().unwrap();for _ in 0..10000{if root.terminal_is_empty(){break}caller.retirement_turn(grant(),|cx|{let body=cx.retained_grant().maximum_copy_bytes;close_original_effect_step(cx,root.next_close_demand(body)?,|effect|root.close_step(body,effect))?;Ok(())}).unwrap();}assert!(root.terminal_is_empty());
 copy.begin_close();for _ in 0..100000{if copy.terminal_is_empty(){break}caller.retirement_turn(grant(),|cx|copy.close_step(cx)).unwrap();}assert!(copy.terminal_is_empty());assert!(input.is_none());caller.retire(stock());
}
