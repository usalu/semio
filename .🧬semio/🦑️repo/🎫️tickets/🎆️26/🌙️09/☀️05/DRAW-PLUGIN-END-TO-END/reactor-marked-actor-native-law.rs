/// 🧯️ A marked host request yields the actual actor close until its original Source retires it.
#[semio_framework_async_macros::async_test]
async fn reactor_native_close_allows_marked_request_owner_to_finish() {
    let _arena=semio_plugin_testing_laws::FixtureUiArena::admit();
    let mut caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();
    use semio_framework::{MediaType,MediaClass,MediaForm,kernel::{ActorInstanceCloseRequest,ActorInstanceLifecycleReceipt as Receipt,Event}};
    let instance=991u32;
    let runtime=semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::<TestRuntimeApps>::new(semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::reactor_native_lifecycle_policy()).unwrap();
    let turn_state=std::pin::pin!(semio_plugin_reactor_turn::ReactorTurnState::new());
    semio_plugin_runtime_instances::inst_descriptor::install_plugin_bundle(&runtime,__semio_plugin_bundle().await.unwrap());
    let captured=reactor_native_lifecycle_open_poll(&runtime,turn_state.as_ref(),vec![reactor_native_lifecycle_open(instance,8,"native-marked-close".into())],&mut caller).await.lifecycle_receipt.unwrap();
    let Receipt::Captured{lifetime,..}=captured else{panic!("capture receipt")};reactor_native_lifecycle_ack(&runtime,turn_state.as_ref(),captured,&mut caller).await;
    let actor=semio_plugin_reactor_tasks::tasks_extension_continuation::host_for_instance(instance);
    let mut receiver=caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|actor.blob_write_retained_inert_funded(MediaType{class:MediaClass::Data,form:MediaForm::Value},vec![7;8192],effect))?.unwrap();cx.consume_work(work);let(receiver,progress)=answer.map_err(|_|semio_framework_value::ValueError::invariant("request admission refused"))?;cx.consume_retained(progress)?;Ok(receiver)}).unwrap();
    caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|receiver.request_cancel(effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?.progress())?;Ok(())}).unwrap();
    let identity=caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|receiver.cancellation_identity(effect))?.unwrap();cx.consume_work(work);let(identity,progress)=answer?.unwrap();cx.consume_retained(progress)?;Ok(identity)}).unwrap();
    let accepted=reactor_native_lifecycle_poll(&runtime,turn_state.as_ref(),vec![Event::InstanceClose(ActorInstanceCloseRequest{lifetime,request_sequence:9})],&mut caller).await.lifecycle_receipt.unwrap();reactor_native_lifecycle_ack(&runtime,turn_state.as_ref(),accepted,&mut caller).await;
    for _ in 0..128{let turn=reactor_native_lifecycle_poll(&runtime,turn_state.as_ref(),Vec::new(),&mut caller).await;assert!(!matches!(turn.lifecycle_receipt,Some(Receipt::Retired{..})));}
    assert!(receiver.is_pending());let mut drained=false;
    for _ in 0..10000{if drained{break}caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|actor.cancel_retained_step(&identity,&mut drained,effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?.progress())?;Ok(())}).unwrap();}assert!(drained);
    for _ in 0..128{if receiver.terminal_is_empty(){break}caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_effect(grant,|_,effect|receiver.close_step(effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?.progress())?;Ok(())}).unwrap();}assert!(receiver.terminal_is_empty());drop(receiver);
    let mut retired=None;for _ in 0..16384{let turn=reactor_native_lifecycle_poll(&runtime,turn_state.as_ref(),Vec::new(),&mut caller).await;if let Some(receipt@Receipt::Retired{..})=turn.lifecycle_receipt{retired=Some(receipt);break}}let retired=retired.expect("actor close did not retire after original request cleanup");
    for _ in 0..8{reactor_native_lifecycle_ack(&runtime,turn_state.as_ref(),retired,&mut caller).await;if runtime.guest_lifetimes.borrow().get(instance).is_none(){break}}assert!(runtime.guest_lifetimes.borrow().get(instance).is_none());caller.retire_host().unwrap();
}
