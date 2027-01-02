//! 🧪️ Paid Curve field selection and rejection.
use super::*;
use semio_framework_job::OriginalRetirementPump;
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll, retirement::RetireOwned};

fn paid<T>(grant: RetainedCloneGrant, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> T {
    OriginalRetirementPump::new().turn(1 << 20, u64::MAX, || Some(0), grant).unwrap().with_effect(run).unwrap().unwrap().0
}

fn retire<T: RetireOwned>(owner: T, grant: RetainedCloneGrant) {
    let mut slot = Some(owner);
    let mut cursor = Some(paid(grant, |effect| semio_framework_value::admit_owned_retirement(&mut slot, effect)).result.unwrap().unwrap().0);
    for _ in 0..4096 {
        if cursor.is_none() { return; }
        if let RetainedWorkPoll::Complete(turn) = paid(grant, |effect| semio_framework_value::close_factory_ticket(&mut cursor, grant.maximum_copy_bytes, effect)) { turn.result.unwrap(); }
    }
    panic!("Curve seed owner did not retire");
}

#[test]
fn scoped_projection_funds_each_frontier_and_gates_the_output() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("fixture.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
    let limits = || JsonReadLimits { maximum_bytes: 16_384, maximum_allocation_bytes: 65_536, maximum_depth: 24, maximum_items: 2048 };
    for case in cases.as_array().unwrap() {
        let mut frame = case["frame"].as_object().unwrap().clone();
        if let Some(byte) = case["revisionByte"].as_u64() {
            frame.insert("sourceRevision".into(), serde_json::json!(vec![byte; 32]));
        }
        let root = semio_framework_pack_json::from_json_str(&serde_json::Value::Object(frame).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut reader = CurveSeedRead { projection: None, parsed: Some(root), session: None, source: None, revision: [1; 32], identity: ToolRunIdentity::new(semio_framework_tool_run::ToolRunId { app_instance_id: 0, run: 0 }, [1; 32]), publication: 0, frame_verified: false, binding: None, phase: Phase::Index };
        let mut callback = |_| true;
        let mut control = NativeDecodeControl::new_retained(&mut callback);
        while let Some((quote, work)) = reader.next_quote().unwrap() {
            let insufficient = RetainedCloneGrant { maximum_copy_bytes: quote.copy_bytes - 1, ..grant };
            let denied = paid(insufficient, |effect| reader.advance(limits(), &mut control, effect));
            assert_eq!(denied.work, 0);
            assert!(matches!(denied.result.unwrap(), CurveSeedReadStep::Yielded));
            let exact = RetainedCloneGrant { maximum_copy_bytes: quote.copy_bytes, ..grant };
            let turn = paid(exact, |effect| reader.advance(limits(), &mut control, effect));
            assert!((1..=u128::from(work)).contains(&turn.work));
            match turn.result.unwrap() {
                CurveSeedReadStep::Progress(progress) | CurveSeedReadStep::Refused(progress) => assert!(progress.fits(exact)),
                _ => panic!("a quoted Curve stage did not run"),
            }
        }
        if case["accept"].as_bool().unwrap() {
            assert!(matches!(paid(grant, |effect| reader.advance(limits(), &mut control, effect)).result.unwrap(), CurveSeedReadStep::Ready));
            let (quote, work) = CurveSeedRead::output_quote();
            let denied = paid(RetainedCloneGrant { maximum_copy_bytes: quote.copy_bytes - 1, ..grant }, |effect| reader.take(&mut control, effect));
            assert_eq!(denied.work, 0);
            assert!(denied.result.unwrap().is_none());
            let ready = paid(grant, |effect| reader.take(&mut control, effect));
            assert_eq!(ready.work, u128::from(work));
            let (projection, _) = ready.result.unwrap().unwrap();
            assert!(matches!(projection.member(0), Some(DslValue::Object(_))));
            retire(projection, grant);
        } else {
            assert!(paid(grant, |effect| reader.take(&mut control, effect)).result.is_err());
        }
        retire(reader, grant);
    }
}
