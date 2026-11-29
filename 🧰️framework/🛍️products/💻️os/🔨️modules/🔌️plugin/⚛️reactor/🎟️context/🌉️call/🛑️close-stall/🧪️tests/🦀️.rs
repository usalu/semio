//! 🛑️ Every non-terminal guest close turn spends or becomes terminal, whatever failure the admission retained.
use super::super as guest_context;
use semio_framework_actor::retained_turn::OriginalActorTurnWork;
use semio_framework_actor::{OriginalJobBudget,RetainedTurnInput};
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,ValueError,ValueRefusalKind};
fn clock()->Option<u64>{Some(10)}
fn input()->RetainedTurnInput{let grant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<26,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:4096};RetainedTurnInput{operation:731,generation:1,epoch:1,work:OriginalActorTurnWork{clock_binding:731,absolute_deadline_us:1000,fuel:100000},grant}}
fn advance(input:&mut RetainedTurnInput,spent:RetainedCloneProgress,work:u64){let returned=input.return_original(spent,work).unwrap();input.epoch+=1;input.grant=returned.remaining;input.work.fuel=returned.remaining_fuel}
fn close_to_terminal(entry:&mut guest_context::OriginalActorGuestEntry,input:&mut RetainedTurnInput){
 let mut turns=0;let mut last=Vec::new();
 while !entry.terminal_is_empty(){let call=entry.close_plugin_step(OriginalJobBudget{input:*input,retained_policy:input.grant,fuel:1000,deadline_us:1000,cancelled:true});assert!(call.result.is_ok(),"close turn {turns} refused: {:?}",call.result.err());let moved=call.receipt_spent!=RetainedCloneProgress::default()||call.work_units_spent!=0;assert!(moved,"close turn {turns} neither spent nor became terminal");last.push(format!("{:?}/{}",call.receipt_spent,call.work_units_spent));if last.len()>4{last.remove(0);}advance(input,call.receipt_spent,call.work_units_spent);turns+=1;assert!(turns<4096,"guest close never became terminal: last={last:?} pending_input_none={} header={} ui={} closefail={} jobs_reg={} ctx_terminal={} fault_none={} ret_none={} vfault_none={} vret_none={} pub={} vpub={} cfault_none={} cfret_none={} job_src={} job_out={} ident={:?} items={}",entry.pending_input.is_none(),entry.source_header.terminal_is_empty(),entry.ui_arena.terminal_is_empty(),entry.has_close_failure(),entry.jobs.is_registered(),entry.context.terminal_is_empty(),entry.fault.is_none(),entry.retirement.is_none(),entry.value_fault.is_none(),entry.value_retirement.is_none(),entry.publication.terminal_is_empty(),entry.value_publication.terminal_is_empty(),entry.cleanup_fault.is_none(),entry.cleanup_fault_retirement.is_none(),entry.jobs.has_source(),entry.jobs.has_output(),entry.jobs.output_identity(),input.grant.maximum_items)}
}
#[test]
fn an_undelivered_admission_fault_is_never_retired_by_the_close(){
 let _serial=semio_ui_contract_values::testkit::ui_arena_serial();
 let mut input=input();let mut entry=guest_context::OriginalActorGuestEntry::new();let mut turns=0;
 loop{let budget=OriginalJobBudget{input,retained_policy:input.grant,fuel:1000,deadline_us:1000,cancelled:false};let call=entry.admit_plugin_step(budget,clock,|_|Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"close-stall fixture bootstrap refusal").into()));let failed=call.result.is_err();advance(&mut input,call.receipt_spent,call.work_units_spent);turns+=1;if failed||turns>256{break}}
 assert!(entry.original_job_refusal().is_some());
 for _ in 0..64{let call=entry.close_plugin_step(OriginalJobBudget{input,retained_policy:input.grant,fuel:1000,deadline_us:1000,cancelled:true});assert!(call.result.is_ok());advance(&mut input,call.receipt_spent,call.work_units_spent);assert!(entry.original_job_refusal().is_some(),"the close retired a fault no host accepted");assert!(!entry.terminal_is_empty())}
 let mut binding=None;let mut recipient=RetainedCloneProgress::default();
 let call=entry.dispatch_cleanup_value_step(input,semio_framework_job::StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,input.grant),&mut recipient,clock,|cx|cx.with_original_retirement(|cx|{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<OriginalSourceBinding>>(),..Default::default()})?;cx.consume_fuel(1);binding=Some(OriginalSourceBinding::borrow(cx));Ok::<_,OriginalTurnFailure>(true)}));
 assert!(matches!(call.result,Ok(true)));advance(&mut input,call.receipt_spent,call.work_units_spent);
 let mut descriptor=None;let mut turns=0;
 while descriptor.is_none(){let mut recipient=RetainedCloneProgress::default();let call=entry.publish_failure_into(input,semio_framework_job::StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,input.grant),&mut recipient,clock,binding.unwrap(),&mut descriptor);assert!(call.result.is_ok(),"delivering the admission fault was refused");advance(&mut input,call.receipt_spent,call.work_units_spent);turns+=1;assert!(turns<4096,"delivering the admission fault made no progress")}
 let mut descriptor=descriptor.unwrap();let step=descriptor.acknowledge(input.grant).result.unwrap();advance(&mut input,step.progress(),0);assert!(descriptor.is_acknowledged());drop(descriptor);
 assert!(entry.original_job_refusal().is_some(),"delivery alone retires nothing");
 super::fixed_receipt::tests::accept_value_fault(&mut entry,&mut input,semio_framework_actor::ActorFailureCallKind::AdmitActorContext,clock);
 close_to_terminal(&mut entry,&mut input);
 assert!(entry.terminal_is_empty());
}
#[test]
fn an_admission_fault_without_origin_is_deliverable_and_retired(){
 let _serial=semio_ui_contract_values::testkit::ui_arena_serial();
 let mut input=input();let mut entry=guest_context::OriginalActorGuestEntry::new();let mut turns=0;let mut failed_epoch=0;
 loop{failed_epoch=input.epoch;let budget=OriginalJobBudget{input,retained_policy:input.grant,fuel:1000,deadline_us:1000,cancelled:false};let call=entry.admit_plugin_step(budget,clock,|_|Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"origin fixture bootstrap refusal").into()));let failed=call.result.is_err();advance(&mut input,call.receipt_spent,call.work_units_spent);turns+=1;if failed||turns>256{break}}
 assert!(entry.original_job_refusal().is_some());
 let origin=entry.failure_origin.expect("every admission fault owns the origin of its failed call");
 assert_eq!(origin.reference(),semio_framework_actor::ActorFailureCallReference{failed_epoch,call_kind:semio_framework_actor::ActorFailureCallKind::AdmitActorContext});
 assert!(!origin.is_accepted());
 let mut binding=None;let mut recipient=RetainedCloneProgress::default();
 let call=entry.dispatch_cleanup_value_step(input,semio_framework_job::StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,input.grant),&mut recipient,clock,|cx|cx.with_original_retirement(|cx|{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<OriginalSourceBinding>>(),..Default::default()})?;cx.consume_fuel(1);binding=Some(OriginalSourceBinding::borrow(cx));Ok::<_,OriginalTurnFailure>(true)}));
 assert!(matches!(call.result,Ok(true)));advance(&mut input,call.receipt_spent,call.work_units_spent);
 let mut descriptor=None;let mut turns=0;
 while descriptor.is_none(){let mut recipient=RetainedCloneProgress::default();let call=entry.publish_failure_into(input,semio_framework_job::StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,input.grant),&mut recipient,clock,binding.unwrap(),&mut descriptor);assert!(call.result.is_ok(),"delivering the admission fault was refused");advance(&mut input,call.receipt_spent,call.work_units_spent);turns+=1;assert!(turns<4096,"delivering the admission fault made no progress")}
 let mut descriptor=descriptor.unwrap();let step=descriptor.acknowledge(input.grant).result.unwrap();advance(&mut input,step.progress(),0);assert!(descriptor.is_acknowledged());drop(descriptor);
 super::fixed_receipt::tests::acknowledge_value_fault(&mut entry,&mut input,clock);
 close_to_terminal(&mut entry,&mut input);
 assert!(entry.terminal_is_empty());
}
#[test]
fn an_unfaulted_admitted_guest_closes_through_paid_steps(){
 let _serial=semio_ui_contract_values::testkit::ui_arena_serial();
 let mut input=input();let mut entry=guest_context::OriginalActorGuestEntry::new();let mut turns=0;
 loop{let budget=OriginalJobBudget{input,retained_policy:input.grant,fuel:1000,deadline_us:1000,cancelled:false};let call=entry.admit_plugin_step(budget,clock,|_|Ok(()));let ready=call.result.as_ref().is_ok_and(|admitted|admitted.ready);advance(&mut input,call.receipt_spent,call.work_units_spent);turns+=1;if ready||turns>256{break}}
 assert!(entry.context.is_ready());
 close_to_terminal(&mut entry,&mut input);
}
