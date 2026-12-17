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
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(number(issued, "operation")), Generation(number(issued, "generation")), grant, || Some(1), u64::MAX, 1 << 20);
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
