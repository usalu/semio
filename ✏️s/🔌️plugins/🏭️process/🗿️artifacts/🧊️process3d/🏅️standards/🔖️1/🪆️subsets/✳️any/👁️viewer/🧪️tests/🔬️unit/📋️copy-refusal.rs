pub(crate) fn assert_copy_refusal(
    result: Result<semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt, semio_plugin::PluginLifecycleFailure>,
    expected: &str,
) {
    let fault = semio_framework_job::OriginalTurnFailure::from(result.err().expect("mounted Copy refusal"));
    assert_eq!(fault.primary_fault().expect("Copy fault code").code, semio_plugin::FaultCode::new(expected));
}

