#[test]
fn paid_drained_cancellation_preserves_other_request() {
    let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();
    let registry=RequestRegistry::new().for_instance(7);
    let host=Host::new(registry.clone());
    let mut receivers=Vec::new();
    for _ in 0..2 {
        let receiver=caller.host_turn(|cx| {
            let grant=cx.retained_grant();
            let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|host.blob_write_retained_inert_funded(MediaType{class:MediaClass::Data,form:MediaForm::Value},vec![1,2,3],effect))? else { panic!("admission deferred") };
            cx.consume_work(work);
            let (receiver,progress)=result.map_err(|_|semio_framework_value::ValueError::invariant("request admission refused"))?;
            cx.consume_retained(progress)?;
            Ok(receiver)
        }).unwrap();
        receivers.push(receiver);
    }
    let mut effects=registry.drain().into_iter();
    let Effect::BlobWrite{req:first,..}=effects.next().unwrap() else { panic!("wrong first effect") };
    let Effect::BlobWrite{req:second,..}=effects.next().unwrap() else { panic!("wrong second effect") };
    assert!(effects.next().is_none());
    registry.append_chunk(first,&vec![73;8192],false,65536);
    caller.host_turn(|cx| {
        let grant=cx.retained_grant();
        let (step,work)=cx.with_original_source_effect(grant,|_,effect|receivers[0].request_cancel(effect))?.expect("cancel source");
        cx.consume_work(work);cx.consume_retained(step?.progress())?;Ok(())
    }).unwrap();
    let mut racing=Some(Ok(vec![8]));assert!(!registry.resolve_original(first,&mut racing));assert!(racing.is_some());
    let identity=caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|receivers[0].cancellation_identity(effect))?.expect("identity source");cx.consume_work(work);let(identity,progress)=answer?.expect("identity funded");cx.consume_retained(progress)?;Ok(identity)}).unwrap();
    let mut drained=false;
    for _ in 0..2048 {
        if !receivers[0].is_pending() { break; }
        caller.host_turn(|cx| {
            let grant=cx.retained_grant();
            let (step,work)=cx.with_original_source_effect(grant,|_,effect|host.cancel_retained_step(&identity,&mut drained,effect))?.expect("scan source");
            cx.consume_work(work);cx.consume_retained(step?.progress())?;Ok(())
        }).unwrap();
    }
    assert!(!receivers[0].is_pending());
    assert!(receivers[1].is_pending());
    assert!(registry.instance_of(first).is_none());
    assert!(registry.instance_of(second).is_some());
    let mut late=Some(Ok(vec![9]));assert!(!registry.resolve_original(first,&mut late));assert!(late.is_some());
    assert!(registry.resolve_original(second,&mut Some(Ok(vec![]))));registry.release_completed(second);
    assert!(drained);
    for receiver in &mut receivers {
        for _ in 0..128 {
            if receiver.terminal_is_empty() { break; }
            caller.host_turn(|cx| {
                let grant=cx.retained_grant();
                let (step,work)=cx.with_original_effect(grant,|_,effect|receiver.close_step(effect))?.expect("close source");
                cx.consume_work(work);cx.consume_retained(step?.progress())?;Ok(())
            }).unwrap();
        }
        assert!(receiver.terminal_is_empty());
    }
    caller.retire_host().unwrap();
}

#[test]
fn paid_queued_cancellation_preserves_outbound_order() {
    let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();let registry=RequestRegistry::new().for_instance(7);let host=Host::new(registry.clone());let mut receivers=Vec::new();
    for byte in [1u8,2,3] {let receiver=caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|host.blob_write_retained_inert_funded(MediaType{class:MediaClass::Data,form:MediaForm::Value},vec![byte;8192],effect))?.unwrap();cx.consume_work(work);let(receiver,progress)=answer.map_err(|_|semio_framework_value::ValueError::invariant("admission refused"))?;cx.consume_retained(progress)?;Ok(receiver)}).unwrap();receivers.push(receiver)}
    caller.host_turn(|cx|{let grant=cx.retained_grant();let(step,work)=cx.with_original_source_effect(grant,|_,effect|receivers[1].request_cancel(effect))?.unwrap();cx.consume_work(work);cx.consume_retained(step?.progress())?;Ok(())}).unwrap();
    let mut unrelated=registry.begin_cancel_instance(8);let mut unrelated_done=false;for _ in 0..2048{if matches!(registry.cancel_instance_step(&mut unrelated),semio_plugin_actor_host::requests::RequestCloseStep::Complete){unrelated_done=true;break}}assert!(unrelated_done,"marked request stalled another actor's shutdown");
    let mut ids=Vec::new();let mut bytes=Vec::new();for event in registry.drain(){let Effect::BlobWrite{req,bytes:data,..}=event else{panic!("unexpected effect")};ids.push(req);bytes.push(data[0]);}assert_eq!(bytes,[1,3]);assert_eq!(ids.len(),2);
    let identity=caller.host_turn(|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|receivers[1].cancellation_identity(effect))?.unwrap();cx.consume_work(work);let(identity,progress)=answer?.unwrap();cx.consume_retained(progress)?;Ok(identity)}).unwrap();
    let mut drained=false;let mut released=0;for _ in 0..10000 {if drained{break}let(result,physical)=observe_retirement_allocations(||caller.host_turn(|cx|{let grant=cx.retained_grant();let(step,work)=cx.with_original_source_effect(grant,|_,effect|host.cancel_retained_step(&identity,&mut drained,effect))?.unwrap();cx.consume_work(work);let progress=step?.progress();cx.consume_retained(progress)?;Ok(progress)}));let progress=result.unwrap();assert_eq!(physical,(progress.retained_capacity_bytes,progress.released_bytes));released+=physical.1;assert!(registry.drain().is_empty());}assert!(drained);assert!(!receivers[1].is_pending());assert!(released>=8192);
    assert!(registry.drain().is_empty());
    for id in ids{assert!(registry.resolve_original(id,&mut Some(Ok(Vec::new()))));registry.release_completed(id)}
    for receiver in &mut receivers{for _ in 0..128{if receiver.terminal_is_empty(){break}caller.host_turn(|cx|{let grant=cx.retained_grant();let(step,work)=cx.with_original_effect(grant,|_,effect|receiver.close_step(effect))?.unwrap();cx.consume_work(work);cx.consume_retained(step?.progress())?;Ok(())}).unwrap()}assert!(receiver.terminal_is_empty())}caller.retire_host().unwrap();
}
