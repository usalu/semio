//! 🧪️ Every refusal of a download has its own notice in English and in German, and the notice fits the parameters the refusal carries.

use super::*;
use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_5::ifc_notices;
use semio_ui_locale::{Locale, Terminology};

#[test]
fn every_download_refusal_is_told_in_english_and_german() {
    let notices = notices();
    let errors = semio_framework::validate_fault_notices(&semio_framework::fault_notice_definitions(notices));
    assert!(errors.is_empty(), "{errors:?}");
    for code in ExportFault::ALL.map(ExportFault::code).into_iter().chain(ifc_notices().map(|(code, _, _)| code)) {
        let (_, label) = notices.iter().find(|(known, _)| *known == code).unwrap_or_else(|| panic!("{code} has no notice"));
        let [english, german] = [Locale::En, Locale::De].map(|locale| label.resolve(Terminology::Native, locale));
        assert!(!english.is_empty() && !german.is_empty() && english != german, "{code}: {english} / {german}");
    }
}

#[test]
fn a_step_failure_without_a_code_gets_the_notice_of_the_step_download() {
    use semio_framework_value::ValueError;
    let code = |failure: OriginalTurnFailure| step_refusal(failure).primary_fault().map(|fault| fault.code.0.to_string());
    let failed = step_refusal(ValueError::invariant("box session requires its original source and recipient").into());
    assert_eq!(failed.primary_fault().expect("a coded fault").code.0, ExportFault::StepFailed.code());
    assert!(failed.diagnostic().contains("box session requires its original source and recipient"));
    assert_eq!(code(ValueError::literal(ValueRefusalKind::AllocationFailed, "no memory").into()).as_deref(), Some(ExportFault::Memory.code()));
    assert_eq!(code(ExportFault::BoxRequired.into()).as_deref(), Some(ExportFault::BoxRequired.code()));
    assert_eq!(code(ValueError::literal(ValueRefusalKind::Canceled, "cancelled").into()), None);
}

#[test]
fn a_refused_job_step_keeps_the_code_of_its_reason() {
    let failure = semio_framework_job::OriginalTurnFailure::from(ExportFault::BoxRequired);
    let semio_framework_job::OriginalTurnPrimary::Fault(fault) = failure.primary else { panic!("a download refusal is a coded fault") };
    assert_eq!(fault.code.0, ExportFault::BoxRequired.code());
}
