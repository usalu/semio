//! 🔁️ The Poll phase machine hands a resident output back to the guest and never deallocates it from the host.
use super::*;

#[test]
fn a_resident_poll_output_is_closed_by_the_guest_and_never_deallocated_by_the_host() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️output-release.json")).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let next = match Phase::after_decoded_output(case["resident"].as_bool().unwrap()) {
            Phase::CloseOutput => "closeOutput",
            Phase::ReleaseOutput => "releaseOutput",
            other => panic!("{other:?} cannot follow a decoded output"),
        };
        assert_eq!(next, case["next"].as_str().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn input_frontier_accepts_admission_input_failure_and_guest_failure_receipts_only(){
 use OriginalActorFixedKind as K;
 for(kind,accepted)in[(K::InputAdmission{ready:true,input_returned:true,refusal:None},true),(K::InputAdmission{ready:false,input_returned:false,refusal:None},true),(K::InputFailure{input_returned:true,refusal:None},true),(K::Failure{authority:None},true),(K::Failure{authority:Some(semio_framework_value::ValueRefusalKind::InvariantViolated)},true),(K::TurnOutput{ready:false,captured:false,input_pending:false,pointer:0,length:0},false),(K::Admission{ready:true,refusal:None},false),(K::Close{complete:true,blocked:false,refusal:None},false),(K::QuiescentForCoreRetirement,false)]{assert_eq!(input_frontier_receipt(kind),accepted,"{kind:?}")}
}

/// 🧾️ A scalar progress receipt can be retired without borrowing an active parser's decoder.
#[test]
fn inline_decode_progress_yields_then_retires_once() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;
    let grant = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 4_000_000, maximum_capacity_bytes: 16_000_000, maximum_release_bytes: 16_000_000, maximum_depth: 64 };
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../inline-decode.json")).unwrap();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(9412),Generation(1),grant,|| Some(1000),100_000_000,1_000_000);
    let mut receipt = Some(ControlledRetirement::retain(OriginalJsonOutputOutcome {
        value: Ok(RetainedCloneStep::Progress(Default::default())),
        progress: Default::default(), work: 0, reported_work: 0, observed_native_work: 0, receiving_refusal: None,
    }));
    for row in rows {
        caller.turn(grant, |cx| {
            let policy = RetainedCloneGrant { maximum_items: row["items"].as_u64().unwrap() as usize, ..cx.retained_grant() };
            cx.with_retained_loan(policy, |cx| {
                let before = cx.retained_progress();
                let retired = retire_inline_decode(&mut receipt, cx)?.unwrap();
                assert_eq!(retired, row["retired"]);
                assert_eq!(receipt.is_none(), retired);
                assert_eq!(cx.retained_progress().copied_items - before.copied_items, row["spent"].as_u64().unwrap() as usize);
                Ok(())
            })
        }).unwrap();
    }
    let remaining = caller.remaining_grant();
    caller.retire(remaining);
}
