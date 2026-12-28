//! 🧪️ Actual incoming metadata and emission backings remain unique through source capture and cancellation.
use super::*;
use semio_plugin_job::original_emission::{OriginalEmissionCapture as Capture,OriginalEmissionInput as Input};
use semio_plugin_decl_emission::{ActionMeta,Emit};
use semio_framework_job::OriginalSourceBinding;
use semio_plugin_job::original_steps::{begun,built,retired,retired_poll};
type App=fixture::NativeWindowApp;
#[track_caller]
pub(super) fn actual_turn<T>(
    caller: &mut OriginalJobFixtureCaller,
    decoder: &mut OriginalJobDecodeOwner,
    grant: RetainedCloneGrant,
    run: impl FnOnce(&mut StepContext<'_>) -> Result<T, OriginalTurnFailure>,
) -> T {
    actual_turn_context(caller, decoder, grant, "native turn", run)
}

#[track_caller]
fn actual_turn_context<T>(
    caller: &mut OriginalJobFixtureCaller,
    decoder: &mut OriginalJobDecodeOwner,
    grant: RetainedCloneGrant,
    context: impl std::fmt::Display,
    run: impl FnOnce(&mut StepContext<'_>) -> Result<T, OriginalTurnFailure>,
) -> T {
    let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| {
        caller.refreshed_turn_with_decoder(grant, decoder, run)
    });
    let progress = caller.business_receipt().checked_add(caller.construction_receipt()).unwrap();
    assert_eq!(
        (heap.requested_bytes, heap.released_bytes),
        (progress.retained_capacity_bytes, progress.released_bytes),
        "{context}",
    );
    result.unwrap()
}

fn admit_capture(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,g:RetainedCloneGrant,admission:&mut OriginalConstructionAdmission,capture:&mut Option<Capture<App>>){for _ in 0..4096{if actual_turn(caller,decoder,g,|cx|Capture::<App>::admit(cx,admission,capture)){return}}panic!("original emission capture admission stalled")}
fn close_input(input:Input<App>,caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,g:RetainedCloneGrant){let mut input=Some(input);let mut retirement=None;actual_turn(caller,decoder,g,|cx|{let d=RetirementDemand{copy_bytes:2*size_of::<Input<App>>()+size_of::<semio_framework_value::retirement::controlled::ControlledRetirement<Input<App>>>(),depth:1,..Default::default()};retired(cx,d,|_|{retirement=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(input.take().unwrap()).map_err(|(error,_)|error)?);Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})?;Ok(())});for index in 0..262144{let owner=retirement.as_mut().unwrap();if owner.terminal_is_empty(){return}actual_turn(caller,decoder,g,|cx|cx.with_original_retirement(|cx|{let loan=owner.select(4096)?;let d=loan.demands();retired_poll(cx,d,|effect|loan.step(effect))?;Ok(())}));assert!(index<262143,"original emission input close stalled");}}
#[test]fn original_emission_capture_moves_wide_metadata_and_real_payload_under_the_same_source(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let g=semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;for cut in law["cancelAfter"].as_array().unwrap().iter().map(|value|Some(value.as_u64().unwrap()as usize)).chain([None]){let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut view=semio_framework::ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native);view.active_utility_by_window_id.insert("original-window".into(),Some("original-utility Ä".into()));view.tool_run_trace_cursor_by_window_id.insert("original-window".into(),semio_framework_tool_run::ToolRunTraceCursor{generation:3,page:7,run:11});view.active_mode_id=Some("v".repeat(law["wideTextBytes"].as_u64().unwrap()as usize));let text=view.active_mode_id.as_ref().unwrap().as_ptr();let utility=view.active_utility_by_window_id.get("original-window").unwrap().as_ref().unwrap().as_ptr();let emit=Emit::mutations(vec![fixture::Mutation::Zoom{zoom:2.75}]);let operations=emit.artifact_mutations.as_ptr();let mut input=Some(Input::<App>{verb:"original-emit".into(),meta:ActionMeta{ expected_document_revision:None,actor:"source-actor".into(),instance_id:71,view_state:Some(std::sync::Arc::new(view))},emit,retain_composed_result:false});let mut capture=None;let mut admission=OriginalConstructionAdmission::default();let d=Capture::<App>::birth_demands();assert!(d.copy_bytes<=g.maximum_copy_bytes);for axis in law["denials"].as_array().unwrap(){let mut denied=g;match axis.as_str().unwrap(){"items"=>denied.maximum_items=0,"copy"=>denied.maximum_copy_bytes=d.copy_bytes-1,_=>denied.maximum_depth=0}actual_turn(&mut caller,&mut decoder,denied,|cx|{assert!(!Capture::<App>::admit(cx,&mut admission,&mut capture)?);Ok(())});assert!(capture.is_none()&&input.is_some());}admit_capture(&mut caller,&mut decoder,g,&mut admission,&mut capture);let mut foreign=OriginalJobDecodeOwner::empty();actual_turn(&mut caller,&mut foreign,g,|cx|{assert!(capture.as_mut().unwrap().receive(&mut input,cx).is_err());Ok(())});assert!(foreign.terminal_is_empty());for index in 0..5{if cut==Some(index){caller.cancel().cancel_now();break}let ready=actual_turn(&mut caller,&mut decoder,g,|cx|capture.as_mut().unwrap().receive(&mut input,cx));if ready{break}}if cut.is_none(){assert!(input.is_none());let source=capture.as_ref().unwrap().borrow().unwrap();assert_eq!(source.meta.view_state.as_deref().unwrap().active_mode_id.as_ref().unwrap().as_ptr(),text);assert_eq!(source.emit.artifact_mutations.as_ptr(),operations);assert_eq!(source.meta.view_state.as_deref().unwrap().active_utility_by_window_id.get("original-window").unwrap().as_ref().unwrap().as_ptr(),utility);type Target=(Input<App>,OriginalCallerSourceLoan,OriginalSourceBinding);let d=RetirementDemand{copy_bytes:2*size_of::<Target>(),depth:1,..Default::default()};let mut target=None;actual_turn(&mut caller,&mut decoder,g,|cx|{assert!(capture.as_mut().unwrap().handoff_into(cx,&mut target,d,|input,caller,binding|((input,caller,binding),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))?);Ok(())});let(input,mut loan,binding)=target.unwrap();actual_turn(&mut caller,&mut decoder,g,|cx|{assert!(binding.matches(cx));Ok(())});assert_eq!(input.meta.view_state.as_deref().unwrap().active_mode_id.as_ref().unwrap().as_ptr(),text);assert_eq!(input.emit.artifact_mutations.as_ptr(),operations);assert_eq!(input.meta.view_state.as_deref().unwrap().active_utility_by_window_id.get("original-window").unwrap().as_ref().unwrap().as_ptr(),utility);close_input(input,&mut caller,&mut decoder,g);for index in 0..1000{if loan.terminal_is_empty(){break}actual_turn(&mut caller,&mut decoder,g,|cx|cx.with_original_retirement(|cx|loan.close_step(cx.original_source_parent()?,cx).map(|_|())));assert!(index<999);}}
 for index in 0..262144{if capture.as_ref().unwrap().terminal_is_empty(){break}actual_turn(&mut caller,&mut decoder,g,|cx|cx.with_original_retirement(|cx|capture.as_mut().unwrap().close_step(cx)));assert!(index<262143,"original emission capture closure stalled at {cut:?}");}if let Some(input)=input{close_input(input,&mut caller,&mut decoder,g);}while !decoder.terminal_is_empty(){caller.turn(g,|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(4096)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}caller.retire(g);}
}

