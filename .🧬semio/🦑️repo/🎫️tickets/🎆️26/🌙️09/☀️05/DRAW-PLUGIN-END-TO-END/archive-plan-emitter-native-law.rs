#[test]
fn real_archive_plan_emits_ordered_roots_then_complete() {
    use semio_plugin_document_media::{archive_root_index::{Root,RootIndex},archive_plan_emitter::ArchivePlanEmitter};
    let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();
    let registry=RequestRegistry::new().for_instance(7);
    let host=Host::new(registry.clone());
    let mut roots=RootIndex::default();
    for (digest,size,pages) in [([17;32],32,1),([34;32],65481,2)] {
        caller.host_turn(|cx|{let grant=cx.retained_grant();let (answer,work)=cx.with_original_source_effect(grant,|_,effect|roots.begin(Root{digest,size,pages},effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?)?;Ok(())}).unwrap();
        while roots.is_pending(){caller.host_turn(|cx|{let grant=cx.retained_grant();let (answer,work)=cx.with_original_source_effect(grant,|_,effect|roots.step(effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?.0)?;Ok(())}).unwrap();}
    }
    caller.host_turn(|cx|{let grant=cx.retained_grant();let (answer,work)=cx.with_original_source_effect(grant,|_,effect|roots.seal(effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?)?;Ok(())}).unwrap();
    assert!(roots.is_sealed());
    let mut emitter=caller.host_turn(|cx|Ok(ArchivePlanEmitter::new(7,7311,cx)?)).unwrap();
    let mut records=Vec::new();let mut complete=false;
    for _ in 0..20000 {
        if caller.host_turn(|cx|emitter.step(&roots,&host,cx)).unwrap(){complete=true;break;}
        for effect in registry.drain(){
            let Effect::InvokeExtension{req,extension_id,capability,request_json,..}=effect else {panic!("unexpected plan effect")};
            assert_eq!(extension_id,"semio.framework");assert_eq!(capability,"document-archive.blob-plan");
            records.push(serde_json::from_str::<serde_json::Value>(&request_json).unwrap());
            assert!(registry.resolve_original(req,&mut Some(Ok(Vec::new()))));registry.release_completed(req);
        }
    }
    assert!(complete);assert_eq!(records.len(),3);
    assert_eq!(records[0],serde_json::json!({"kind":"root","operation":7311,"ordinal":0,"root":"11".repeat(32),"size":32,"pages":1}));
    assert_eq!(records[1],serde_json::json!({"kind":"root","operation":7311,"ordinal":1,"root":"22".repeat(32),"size":65481,"pages":2}));
    assert_eq!(records[2],serde_json::json!({"kind":"complete","operation":7311,"roots":2}));
    assert!(emitter.terminal_is_empty());drop(emitter);
    let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::retain(roots);
    for _ in 0..10000 {if close.terminal_is_empty(){break}caller.host_turn(|cx|{let grant=cx.retained_grant();let (turn,work)=cx.with_original_effect(grant,|_,effect|close.step(grant.maximum_copy_bytes,effect))?.unwrap();cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}Ok(())}).unwrap();}
    assert!(close.terminal_is_empty());drop(close);caller.retire_host().unwrap();
}

#[test]
fn real_archive_plan_cancels_a_drained_unacknowledged_request() {
    use semio_plugin_document_media::{archive_root_index::RootIndex,archive_plan_emitter::ArchivePlanEmitter};
    let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();
    let registry=RequestRegistry::new().for_instance(7);let host=Host::new(registry.clone());let mut roots=RootIndex::default();
    caller.host_turn(|cx|{let grant=cx.retained_grant();let (answer,work)=cx.with_original_source_effect(grant,|_,effect|roots.seal(effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?)?;Ok(())}).unwrap();
    let mut emitter=caller.host_turn(|cx|Ok(ArchivePlanEmitter::new(7,7311,cx)?)).unwrap();let mut pending=None;
    for _ in 0..20000 {caller.host_turn(|cx|emitter.step(&roots,&host,cx)).unwrap();for effect in registry.drain(){let Effect::InvokeExtension{req,..}=effect else {panic!("unexpected plan effect")};pending=Some(req)}if pending.is_some(){break}}
    let req=pending.expect("plan request admitted");let mut closed=false;
    for _ in 0..10000 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|emitter.close(&host,cx))).unwrap(){closed=true;break}}
    assert!(closed&&emitter.terminal_is_empty());assert!(registry.instance_of(req).is_none());let mut late=Some(Ok(vec![]));assert!(!registry.resolve_original(req,&mut late));assert!(late.is_some());drop(emitter);
    let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::retain(roots);
    for _ in 0..10000 {if close.terminal_is_empty(){break}caller.host_turn(|cx|{let grant=cx.retained_grant();let (turn,work)=cx.with_original_effect(grant,|_,effect|close.step(grant.maximum_copy_bytes,effect))?.unwrap();cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}Ok(())}).unwrap();}
    assert!(close.terminal_is_empty());drop(close);caller.retire_host().unwrap();
}
