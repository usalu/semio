//! 🧪️ The original fault window preserves boundary bytes and paid retirement.
use super::*;
use crate::{FaultCode, FaultOrigin};

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 8192, maximum_release_bytes: 65536, maximum_depth: 128 }
}

fn retire(owner: &mut CappedFaultPublication) {
    for _ in 0..4096 {
        if owner.terminal_is_empty() { return; }
        let result = semio_framework_value_clone_source_testing::drive::drive(grant(), 65536, |effect| {
            let turn = owner.close_step(effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work })
        });
        result.result.unwrap();
    }
    panic!("capped fault did not retire");
}

#[test]
fn capped_fault_preserves_exact_boundary_and_overflow_progress() {
    for (length, expected, code) in [(282, 479, "fixture"), (283, 480, "fixture"), (284, 481, "interactive-job.fault-capacity")] {
        let mut fault = Some(Fault::new(FaultOrigin::Framework, FaultCode::new("fixture"), "x".repeat(length)));
        let (mut owner, _) = CappedFaultPublication::admit(&mut fault, grant()).result.unwrap().unwrap();
        assert!(fault.is_none());
        for _ in 0..4096 {
            if owner.bytes().unwrap().is_some() { break; }
            let before = owner.cursor.written();
            assert_eq!(owner.advance(RetainedCloneGrant { maximum_items: 0, ..grant() }).result.unwrap().progress(), Default::default());
            assert_eq!(owner.cursor.written(), before);
            owner.advance(grant()).result.unwrap();
        }
        let bytes = owner.bytes().unwrap().expect("terminal bytes");
        let decoded: serde_json::Value = serde_json::from_slice(bytes).unwrap();
        assert_eq!(decoded["code"], code);
        if expected <= CAPACITY { assert_eq!(bytes.len(), expected); assert_eq!(decoded["message"], "x".repeat(length)); }
        retire(&mut owner);
    }
    let progress = RetainedCloneProgress { copied_items: 7, copied_bytes: 3, retained_capacity_bytes: 4, released_bytes: 5 };
    let mut fault = Some(Fault::new(FaultOrigin::Framework, FaultCode::new("fixture"), "x".repeat(284)).with_retained_progress(progress));
    let (mut owner, _) = CappedFaultPublication::admit(&mut fault, grant()).result.unwrap().unwrap();
    for _ in 0..4096 { if owner.bytes().unwrap().is_some() { break; } owner.advance(grant()).result.unwrap(); }
    let decoded: serde_json::Value = serde_json::from_slice(owner.bytes().unwrap().unwrap()).unwrap();
    assert_eq!(decoded["retainedProgress"]["copiedItems"], 7);
    assert_eq!(decoded["retainedProgress"]["copiedBytes"], 3);
    assert_eq!(decoded["retainedProgress"]["retainedCapacityBytes"], 4);
    assert_eq!(decoded["retainedProgress"]["releasedBytes"], 5);
    retire(&mut owner);
    let mut domain = semio_framework_value::DslValue::Null;
    for _ in 0..65 { domain = semio_framework_value::DslValue::Array(vec![domain]); }
    let mut source = Fault::new(FaultOrigin::Framework, FaultCode::new("fixture"), "deep domain").with_retained_progress(progress);
    source.domain = Some(Box::new(domain));
    let mut source = Some(source);
    let (mut owner, _) = CappedFaultPublication::admit(&mut source, grant()).result.unwrap().unwrap();
    for _ in 0..4096 { if owner.bytes().unwrap().is_some() { break; } owner.advance(grant()).result.unwrap(); }
    let decoded: serde_json::Value = serde_json::from_slice(owner.bytes().unwrap().expect("depth refusal terminal")).unwrap();
    assert_eq!(decoded["code"], "interactive-job.fault-capacity");
    assert_eq!(decoded["retainedProgress"]["copiedItems"], 7);
    retire(&mut owner);
}
