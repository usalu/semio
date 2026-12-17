#[test]
fn real_reactor_close_yields_to_marked_request_owner() {
    use semio_plugin_reactor_lifecycle::{REACTOR_CLOSES,instance_lifetime::NativeCloseKey,life_reactor_close::{ReactorCloseRegistry,reserve_reactor_close,activate_reactor_close,reactor_close_complete,release_reactor_close}};
    use semio_plugin_reactor_tasks::REGISTRY;
    use semio_plugin_reactor_turn::{ReactorTurnState,turn_close_step::step_reactor_close};
    use semio_plugin_reactor_turn_limits::retire_while_progress_fallible;
    let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();let instance=991u32;
    let registry=REGISTRY.with(|registry|registry.for_instance(instance));let host=Host::new(registry.clone());
    let mut receiver=caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|host.blob_write_retained_inert_funded(MediaType{class:MediaClass::Data,form:MediaForm::Value},vec![7;8192],effect))?.unwrap();cx.consume_work(work);let(receiver,progress)=answer.map_err(|_|semio_framework_value::ValueError::invariant("request admission refused"))?;cx.consume_retained(progress)?;Ok(receiver)}).unwrap();
    let key=NativeCloseKey{lifetime:semio_framework::kernel::ActorInstanceLifetime{activation_generation:1,instance_id:instance,guest_lifetime:1},allocation:1};reserve_reactor_close(key).unwrap();activate_reactor_close(key).unwrap();
    let state=std::pin::pin!(ReactorTurnState::new());let mut blocked=false;
    for _ in 0..2048{let step=caller.host_turn(|cx|step_reactor_close(state.as_ref(),cx)).unwrap();if !step{blocked=true;break}}assert!(blocked,"original-owned request did not stop the close ladder before its mark");assert!(receiver.is_pending());
    caller.host_turn(|cx|{let grant=cx.retained_grant();let(step,work)=cx.with_original_source_effect(grant,|_,effect|receiver.request_cancel(effect))?.unwrap();cx.consume_work(work);cx.consume_retained(step?.progress())?;Ok(())}).unwrap();
    let identity=caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|receiver.cancellation_identity(effect))?.unwrap();cx.consume_work(work);let(identity,progress)=answer?.unwrap();cx.consume_retained(progress)?;Ok(identity)}).unwrap();
    caller.host_turn(|cx|{let before=cx.fuel_remaining();retire_while_progress_fallible(cx,128,|cx|step_reactor_close(state.as_ref(),cx))?;assert_eq!(before-cx.fuel_remaining(),1,"blocked request consumed the close batch");Ok(())}).unwrap();
    let mut drained=false;for _ in 0..10000{if drained{break}caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|host.cancel_retained_step(&identity,&mut drained,effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?.progress())?;Ok(())}).unwrap();}assert!(drained);assert!(registry.drain().is_empty());
    for _ in 0..128{if receiver.terminal_is_empty(){break}caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_effect(grant,|_,effect|receiver.close_step(effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?.progress())?;Ok(())}).unwrap()}assert!(receiver.terminal_is_empty());drop(receiver);
    let mut complete=false;for _ in 0..8192{caller.host_turn(|cx|step_reactor_close(state.as_ref(),cx)).unwrap();if reactor_close_complete(key).unwrap(){complete=true;break}}assert!(complete);release_reactor_close(key).unwrap();assert!(state.as_ref().terminal_is_empty());caller.retire_host().unwrap();
}
