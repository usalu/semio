use semio_plugin_decl_views::AppOperationContext;
use semio_plugin_decl_views::history_view::AlternativeView;
use semio_plugin_decl_views::history_view::CommandView;
use semio_plugin_decl_views::history_view::HistoryView;
use semio_plugin_decl_views::history_view::InverseAction;
use semio_plugin_decl_views::history_view::MutationView;
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
use semio_os_kernel as protocol;

mod fixture{
 use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkPoll,ValueError};
 use semio_framework_value_testing_admission::{driven,BankWallet,EffectBank};

 /// 🪢️ Runs one retirement turn as a genuine original producer invocation and observes its exact heap traffic.
 pub fn run<R>(grant:RetainedCloneGrant,close:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->(R,semio_framework_trace::HeapAllocationObservation){
  let mut bank=EffectBank::new(BankWallet::new(RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:1<<20},1<<30));
  let(mut close,mut output)=(Some(close),None);
  let(poll,_)=driven::<ValueError>(&mut bank,grant,1<<20,|effect,reply,_|{let close=close.take().ok_or_else(||ValueError::invariant("fixture operation runs once"))?;output=Some(semio_framework_trace::observe_heap_allocations_on_this_thread(||close(effect)));Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))});
  assert!(matches!(poll,RetainedWorkPoll::Complete(ref turn) if turn.result.is_ok()),"fixture effect turn did not complete");
  assert!(bank.into_wallet().is_ok(),"fixture bank closed with a live original action");
  output.expect("fixture operation ran")
 }

 /// 🚫️ A denied retirement turn is refused, still pending, or completes without physical progress.
 pub fn refused_or_idle<E>(poll:RetainedWorkPoll<RetainedCloneStep,E>)->bool{match poll{RetainedWorkPoll::Pending{..}=>true,RetainedWorkPoll::Complete(turn)=>turn.result.map_or(true,|step|step.progress()==RetainedCloneProgress::default())}}

 /// 💰️ A funded retirement turn completes with its physical step.
 pub fn funded<E>(poll:RetainedWorkPoll<RetainedCloneStep,E>)->RetainedCloneStep{match poll{RetainedWorkPoll::Complete(turn)=>match turn.result{Ok(step)=>step,Err(_)=>panic!("funded retirement turn was refused")},RetainedWorkPoll::Pending{..}=>panic!("funded retirement turn stayed pending")}}
}

#[doc(hidden)]
pub fn drain<T:RetireOwned+Clone+PartialEq+std::fmt::Debug>(value:T,source_bytes:usize){
 let before=value.clone();let(mut owner,allocation)=observe(||ControlledRetirement::new(value).unwrap_or_else(|(error,_)|panic!("{error}")));assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));let mut born=0;let mut released=0;
 for _ in 0..100000{
  if owner.terminal_is_empty(){break;}
  let copy=owner.next_copy_byte_demand().unwrap();let funding=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:owner.next_release_byte_demand().unwrap(),maximum_depth:owner.next_depth_demand().unwrap()};
  let(poll,allocation)=fixture::run(RetainedCloneGrant{maximum_items:0,..funding},|effect|owner.step(copy,effect));assert!(fixture::refused_or_idle(poll));assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));if let Some(original)=owner.original(){assert_eq!(original,&before);}
  for grant in (funding.maximum_capacity_bytes>0).then_some(RetainedCloneGrant{maximum_capacity_bytes:funding.maximum_capacity_bytes.saturating_sub(1),..funding}).into_iter().chain((funding.maximum_release_bytes>0).then_some(RetainedCloneGrant{maximum_release_bytes:funding.maximum_release_bytes.saturating_sub(1),..funding})){
   let(poll,allocation)=fixture::run(grant,|effect|owner.step(copy,effect));assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));assert!(fixture::refused_or_idle(poll));
  }
  let(poll,allocation)=fixture::run(funding,|effect|owner.step(copy,effect));let receipt=fixture::funded(poll).progress();assert!(receipt.fits(funding));assert!(!allocation.overflowed);assert_eq!((allocation.requested_bytes,allocation.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));born+=allocation.requested_bytes;released+=allocation.released_bytes;
 }
 assert!(owner.terminal_is_empty());assert_eq!(released,source_bytes+born);let(_,allocation)=observe(||drop(owner));assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));
}
#[test]
fn retained_command_metadata_preserves_original_history_and_physical_authority(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let text=row["text"].as_str().unwrap();let rows=row["rows"].as_u64().unwrap()as usize;
  let(operation,allocation)=observe(||AppOperationContext{app_instance_id:1,parent_document_id:text.into(),operation_id:42,generation:7,canonical_base_revision:[3;32],retained:RetainedCloneGrant::default(),authoring_seed:text.into()});drain(operation,allocation.requested_bytes-allocation.released_bytes);
  let(history,allocation)=observe(||{
   let mut history=HistoryView::empty();history.active_alternative_id=Some(text.into());history.current_checkpoint_id=Some(text.into());
   for index in 0..rows{
    history.alternatives.push(AlternativeView{id:text.into(),name:text.into(),current:index==0,author:Some(text.into()),branched_at:Some(text.into()),edited:true});
    history.columns.push(semio_os_kernel::HistoryColumn{checkpoint_id:text.into(),timestamp:text.into(),labels:vec![text.into()],authors:vec![semio_os_kernel::Author{id:text.into(),name:text.into(),avatar:Some(text.into())}],parent_checkpoint_id:Some(text.into()),description:Some(text.into()),lane:index,alternative_ids:vec![text.into()]});
    history.commands.push(CommandView{seq:index as u64,action_id:text.into(),label:semio_ui_locale::LocalizedLabel::data(text),kind:semio_framework::ActionKind::Mutation,timestamp:text.into(),edit_id:Some(text.into()),child_edit_ids:vec![text.into()],transition_id:Some(text.into()),author:Some(text.into()),op_lines:vec![text.into()],op_count:1,applied:true,revertible:true,count:1,inverse:Some(InverseAction{action_id:text.into(),args:Some(semio_framework_value::DslValue::String(text.into()))}),transaction:Some(protocol::TransactionRef{id:text.into(),tool:text.into()}),mutations:vec![MutationView{mutation_id:text.into(),position:0,op_index:0,label:semio_ui_locale::LocalizedLabel::data(text),worst:None,messages:Vec::new(),superseded:false,withdrawn:false,editable:true,withdrawable:true,store:Some(text.into())}]});
   }
   history
  });
  for command in &history.commands{let expected:semio_ui_locale::LocalizedLabel=serde_json::from_value(serde_json::to_value(&command.label).unwrap()).unwrap();assert_eq!(command.label,expected);}
  drain(history,allocation.requested_bytes-allocation.released_bytes);
 }
}
