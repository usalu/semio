//! 🧪️ Two actual native Window partitions share one complete visibility epoch and exact source closure.
use super::*;
use crate::original_genesis_tests::{Owner,State,Mutation};
use crate::semantic_preview::tests::{turn,grant,wide,typed_close,projected_input,effect_turn,close_input,assert_within_declared_body};
use semio_framework_job::{OriginalJobFixtureCaller,OriginalJobDecodeOwner,OperationId,Generation};
use semio_framework_value::retained_clone::original_slot::RetainedOriginalSlot;
fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(8901),Generation(8),RetainedCloneGrant{maximum_items:1<<28,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:4096},semio_framework_job::default_now_us,u64::MAX,1<<29)}
fn visible(registry:&WindowConfigOwnerRegistry,windows:&[&str;2])->[f64;2]{windows.map(|window|registry.borrow_preview(Owner::WINDOW_KIND_ID,window).unwrap().get::<Owner>().unwrap().zoom)}
#[track_caller]
fn denied(d:RetirementDemand,mut run:impl FnMut(RetainedCloneGrant)) {let exact=grant(d);for axis in 0..5{let mut g=exact;match axis{0=>g.maximum_items=0,1 if d.copy_bytes>0=>g.maximum_copy_bytes-=1,2 if d.capacity_bytes>0=>g.maximum_capacity_bytes-=1,3 if d.release_bytes>0=>g.maximum_release_bytes-=1,4 if d.depth>0=>g.maximum_depth-=1,_=>continue}run(g)}}
fn leaf(registry:&mut WindowConfigOwnerRegistry,epoch:u64,window:&str,value:f64,caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner){
 let mut slot=RetainedOriginalSlot::new(WindowConfigMutation::of::<Owner>(window,Mutation::Zoom{zoom:value}));let pointer=slot.get().mutation.as_any().downcast_ref::<Mutation>().unwrap()as*const Mutation;let factory:Arc<dyn store::ArtifactOwnedValueRetirementFactory<WindowConfigMutation>>=Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<WindowConfigMutation>::default());
 let mut input=projected_input(&mut slot,&factory,caller,decoder);
 for index in 0..64{if registry.preview_input_held(Owner::WINDOW_KIND_ID,window,epoch){break}let d=registry.preview_input_demands(Owner::WINDOW_KIND_ID,window,epoch,4096,&input).unwrap();effect_turn(caller,decoder,d,|effect|Ok(registry.preview_input(&input,epoch,effect)?.unwrap_or_default()));assert!(index<63,"original epoch leaf admission stalled");}
 close_input(&mut input,caller,decoder);
 for index in 0..65536{if registry.preview_leaf_ready(Owner::WINDOW_KIND_ID,window,epoch){break}let d=registry.preview_leaf_demands(Owner::WINDOW_KIND_ID,window,epoch,4096,caller.fuel_remaining()).unwrap();denied(d,|g|turn(caller,decoder,g,|cx|{receive_progress(cx,d,|native,g,work|registry.preview_leaf_step(Owner::WINDOW_KIND_ID,window,epoch,4096,g,native,work).map(|(_,p)|p))?;Ok(())}));turn(caller,decoder,crate::original_genesis_tests::grant(),|cx|receive_progress(cx,d,|native,g,work|registry.preview_leaf_step(Owner::WINDOW_KIND_ID,window,epoch,4096,g,native,work).map(|(_,p)|p)));assert!(index<65535,"original epoch semantic leaf stalled");}
 assert_eq!(slot.get().mutation.as_any().downcast_ref::<Mutation>().unwrap()as*const Mutation,pointer);typed_close(slot,caller,decoder);typed_close(semio_framework_value::FactoryAuthority::new(factory),caller,decoder);
}
struct SelectedBirth{born:bool}
impl store::ErasedSnapshotRetirement for SelectedBirth{
 fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{self.born.then(||unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
 fn requires_original_birth(&self)->bool{!self.born}
 fn terminal_is_empty(&self)->bool{self.born}
 fn next_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(size_of::<bool>())}
 fn next_capacity_byte_demand(&self,_:usize)->Result<usize,ValueError>{Ok(0)}
 fn next_release_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}
 fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(1)}
 fn close_original_birth_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->semio_framework_value::OriginalRetirementPoll{
  let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};
  let result=(||->Result<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>{if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(RetainedCloneStep::Progress(Default::default()))}if !original.prepare_work(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}original.commit_work(1)?;self.born=true;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();
  let work=u128::from(self.born);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work})
 }
}
fn receive_nothing(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner){turn(caller,decoder,crate::original_genesis_tests::grant(),|cx|{let mut scope=None;cx.with_native_receiving(&mut scope,|_,_|Ok(()))?;cx.settle_receiving_scope()?;scope.expect("original receiving scope").into_result()?;Ok(())})}
#[test]
fn original_epoch_selected_child_birth_keeps_exact_receipt(){
 let mut caller=caller();caller.retain_dispatch().unwrap();let mut decoder=caller.admitted_decoder();receive_nothing(&mut caller,&mut decoder);let mut child=SelectedBirth{born:false};
 let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};let exact=grant(demand);
 let denied=RetainedCloneGrant{maximum_copy_bytes:0,..exact};assert!(turn(&mut caller,&mut decoder,denied,|cx|close_selected_birth(cx,&mut child,4096,denied)));assert!(!child.born);assert_eq!(caller.business_receipt(),Default::default());
 assert!(turn(&mut caller,&mut decoder,exact,|cx|close_selected_birth(cx,&mut child,4096,exact)));assert!(child.born);assert_eq!(caller.business_receipt(),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()});
 while !decoder.terminal_is_empty(){caller.refreshed_turn(crate::original_genesis_tests::grant(),|cx|cx.with_original_retirement(|cx|{decoder.close_on_source(cx)?;Ok(())})).unwrap();}caller.retire(crate::original_genesis_tests::grant());
}
#[test]
fn original_epoch_defers_semantic_birth_until_displaced_custody_clears(){
 let mut caller=caller();caller.retain_dispatch().unwrap();let mut decoder=caller.admitted_decoder();let mut typed=TypedWindowConfigStoreOwner::<Owner>::new(protocol::ActorId("epoch-order".into()));
 for index in 0..262144{if turn(&mut caller,&mut decoder,crate::original_genesis_tests::grant(),|cx|typed.ensure_partition("epoch-order-window",cx)){break}assert!(index<262143,"epoch order partition birth stalled");}
 {let partition=typed.partitions.get_mut("epoch-order-window").unwrap();let d=WindowSemanticPreview::<Owner>::birth_demand();let mut preview=turn(&mut caller,&mut decoder,grant(d),|cx|{let(owner,p)=WindowSemanticPreview::<Owner>::begin(&partition.store,grant(d))?.unwrap();cx.consume_retained(p)?;cx.consume_fuel(1);Ok(owner)});preview.cancel();preview.active=Some(Box::new(SelectedBirth{born:false}));partition.semantic_preview=Some(preview);partition.semantic_epoch=1;partition.pending_preview_reads=Some(Vec::new());
  assert!(partition.epoch_close_birth_ticket(1,false).is_none());assert!(partition.semantic_preview.as_ref().unwrap().active.as_ref().unwrap().requires_original_birth());
  assert!(partition.pending_preview_reads.take().unwrap().is_empty());let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};let exact=grant(demand);let denied=RetainedCloneGrant{maximum_copy_bytes:0,..exact};
  {let ticket=partition.epoch_close_birth_ticket(1,false).expect("semantic child follows displaced custody");assert!(turn(&mut caller,&mut decoder,denied,|cx|close_selected_birth(cx,ticket,4096,denied)));}assert_eq!(caller.business_receipt(),Default::default());assert!(partition.semantic_preview.as_ref().unwrap().active.as_ref().unwrap().requires_original_birth());
  {let ticket=partition.epoch_close_birth_ticket(1,false).unwrap();assert!(turn(&mut caller,&mut decoder,exact,|cx|close_selected_birth(cx,ticket,4096,exact)));}assert_eq!(caller.business_receipt(),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()});
  for index in 0..65536{let preview=partition.semantic_preview.as_mut().unwrap();if preview.terminal_is_empty(){break}let d=preview.demand(&partition.store,4096,caller.fuel_remaining()).unwrap();crate::semantic_preview::tests::advance(preview,&partition.store,&mut caller,&mut decoder,grant(d));assert!(index<65535,"epoch order preview closure stalled");}
  let d=partition.preview_retirement_demand(4096).unwrap();effect_turn(&mut caller,&mut decoder,d,|effect|partition.preview_retirement_step(4096,effect).map(|step|step.progress()));assert!(partition.semantic_preview.is_none());
 }
 for index in 0..65536{if typed.terminal_is_empty(){break}let d=typed.retirement_demands(4096).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth.max(1)};turn(&mut caller,&mut decoder,g,|cx|cx.with_original_retirement(|cx|typed.close_step_context(g,cx).map(|_|()).map_err(Into::into)));if index==65534{let g=wide();turn(&mut caller,&mut decoder,g,|cx|cx.with_original_retirement(|cx|typed.close_step_context(g,cx).map(|_|()).map_err(Into::into)));}assert!(index<65535,"epoch order owner closure stalled (state printed after one wide-grant probe); demand {d:?}; partitions {:?}",typed.partitions.values().map(|p|(p.original_terminal(),p.preview_close_pending(),p.returned_read_pending(),p.catalog.is_some(),p.address.is_some(),p.disposer.is_some(),p.store.terminal_is_empty(),p.semantic_epoch,p.prepared_epoch,p.published_epoch,p.address.as_ref().map(|a|(a.terminal_is_empty(),a.next_demand(0).ok(),a.next_computational_work(0).ok())),p.original_close_demands(4096).ok())).collect::<Vec<_>>());}
 while !decoder.terminal_is_empty(){caller.refreshed_turn(crate::original_genesis_tests::grant(),|cx|cx.with_original_retirement(|cx|{decoder.close_on_source(cx)?;Ok(())})).unwrap();}caller.retire(crate::original_genesis_tests::grant());
 assert_within_declared_body();
}
#[test]
fn original_window_epoch_publishes_complete_pair_and_cancels_private_pair(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let windows=[law["windows"][0].as_str().unwrap(),law["windows"][1].as_str().unwrap()];let mut caller=caller();caller.retain_dispatch().unwrap();let mut decoder=caller.admitted_decoder();let mut registry=WindowConfigOwnerRegistry::new(protocol::ActorId("epoch-actor".into()));registry.register::<Owner>().unwrap();
 for window in windows{for index in 0..262144{if turn(&mut caller,&mut decoder,crate::original_genesis_tests::grant(),|cx|registry.owners.get_mut(Owner::WINDOW_KIND_ID).unwrap().ensure_partition(window,cx)){break}assert!(index<262143,"original epoch partition birth stalled");}}
 let mut expected=[1.25,1.25];assert_eq!(visible(&registry,&windows),expected);
 for case in law["epochs"].as_array().unwrap(){let mut epoch=None;let d=OriginalWindowPreviewEpoch::admission_demands();denied(d,|g|{assert!(!turn(&mut caller,&mut decoder,g,|cx|OriginalWindowPreviewEpoch::admit(&mut registry,4096,cx,&mut epoch)));assert!(registry.preview_active_epoch.is_none())});turn(&mut caller,&mut decoder,grant(d),|cx|OriginalWindowPreviewEpoch::admit(&mut registry,4096,cx,&mut epoch));let epoch=epoch.as_mut().unwrap();
  if let Some(values)=case["values"].as_array(){for(index,window)in windows.iter().enumerate(){leaf(&mut registry,epoch.epoch(),window,values[index].as_f64().unwrap(),&mut caller,&mut decoder);assert_eq!(visible(&registry,&windows),expected)}}
  for index in 0..65536{if epoch.ready(){break}let d=epoch.demands(&registry).unwrap();denied(d,|g|{assert!(!turn(&mut caller,&mut decoder,g,|cx|epoch.advance(&mut registry,cx)));assert_eq!(caller.business_receipt(),Default::default());assert_eq!(visible(&registry,&windows),expected)});turn(&mut caller,&mut decoder,crate::original_genesis_tests::grant(),|cx|epoch.advance(&mut registry,cx));assert_eq!(visible(&registry,&windows),expected);assert!(index<65535,"original epoch candidate preparation stalled");}
  if case["publish"].as_bool().unwrap(){let d=epoch.publication_demands();denied(d,|g|{turn(&mut caller,&mut decoder,g,|cx|{epoch.validate_context(&registry,cx)?;receive_progress(cx,d,|native,g,_|Ok(epoch.publish_granted(&mut registry,g,native)?.unwrap_or_default()))?;Ok(())});assert_eq!(visible(&registry,&windows),expected)});turn(&mut caller,&mut decoder,crate::original_genesis_tests::grant(),|cx|{epoch.validate_context(&registry,cx)?;receive_progress(cx,d,|native,g,_|Ok(epoch.publish_granted(&mut registry,g,native)?.unwrap_or_default()))?;Ok(())});expected=case["visible"].as_array().unwrap().iter().map(|v|v.as_f64().unwrap()).collect::<Vec<_>>().try_into().unwrap();}
  if case["cancelCaller"].as_bool()==Some(true){assert!(std::future::Future::poll(std::pin::pin!(caller.cancel().cancel()).as_mut(),&mut std::task::Context::from_waker(std::task::Waker::noop())).is_ready())}
  for index in 0..65536{if epoch.terminal_is_empty(){break}let d=epoch.close_demands(&registry).unwrap();denied(d,|g|{assert!(!turn(&mut caller,&mut decoder,g,|cx|epoch.close_step(&mut registry,cx)));assert_eq!(caller.business_receipt(),Default::default());assert_eq!(visible(&registry,&windows),expected)});turn(&mut caller,&mut decoder,grant(d),|cx|epoch.close_step(&mut registry,cx));assert_eq!(visible(&registry,&windows),expected);assert!(index<65535,"original epoch cleanup stalled at owner {} partition {} demand {d:?}",epoch.owner,epoch.partition);}
  assert_eq!(visible(&registry,&windows),expected);assert!(registry.preview_active_epoch.is_none());
 }
 for index in 0..1048576{if registry.terminal_is_empty(){break}let d=registry.retirement_demands(4096).unwrap();turn(&mut caller,&mut decoder,RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth.max(1)},|cx|cx.with_original_retirement(|cx|registry.close_step_context(cx.retained_grant(),cx).map(|_|()).map_err(Into::into)));assert!(index<1048575,"original epoch registry closure stalled");}
 while !decoder.terminal_is_empty(){let d=decoder.retirement_demands(4096).unwrap();caller.refreshed_turn(crate::original_genesis_tests::grant(),|cx|cx.with_original_retirement(|cx|{decoder.close_on_source(cx)?;Ok(())})).unwrap();}caller.retire(crate::original_genesis_tests::grant());
 assert_within_declared_body();
}
