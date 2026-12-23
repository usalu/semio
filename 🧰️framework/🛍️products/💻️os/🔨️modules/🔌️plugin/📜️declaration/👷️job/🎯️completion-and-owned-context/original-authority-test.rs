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