#[test]fn original_emission_mounted_header_fits_the_actual_policy(){let g=semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;let d=semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation::<App>::original_emission_birth_demands();assert!(d.copy_bytes<=g.maximum_copy_bytes,"real mounted emission header {d:?}");}

#[test]fn original_emission_mounted_box_keeps_original_payload_and_returns_its_caller_after_paid_close(){
 use semio_plugin_retained_command_operation::typed_operation::{MountedTypedCommandFullOperation as Mounted,original_emission::OriginalEmissionPublicationFrontier as Frontier};
 use semio_plugin_operation::{ToolCancellationIssuer,ToolOperationKey,ArtifactDocumentAuthority};
 let g=semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;
 for cancel in [false,true]{let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut issuer=ToolCancellationIssuer::empty();for index in 0..1000{if issuer.ready(){break}actual_turn(&mut caller,&mut decoder,g,|cx|issuer.admit_step(cx.original_source_parent()?,cx));assert!(index<999)}
 let operation=actual_turn(&mut caller,&mut decoder,g,|cx|Ok(semio_framework_job::Operation::new(cx.operation(),semio_framework_job::RevisionId(0),cx.generation(),31)));
 let key=ToolOperationKey{app_instance_id:71,document:ArtifactDocumentAuthority(71),operation_id:operation.operation,base_revision:operation.base_revision,generation:operation.generation};let mut lease=None;for index in 0..1000{if lease.is_some(){break}actual_turn(&mut caller,&mut decoder,g,|cx|{lease=issuer.begin(&key,cx)?;Ok(())});assert!(index<999)}
 let mut view=semio_framework::ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native);view.active_utility_by_window_id.insert("original-window".into(),Some("original-utility Ä".into()));view.tool_run_trace_cursor_by_window_id.insert("original-window".into(),semio_framework_tool_run::ToolRunTraceCursor{generation:3,page:7,run:11});view.active_mode_id=Some("v".repeat(8197));let text=view.active_mode_id.as_ref().unwrap().as_ptr();let utility=view.active_utility_by_window_id.get("original-window").unwrap().as_ref().unwrap().as_ptr();let emit=Emit::mutations(vec![fixture::Mutation::Zoom{zoom:2.75}]);let operations=emit.artifact_mutations.as_ptr();let mut input=Some(Input::<App>{verb:"original-emit".into(),meta:ActionMeta{ expected_document_revision:None,actor:"source-actor".into(),instance_id:71,view_state:Some(std::sync::Arc::new(view))},emit,retain_composed_result:false});let mut capture=None;let mut admission=OriginalConstructionAdmission::default();admit_capture(&mut caller,&mut decoder,g,&mut admission,&mut capture);for index in 0..100{if actual_turn(&mut caller,&mut decoder,g,|cx|capture.as_mut().unwrap().receive(&mut input,cx)){break}assert!(index<99)}
 let mut frontier=Frontier{document_incarnation:Some(semio_plugin_decl_views::CapturedDocumentIncarnation::capture(6)),canonical_revision:[0;32],artifact_generation:0,config_generation:0,draft_generation:0,presence_generation:0,transient_generation:0,publication_lanes:&[]};let d=Mounted::<App>::original_emission_birth_demands();let mut mounted=None;
 for denied in [RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..g},RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes-1,..g},RetainedCloneGrant{maximum_depth:0,..g}]{actual_turn(&mut caller,&mut decoder,denied,|cx|{assert!(!Mounted::admit_original_emission(capture.as_mut().unwrap(),operation,frontier,&mut lease,issuer.handle().unwrap(),cx,&mut mounted)?);Ok(())});assert!(mounted.is_none()&&lease.is_some()&&capture.as_ref().unwrap().borrow().is_some());}
 frontier.canonical_revision=[0x31;32];frontier.artifact_generation=7;
 let foreign_operation=semio_framework_job::Operation::new(semio_framework_job::OperationId(operation.operation.0.wrapping_add(1)),operation.base_revision,operation.generation,31);actual_turn(&mut caller,&mut decoder,g,|cx|{assert!(Mounted::admit_original_emission(capture.as_mut().unwrap(),foreign_operation,frontier,&mut lease,issuer.handle().unwrap(),cx,&mut mounted).is_err());Ok(())});assert!(mounted.is_none()&&lease.is_some()&&capture.as_ref().unwrap().borrow().is_some());
 actual_turn(&mut caller,&mut decoder,g,|cx|{assert!(Mounted::admit_original_emission(capture.as_mut().unwrap(),operation,frontier,&mut lease,issuer.handle().unwrap(),cx,&mut mounted)?);Ok(())});
 assert_eq!(mounted.as_ref().unwrap().canonical_revision,[0x31;32]);assert_eq!(mounted.as_ref().unwrap().artifact_generation,7);assert_eq!(mounted.as_ref().unwrap().document_incarnation.unwrap().value(),6);frontier.document_incarnation=Some(semio_plugin_decl_views::CapturedDocumentIncarnation::capture(7));frontier.canonical_revision=[0x52;32];frontier.artifact_generation=9;assert_eq!(frontier.canonical_revision,[0x52;32]);assert_eq!(frontier.artifact_generation,9);assert_eq!(frontier.document_incarnation.unwrap().value(),7);assert_eq!(mounted.as_ref().unwrap().document_incarnation.unwrap().value(),6);assert_eq!(mounted.as_ref().unwrap().canonical_revision,[0x31;32]);assert_eq!(mounted.as_ref().unwrap().artifact_generation,7);
 type Children=semio_plugin_decl_views::child_view::ChildContentView;type Shared=semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage<Children>;let mut issued=None;let mut demand=Shared::source_admission_demand().unwrap();demand.copy_bytes+=size_of::<Children>()+size_of::<Option<Children>>();let work=Shared::source_admission_work_demand();for index in 0..4096{if issued.is_some(){break}actual_turn(&mut caller,&mut decoder,g,|cx|{semio_plugin_job::original_steps::funded(cx,demand,|effect|{let performed=effect.performed_work();if effect.remaining_work_units().map_or(true,|remaining|remaining<work){return semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:performed})}let mut input=Some(Children::EMPTY);semio_framework_value::RetainedWorkPoll::Complete(Shared::admit_from(&mut input,&mut issued,effect))})?;Ok(())});assert!(index<4095)}mounted.as_mut().unwrap().captured_child_content=issued;
 let address=std::ptr::from_ref(&**mounted.as_ref().unwrap());assert_eq!(mounted.as_ref().unwrap().meta.view_state.as_deref().unwrap().active_mode_id.as_ref().unwrap().as_ptr(),text);assert_eq!(mounted.as_ref().unwrap().meta.view_state.as_deref().unwrap().active_utility_by_window_id.get("original-window").unwrap().as_ref().unwrap().as_ptr(),utility);let Some(semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue::Emit(Ok(emit),_))=mounted.as_ref().unwrap().publication.as_ref()else{panic!("original mounted publication missing")};assert_eq!(emit.artifact_mutations.as_ptr(),operations);let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let retirement=&law["mountedHeader"]["captureRetirement"];
 let unrelated = vec![0u8; law["mountedHeader"]["unrelatedEagerBytes"].as_u64().unwrap() as usize];
 let eager = unrelated.capacity();
 semio_framework_value::birth_ledger::record_original_birth(eager);
 let unrelated_ledger = semio_framework_value::birth_ledger::original_birth_ledger();
 let capture=capture.as_mut().unwrap();
 assert_eq!(!capture.terminal_is_empty(),retirement["pendingAfterHandoff"].as_bool().unwrap());
 let mut foreign=OriginalJobDecodeOwner::empty();
 actual_turn(&mut caller,&mut foreign,g,|cx|{let accepted=cx.with_original_retirement(|cx|capture.close_step(cx)).is_ok();assert_eq!(accepted,retirement["foreignDecoderAccepted"].as_bool().unwrap());Ok(())});
 assert!(foreign.terminal_is_empty());
 if cancel{caller.cancel().cancel_now();}
 for index in 0..1000{
  if capture.terminal_is_empty(){break}
  actual_turn(&mut caller,&mut decoder,g,|cx|cx.with_original_retirement(|cx|capture.close_step(cx)));
  assert!(index<999,"handed-off capture retirement stalled");
 }
 assert_eq!(capture.terminal_is_empty(),retirement["terminalAfterOwnerClose"].as_bool().unwrap());
 for index in 0..262144{let owner=mounted.as_mut().unwrap();assert_eq!(std::ptr::from_ref(&**owner),address);if owner.terminal_is_empty(){break}let demand=if owner.lease_retirement_ready(){owner.lease_retirement_demands(issuer.handle().unwrap(),32768).unwrap()}else{owner.close_demands(32768).unwrap()};for axis in 0..5{let mut denied=g;match axis{0=>denied.maximum_items=0,1 if demand.copy_bytes>0=>denied.maximum_copy_bytes=demand.copy_bytes-1,2 if demand.capacity_bytes>0=>denied.maximum_capacity_bytes=demand.capacity_bytes-1,3 if demand.release_bytes>0=>denied.maximum_release_bytes=demand.release_bytes-1,4 if demand.depth>0=>denied.maximum_depth=demand.depth-1,_=>continue}actual_turn(&mut caller,&mut decoder,denied,|cx|cx.with_original_retirement(|cx|{if owner.lease_retirement_ready(){retired_poll(cx,demand,|effect|semio_framework_value::RetainedWorkPoll::Complete(owner.lease_retirement_step(issuer.handle().unwrap(),effect)))?;}else{owner.close_step(cx)?;}Ok(())}));assert_eq!(caller.business_receipt(),RetainedCloneProgress::default(),"original mounted close accepted denied axis {axis} at {index} {demand:?}");}let phase=owner.retirement_blocker();let lease=owner.lease_retirement_ready();
 actual_turn_context(&mut caller,&mut decoder,g,format_args!("mounted retirement step {index}, phase {phase}, lease {lease}, demand {demand:?}, mutations {operations:p}"),|cx|cx.with_original_retirement(|cx|{if owner.lease_retirement_ready(){let d=owner.lease_retirement_demands(issuer.handle().unwrap(),4096)?;retired_poll(cx,d,|effect|semio_framework_value::RetainedWorkPoll::Complete(owner.lease_retirement_step(issuer.handle().unwrap(),effect)))?;}else{owner.close_step(cx)?;}Ok(())}));assert!(index<262143,"original mounted emission closure stalled");}
 assert_eq!(semio_framework_value::birth_ledger::original_birth_ledger(), unrelated_ledger);
 drop(unrelated);
 assert_eq!(semio_framework_value::birth_ledger::settle_original_birth(eager), eager);
 let d=mounted.as_ref().unwrap().original_frame_release_demands();actual_turn(&mut caller,&mut decoder,g,|cx|{close_original_retained_step(cx,d,|_|{drop(mounted.take());RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1}})?;Ok(())});
 for index in 0..262144{if issuer.terminal_is_empty(){break}actual_turn(&mut caller,&mut decoder,g,|cx|cx.with_original_retirement(|cx|issuer.close_step(cx.original_source_parent()?,cx).map(|_|())));assert!(index<262143)}while !decoder.terminal_is_empty(){caller.turn(g,|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(4096)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}caller.retire(g);}
}

