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
