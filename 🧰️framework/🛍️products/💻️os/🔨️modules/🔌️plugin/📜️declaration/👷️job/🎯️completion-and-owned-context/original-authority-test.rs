use super::*;
use semio_framework_job::{Generation, OperationId, RevisionId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};
use serde_json::Value;

#[test]
fn original_read_matches_the_exact_mounted_publication() {
    fn number(value: &Value, key: &str) -> u64 { value[key].as_u64().unwrap() }
    let law: Value = serde_json::from_str(include_str!("original-authority.json")).unwrap();
    let issued = &law["issued"];
    let registry = semio_plugin_actor_host::requests::RequestRegistry::new();
    let host = Host::new(registry.for_instance(number(issued, "instance") as u32));
    let authority = DocumentOriginalReadAdmission {
        host: &host, wake: None, document: issued["document"].as_str().unwrap(),
        operation: Operation::new(OperationId(number(issued, "operation")), RevisionId(0), Generation(number(issued, "generation")), 1),
        revision: [number(issued, "revisionByte") as u8; 32],
        work: (OperationId(number(issued, "workOperation")), Generation(number(issued, "workGeneration"))),
    }.capture();
    for row in law["candidates"].as_array().unwrap() {
        let captured = AppOperationContext {
            app_instance_id: number(row, "instance") as u32, parent_document_id: row["document"].as_str().unwrap().into(),
            operation_id: number(row, "operation"), generation: number(row, "generation"),
            canonical_base_revision: [number(row, "revisionByte") as u8; 32], retained: Default::default(), authoring_seed: String::new(),
        };
        assert_eq!(authority.matches(&captured), row["allowed"].as_bool().unwrap());
    }
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 16,
        maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    for row in law["workCandidates"].as_array().unwrap() {
        let mut worker = OriginalJobFixtureCaller::admit(OperationId(number(row, "operation")), Generation(number(row, "generation")), grant, || Some(1), u64::MAX, 1 << 20);
        worker.retain_dispatch().unwrap();
        assert_eq!(worker.turn(grant, |cx| Ok(authority.matches_work(cx))).unwrap(), row["allowed"].as_bool().unwrap(), "{row}");
        worker.retire(grant);
    }
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(number(issued, "workOperation")), Generation(number(issued, "workGeneration")), grant, || Some(1), u64::MAX, 1 << 20);
    caller.retain_dispatch().unwrap();
    let mut owner = ControlledRetirement::new(authority).unwrap_or_else(|_| panic!("controlled Original read authority"));
    for _ in 0..64 {
        if owner.terminal_is_empty() { break; }
        caller.retirement_turn(grant, |cx| {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = owner.next_demand(body)?;
            semio_framework_job::close_original_source_effect_step(cx, demand, |effect| owner.step(body, effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(owner.terminal_is_empty());
    caller.retire(grant);
    assert!(registry.pending_ids().is_empty());
}

#[test]
fn original_read_refuses_unqualified_or_unwoken_issuers() {
    use semio_plugin_decl_tool_records::{ArtifactToolRegistration,ToolOwnerWitness};
    let registry=semio_plugin_actor_host::requests::RequestRegistry::new();
    let host=Host::new(registry.for_instance(4));
    let operation=Operation::new(OperationId(17),RevisionId(0),Generation(21),1);
    let mut registration=ArtifactToolRegistration{
        owner:ToolOwnerWitness::of::<()>(),key:semio_framework::ToolFactoryKey::new("layout","export"),schema_id:"fixture".into(),
        contract:semio_framework::ToolExecutionContract::resumable(1024,64,100,1024,1000,1,1),factory_type_id:std::any::TypeId::of::<()>(),factory_type_name:"fixture",
        publication_lanes:&[],latest_wins_target:|_|None,latest_wins_command_disposer:||None,document_original_read:false,
    };
    assert!(DocumentOriginalReadAdmission::for_tool(&registration,4,&host,"signed/layout-1",operation,[51;32],None,(OperationId(90),Generation(3))).is_none());
    registration.document_original_read=true;
    assert!(DocumentOriginalReadAdmission::for_tool(&registration,5,&host,"signed/layout-1",operation,[51;32],None,(OperationId(90),Generation(3))).is_none());
    let authority=DocumentOriginalReadAdmission::for_tool(&registration,4,&host,"signed/layout-1",operation,[51;32],None,(OperationId(90),Generation(3))).unwrap().capture();
    let grant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(90),Generation(3),grant,||Some(1),u64::MAX,1<<20);
    caller.retain_dispatch().unwrap();
    assert!(caller.turn(grant,|cx|Ok(crate::DocumentOriginalReadSession::begin(&authority,"link",[1;32],cx).is_err_and(|failure|format!("{failure:?}").contains("original read has no mounted wake")))).unwrap());
    assert!(registry.pending_ids().is_empty());
    let mut owner=ControlledRetirement::new(authority).unwrap_or_else(|_|panic!("controlled Original read authority"));
    for _ in 0..64{if owner.terminal_is_empty(){break}caller.retirement_turn(grant,|cx|{let body=cx.retained_grant().maximum_copy_bytes;let demand=owner.next_demand(body)?;semio_framework_job::close_original_source_effect_step(cx,demand,|effect|owner.step(body,effect))?;Ok(())}).unwrap();}
    assert!(owner.terminal_is_empty());caller.retire(grant);
}


#[test]
fn retained_current_ranges_publish_one_exact_page_or_retire_it() {
    use crate::{DocumentCurrentByteReadSession, DocumentOriginalReadWake};
    use semio_framework::kernel::Effect;
    use semio_plugin_actor_host::requests::RequestRegistry;

    let fixture: Value = serde_json::from_str(include_str!("../📖️original-read/🧪️tests/🔣️current-range.json")).unwrap();
    let law = &fixture["lifecycle"];
    let integer = |row: &Value, name: &str| row[name].as_u64().unwrap();
    let bytes = |row: &Value, name: &str| row[name].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>();
    let registry = RequestRegistry::new();
    let host = Host::new(registry.for_instance(integer(law, "hostInstance") as u32));
    let operation = OperationId(integer(law, "operation"));
    let generation = Generation(integer(law, "generation"));
    let revision = [integer(law, "revisionByte") as u8; 32];
    let work = (OperationId(integer(law, "workOperation")), Generation(integer(law, "workGeneration")));
    let url = law["url"].as_str().unwrap();
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 16, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(work.0, work.1, grant, || Some(1), u64::MAX, 1 << 20);
    caller.retain_dispatch().unwrap();
    let mut wake = None;
    assert!(caller.turn(grant, |cx| DocumentOriginalReadWake::admit(&mut wake, cx)).unwrap());
    let authority = DocumentOriginalReadAdmission {
        host: &host, wake: wake.as_ref(), document: law["document"].as_str().unwrap(),
        operation: Operation::new(operation, RevisionId(0), generation, 1), revision, work,
    }.capture();
    let mut session = caller.turn(grant, |cx| DocumentCurrentByteReadSession::begin(&authority, url, cx)).unwrap().unwrap();
    assert_eq!(session.length() as u64, integer(&fixture, "fileLength"));

    for (name, payload) in [("fulfilled", "bytes"), ("refused", "message"), ("cancelled", "lateBytes")] {
        let row = &law[name];
        let offset = integer(row, "offset");
        let body = if name == "refused" { vec![0; integer(row, "length") as usize] } else { bytes(row, payload) };
        assert!(caller.turn(grant, |cx| session.request_page(offset as usize, body.len(), cx)).unwrap());
        caller.turn(grant, |cx| session.advance(cx)).unwrap();
        assert!(session.waiting());
        assert!(wake.as_ref().unwrap().is_waiting());
        assert!(session.page().is_none());
        let effects = registry.drain();
        let [Effect::CurrentByteRange {req, operation: op, generation: gen, revision: seen, url: key, offset: from, length: count}] = effects.as_slice() else { panic!("one current range effect"); };
        assert_eq!((*op, *gen, *seen, key.as_str(), *from, *count as usize), (operation.0, generation.0, revision, url, offset, body.len()));
        if name == "fulfilled" {
            let mut receipt = Some(Ok(body.clone()));
            if let Some(wake) = registry.accept_document_original(*req, &mut receipt).unwrap() { wake.wake(); }
            registry.release_document_original(*req);
            assert!(receipt.is_none());
            for _ in 0..64 {
                if session.page().is_some() { break; }
                caller.turn(grant, |cx| session.advance(cx)).unwrap();
            }
            assert_eq!(session.page(), Some((offset as usize, body.as_slice())));
            let address = session.page().unwrap().1.as_ptr();
            let moved = caller.turn(grant, |cx| session.transfer_page(cx)).unwrap().unwrap();
            assert_eq!(moved.as_ptr(), address);
            assert_eq!(moved, body);
            assert!(session.page().is_none());
            let mut owner = ControlledRetirement::retain(moved);
            for _ in 0..64 {
                if owner.terminal_is_empty() { break; }
                caller.retirement_turn(grant, |cx| {
                    let body = cx.retained_grant().maximum_copy_bytes;
                    let demand = owner.next_demand(body)?;
                    semio_framework_job::close_original_source_effect_step(cx, demand, |effect| owner.step(body, effect))?;
                    Ok(())
                }).unwrap();
            }
            assert!(owner.terminal_is_empty());
            let mut retired = false;
            for _ in 0..64 {
                retired = caller.retirement_turn(grant, |cx| session.retire_page(cx)).unwrap();
                if retired { break; }
            }
            assert!(retired);
        } else if name == "refused" {
            let mut receipt = Some(Err(semio_framework::Fault::from(row[payload].as_str().unwrap())));
            if let Some(wake) = registry.accept_document_original(*req, &mut receipt).unwrap() { wake.wake(); }
            registry.release_document_original(*req);
            caller.turn(grant, |cx| session.advance(cx)).unwrap();
            assert!(session.refused());
            assert!(session.page().is_none());
            for _ in 0..64 {
                if caller.retirement_turn(grant, |cx| session.retire_page(cx)).unwrap() { break; }
                caller.turn(grant, |cx| session.advance(cx)).unwrap();
            }
            assert!(!session.refused());
        } else {
            for _ in 0..64 {
                if caller.retirement_turn(grant, |cx| session.close(cx)).unwrap() { break; }
            }
            let mut receipt = Some(Ok(body));
            assert!(registry.accept_document_original(*req, &mut receipt).ok().flatten().is_none());
            assert!(receipt.is_some());
        }
    }

    assert!(session.terminal_is_empty());
    let mut authority = ControlledRetirement::retain(authority);
    let mut wake = ControlledRetirement::retain(wake.unwrap());
    for _ in 0..64 {
        if authority.terminal_is_empty() && wake.terminal_is_empty() { break; }
        caller.retirement_turn(grant, |cx| {
            let body = cx.retained_grant().maximum_copy_bytes;
            if !authority.terminal_is_empty() {
                let demand = authority.next_demand(body)?;
                semio_framework_job::close_original_source_effect_step(cx, demand, |effect| authority.step(body, effect))?;
            } else {
                let demand = wake.next_demand(body)?;
                semio_framework_job::close_original_source_effect_step(cx, demand, |effect| wake.step(body, effect))?;
            }
            Ok(())
        }).unwrap();
    }
    assert!(authority.terminal_is_empty() && wake.terminal_is_empty());
    caller.retire(grant);
    assert!(registry.pending_ids().is_empty());
}
