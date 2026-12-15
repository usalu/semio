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