thread_local! {
    static RECEIPT_CLOCK_READS: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
    static RECEIPT_TICK: std::cell::Cell<u64> = const { std::cell::Cell::new(1) };
}
fn receipt_clock() -> Option<u64> {
    RECEIPT_CLOCK_READS.with(|left| {
        if let Some(reads) = left.get() {
            left.set(reads.checked_sub(1));
            if reads == 0 { return None; }
        }
        Some(RECEIPT_TICK.with(|tick| tick.replace(tick.get() + 1000)))
    })
}

#[test]fn original_emission_fixed_receipt_birth_and_selected_retirement_keep_exact_native_receipts(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let law=&fixture["receipt"];
 let g=semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;
 let mut held_cases=0;
 for cut in 0..=law["maximumClockReads"].as_u64().unwrap()as usize{
  RECEIPT_CLOCK_READS.with(|left|left.set(None));
  let stock=RetainedCloneGrant{maximum_items:1<<26,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<29,maximum_depth:4096};
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(78224),Generation(9),stock,receipt_clock,1 << 40,1<<26);caller.retain_dispatch().unwrap();
  let mut decoder=caller.admitted_decoder();
  let operation=semio_framework_job::Operation::new(OperationId(law["operationId"].as_str().unwrap().parse().unwrap()),semio_framework_job::RevisionId(0),Generation(law["generation"].as_str().unwrap().parse().unwrap()),0);
  let mut result = None;
  let mut receipt_admission = OriginalConstructionAdmission::default();
  let bind = semio_framework_job::OriginalConstructionDemand { items: 1, copy_bytes: 0, capacity_bytes: 0, release_bytes: 0, depth: 1 };
  actual_turn(&mut caller, &mut decoder, g, |cx| {
   let status = semio_framework_job::admit_original_construction(cx, &mut result, &mut receipt_admission, bind, 1, |_, _| {
    panic!("binding does not construct an emission receipt")
   })?;
   assert_eq!(status, semio_framework_job::OriginalConstructionStatus::Pending);
   assert!(receipt_admission.matches(cx));
   Ok(())
  });
  let mut held = None;
  let mut ready = false;
  for index in 0..law["maximumResumeTurns"].as_u64().unwrap() as usize {
   if index == 0 { RECEIPT_CLOCK_READS.with(|left| left.set(Some(cut))); }
   ready = actual_turn(&mut caller, &mut decoder, g, |cx| {
    semio_plugin_job::original_emission::admit_original_emission_receipt(operation, cx, &mut receipt_admission, &mut result)
   });
   RECEIPT_CLOCK_READS.with(|left| left.set(None));
   if let Some(value)=result.as_ref(){
    let pointer=value.inverse_group.invocation_id.0.as_ptr();
    if let Some(previous)=held{assert_eq!(pointer,previous,"receipt was rebuilt after clock cut {cut}");}
    if !ready{if held.is_none()&&(receipt_admission.settling()||receipt_admission.frame_interrupted()){held_cases+=1}held=Some(pointer);}
   }
   if ready{break}
  }
  assert!(ready,"receipt did not settle after clock cut {cut}");
  let stamp=actual_turn(&mut caller,&mut decoder,g,|cx|semio_plugin_job::original_emission::OriginalEmissionReceipt::capture(operation,cx));
  let mut foreign=OriginalJobDecodeOwner::empty();actual_turn(&mut caller,&mut foreign,g,|cx|{assert!(stamp.operation(cx).is_err());Ok(())});assert!(foreign.terminal_is_empty());
  actual_turn(&mut caller,&mut decoder,g,|cx|{assert_eq!(stamp.operation(cx)?.operation,operation.operation);Ok(())});
  let result=result.take().unwrap();
  assert_eq!(result.output.get("operationId").and_then(semio_framework_value::DslValue::as_str),law["operationId"].as_str());
  assert_eq!(result.output.get("generation").and_then(semio_framework_value::DslValue::as_str),law["generation"].as_str());
  assert_eq!(result.inverse_group.invocation_id.0,law["invocationId"].as_str().unwrap());
  assert_eq!(result.mutations.len(),law["mutations"].as_u64().unwrap()as usize);
  assert_eq!(result.inverse_group.inverse_mutations.len(),law["inverseMutations"].as_u64().unwrap()as usize);
  for _ in 0..law["maximumResumeTurns"].as_u64().unwrap(){if receipt_admission.terminal_is_empty(){break}actual_turn(&mut caller,&mut decoder,g,|cx|cx.with_original_retirement(|cx|receipt_admission.close_step(cx)));}
  assert!(receipt_admission.terminal_is_empty(),"receipt admission close stalled after clock cut {cut}");
  let mut source=Some(result);let mut close=None;let d=RetirementDemand{copy_bytes:2*size_of::<semio_framework::kernel::InvocationResult>(),depth:1,..Default::default()};
  actual_turn(&mut caller,&mut decoder,g,|cx|{retired(cx,d,|_|{close=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(source.take().unwrap()).map_err(|(error,_)|error)?);Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})?;Ok(())});
  for _ in 0..262144{let owner=close.as_mut().unwrap();if owner.terminal_is_empty(){break}actual_turn(&mut caller,&mut decoder,g,|cx|cx.with_original_retirement(|cx|{let selected=owner.select(4096)?;let d=selected.demands();retired_poll(cx,d,|effect|selected.step(effect))?;Ok(())}));}
  assert!(close.as_ref().unwrap().terminal_is_empty(),"receipt close stalled after clock cut {cut}");
  caller.close_decoder(&mut decoder, g);
  caller.retire(g);
 }
 assert!(held_cases>0,"clock sweep must hold a born receipt while its admission is unsettled");
}

