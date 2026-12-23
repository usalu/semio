use super::*;

#[test]
fn only_a_busy_lifecycle_authority_requeues_a_resume() {
    assert!(resume_waits_for_lifecycle(&reactor_close_fault("lifecycle authority busy")));
    assert!(!resume_waits_for_lifecycle(&reactor_close_fault("instance has no acknowledged live lifetime")));
}

#[test]
fn an_undecodable_resume_output_names_its_kind_in_a_framework_fault() {
    let fault = undecodable_resume_output("effect");
    assert_eq!(fault.code.0, "plugin.resume-output-undecodable");
    assert!(fault.message.contains("effect"));
}
