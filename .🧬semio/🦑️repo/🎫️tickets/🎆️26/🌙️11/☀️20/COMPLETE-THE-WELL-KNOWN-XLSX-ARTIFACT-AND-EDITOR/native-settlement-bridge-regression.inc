
#[test]
fn paid_native_settlement_retains_its_binding_when_retirement_begins() {
    use semio_framework_value::{RetainedCloneStep, RetirementDemand, RetainedWorkOutcome};
    use semio_framework_value_control_contract::OriginalWorkBindingIdentity;

    let mut caller = caller();
    let mut decoder = caller.admitted_decoder();
    let mut original: Option<OriginalWorkBindingIdentity> = None;
    for retirement in [false, true] {
        let mut completed = false;
        for _ in 0..128 {
            measured(&mut caller, &mut decoder, |cx| {
                let mut receipt = None;
                let mut checked = |cx: &mut semio_framework_job::StepContext<'_>| {
                    cx.with_native_settlement(&mut receipt, RetirementDemand { depth: 1, ..Default::default() }, 1, |effect| {
                        if let Some(binding) = original {
                            assert!(binding.matches_effect(effect));
                        } else {
                            original = Some(OriginalWorkBindingIdentity::from_effect(effect));
                        }
                        assert!(effect.performed(1).unwrap());
                        RetainedWorkOutcome {
                            result: Ok(RetainedCloneStep::Complete(Default::default())),
                            work: 1,
                        }
                    })
                };
                completed = account(cx, |cx| {
                    if retirement { cx.with_original_retirement(checked) } else { checked(cx) }
                })?;
                if let Some(receipt) = receipt {
                    account(cx, |_| {
                        assert!(receipt.call.is_ok());
                        assert!(receipt.source_refusal.is_none());
                    });
                }
                Ok(())
            });
            if completed { break; }
        }
        assert!(completed, "native settlement never acquired the original grant");
    }
    super::close(caller, decoder);
}