#[test]fn original_emission_producer_keeps_partial_verb_metadata_and_same_caller_until_paid_handoff(){
 use semio_plugin_job::original_emission::OriginalEmissionSource as Source;
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let law=&law["producer"];let g=semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;
 for cut in law["cancelAfter"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as usize).chain([1000000]){
  let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut source=Source::<App>::default();let verb=law["verbText"].as_str().unwrap().repeat(law["wideRepeat"].as_u64().unwrap()as usize);let mut view=semio_framework::ViewModel::new(semio_ui_locale::Locale::De,semio_ui_locale::Terminology::Native);view.active_utility_by_window_id.insert("window".into(),Some("inspect".into()));view.panel_json=Some("α🙂".repeat(8197));let pointer=view.panel_json.as_ref().unwrap().as_ptr();let root=view.active_utility_by_window_id.original_root_identity();let mut meta=Some(ActionMeta{ expected_document_revision:None,actor:"original".into(),instance_id:71,view_state:Some(std::sync::Arc::new(view))});
  for denied in [RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_copy_bytes:size_of::<Source<App>>()-1,..g},RetainedCloneGrant{maximum_depth:0,..g}]{assert!(!actual_turn(&mut caller,&mut decoder,denied,|cx|source.admit_empty(&verb,&mut meta,cx)));assert!(meta.is_some()&&source.input.is_none());}
  for index in 0..cut{if actual_turn(&mut caller,&mut decoder,g,|cx|source.admit_empty(&verb,&mut meta,cx)){break}assert!(index<999999,"original producer stalled")}
  let mut capture=None;let mut admission=OriginalConstructionAdmission::default();if cut==1000000{let input=source.input.as_ref().expect("actual emitted source");assert!(meta.is_none());assert_eq!(input.verb,verb);let view=input.meta.view_state.as_deref().unwrap();assert_eq!(view.panel_json.as_ref().unwrap().as_ptr(),pointer);assert_eq!(view.active_utility_by_window_id.original_root_identity(),root);admit_capture(&mut caller,&mut decoder,g,&mut admission,&mut capture);for index in 0..1000{if actual_turn(&mut caller,&mut decoder,g,|cx|capture.as_mut().unwrap().receive(&mut source.input,cx)){break}assert!(index<999)}assert!(source.input.is_none());}else{caller.cancel().cancel_now()}
  for index in 0..262144{if !source.pending(){break}let d=source.close_demands().unwrap();for axis in 0..5{let mut denied=g;match axis{0=>denied.maximum_items=0,1 if d.copy_bytes>0=>denied.maximum_copy_bytes=d.copy_bytes-1,2 if d.capacity_bytes>0=>denied.maximum_capacity_bytes=d.capacity_bytes-1,3 if d.release_bytes>0=>denied.maximum_release_bytes=d.release_bytes-1,4 if d.depth>0=>denied.maximum_depth=d.depth-1,_=>continue}actual_turn(&mut caller,&mut decoder,denied,|cx|cx.with_original_retirement(|cx|source.close_step(cx)));assert_eq!(caller.business_receipt(),Default::default());assert_eq!(source.close_demands().unwrap(),d);}actual_turn(&mut caller,&mut decoder,g,|cx|cx.with_original_retirement(|cx|source.close_step(cx)));assert!(index<262143,"original producer close stalled")}
  if let Some(mut capture)=capture{for index in 0..262144{if capture.terminal_is_empty(){break}actual_turn(&mut caller,&mut decoder,g,|cx|cx.with_original_retirement(|cx|capture.close_step(cx)));assert!(index<262143)}}if let Some(meta)=meta.take(){close_input(Input::<App>{verb:String::new(),meta,emit:Emit::default(),retain_composed_result:false},&mut caller,&mut decoder,g)}while !decoder.terminal_is_empty(){caller.turn(g,|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(4096)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}caller.retire(g);
 }
}

#[test]fn original_emission_owned_producer_preserves_accepted_lanes_and_metadata_through_paid_capture(){
 use semio_plugin_job::original_emission::OriginalEmissionSource as Source;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let law=&fixture["ownedProducer"];let g=semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;
 for cut in law["cancelAfter"].as_array().unwrap().iter().map(|value|Some(value.as_u64().unwrap()as usize)).chain([None]){
  let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut source=Source::<App>::default();let mut view=semio_framework::ViewModel::new(semio_ui_locale::Locale::De,semio_ui_locale::Terminology::Native);view.panel_json=Some("owned original metadata α🙂".repeat(1024));let text=view.panel_json.as_ref().unwrap().as_ptr();let emit=Emit::mutations(law["mutationValues"].as_array().unwrap().iter().map(|value|fixture::Mutation::Zoom{zoom:value.as_f64().unwrap()}).collect());let backing=emit.artifact_mutations.as_ptr();let capacity=emit.artifact_mutations.capacity();let mut input=Some(Input::<App>{verb:law["verb"].as_str().unwrap().to_owned(),meta:ActionMeta{ expected_document_revision:None,actor:"owned-source".into(),instance_id:71,view_state:Some(std::sync::Arc::new(view))},emit,retain_composed_result:false});let mut records=Vec::new();
  for index in 0..1000{
   if cut==Some(index){caller.cancel().cancel_now();break}
   for denied in [RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_copy_bytes:0,..g},RetainedCloneGrant{maximum_depth:0,..g}]{let before=input.is_some();let received=actual_turn(&mut caller,&mut decoder,denied,|cx|source.admit_owned(&mut input,cx));assert!(!received);assert_eq!(input.is_some(),before);assert_eq!(caller.business_receipt(),RetainedCloneProgress::default());}
   let ready=actual_turn(&mut caller,&mut decoder,g,|cx|source.admit_owned(&mut input,cx));let owner=source.input.as_ref().or(input.as_ref()).unwrap();let values:Vec<f64>=owner.emit.artifact_mutations.iter().map(|mutation|match mutation{fixture::Mutation::Zoom{zoom}=>*zoom,_=>panic!("owned fixture mutation changed")}).collect();records.push(serde_json::json!({"phase":index,"producer":input.is_some(),"source":source.input.is_some(),"operations":owner.emit.artifact_mutations.as_ptr()as usize,"capacity":owner.emit.artifact_mutations.capacity(),"metadata":owner.meta.view_state.as_deref().unwrap().panel_json.as_ref().unwrap().as_ptr()as usize,"values":values,"receipt":caller.receipt()}));if ready{if cut.is_some(){caller.cancel().cancel_now()}break}assert!(index<999);
  }
  if cut.is_none(){assert!(input.is_none());let retained=source.input.as_ref().unwrap();assert_eq!(retained.emit.artifact_mutations.as_ptr(),backing);assert_eq!(retained.emit.artifact_mutations.capacity(),capacity);assert_eq!(retained.meta.view_state.as_deref().unwrap().panel_json.as_ref().unwrap().as_ptr(),text);let mut foreign=OriginalJobDecodeOwner::empty();actual_turn(&mut caller,&mut foreign,g,|cx|{assert!(source.admit_owned(&mut input,cx).is_err());Ok(())});assert!(foreign.terminal_is_empty());}
  println!("[OWNED-EMISSION] {}",serde_json::json!({"cancelled":cut.is_some(),"records":records,"originalOperations":backing as usize,"originalMetadata":text as usize,"originalCapacity":capacity}));
  for index in 0..262144{if !source.pending(){break}actual_turn(&mut caller,&mut decoder,g,|cx|cx.with_original_retirement(|cx|source.close_step(cx)));assert!(index<262143)}if let Some(input)=input.take(){close_input(input,&mut caller,&mut decoder,g);}while !decoder.terminal_is_empty(){caller.turn(g,|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(4096)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}caller.retire(g);
 }
}

#[test]
fn original_host_source_pins_after_preverb_publication_and_refuses_a_changed_frontier(){
 use semio_plugin_job::original_emission::OriginalEmissionSource as Source;
 use semio_plugin_decl_emission::{OriginalHostConfigurationDeclaration,OriginalHostConfigurationProjection};
 fn never(_:String)-><App as semio_plugin_decl_app::ArtifactApp>::ConfigMutation{panic!("the base fence law never advances the host producer")}
 static DECLARATION:OriginalHostConfigurationDeclaration<<App as semio_plugin_decl_app::ArtifactApp>::ConfigMutation>=OriginalHostConfigurationDeclaration{maximum_input_bytes:usize::MAX,maximum_output_bytes:usize::MAX,projection:OriginalHostConfigurationProjection::RawText,mutation:semio_plugin_decl_emission::OriginalHostConfigurationMutation::Text(never)};
 const VERB:&str="actual-host-base-fence";
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();assert_eq!(law["ownedProducer"]["hostBase"]["deferredUntilTypingSettled"],true);assert_eq!(law["ownedProducer"]["hostBase"]["changedFrontierRefused"],true);
 let g=semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut source=Source::<App>::default();let mut args=Some(semio_framework_value::DslValue::Object(vec![("json".into(),semio_framework_value::DslValue::String("original host input".into()))]));let original=args.as_ref().unwrap().get("json").unwrap().as_str().unwrap().as_ptr();
 for step in 0..1000{if actual_turn(&mut caller,&mut decoder,g,|cx|source.admit_host(&DECLARATION,VERB,&mut args,[1;32],cx)){break}assert!(step<999)}
 assert!(args.is_none());assert!(source.host_base.is_none());assert_eq!(source.host_args().unwrap().get("json").unwrap().as_str().unwrap().as_ptr(),original);
 assert!(!actual_turn(&mut caller,&mut decoder,RetainedCloneGrant{maximum_items:0,..g},|cx|source.pin_host_base([2;32],cx)));assert_eq!(caller.business_receipt(),Default::default());assert!(source.host_base.is_none());
 assert!(actual_turn(&mut caller,&mut decoder,g,|cx|source.pin_host_base([2;32],cx)));assert_eq!(source.host_base,Some([2;32]));
 actual_turn(&mut caller,&mut decoder,g,|cx|{assert!(source.admit_host(&DECLARATION,VERB,&mut args,[3;32],cx).is_err());assert!(source.pin_host_base([3;32],cx).is_err());Ok(())});assert_eq!(caller.business_receipt(),Default::default());assert_eq!(source.host_base,Some([2;32]));assert_eq!(source.host_args().unwrap().get("json").unwrap().as_str().unwrap().as_ptr(),original);
 caller.cancel().cancel_now();for step in 0..262144{if !source.pending(){break}actual_turn(&mut caller,&mut decoder,g,|cx|cx.with_original_retirement(|cx|source.close_step(cx)));assert!(step<262143)}
 while !decoder.terminal_is_empty(){caller.turn(g,|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(4096)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}caller.retire(g);
}
