#[test]
fn native_work_settlement_follows_only_the_original_decoder() {
    use semio_framework_value_control_contract::OriginalWorkBindingIdentity;

    let mut caller = caller();
    let mut original = caller.admitted_decoder();
    let mut foreign = caller.admitted_decoder();
    let mut binding: Option<OriginalWorkBindingIdentity> = None;
    for turn in 0..3 {
        let matches_original = turn != 1;
        let decoder = if matches_original { &mut original } else { &mut foreign };
        let mut completed = false;
        for _ in 0..128 {
            measured(&mut caller, decoder, |cx| {
                let mut out = None;
                let opened = account(cx, |cx| {
                    cx.with_native_receiving(&mut out, |native, grant| {
                        let Some((observed, work)) = native.with_effect_reported(grant, 1, |_, effect| {
                            let actual = OriginalWorkBindingIdentity::from_effect(effect);
                            assert!(actual.source_turn().is_some());
                            assert!(effect.performed(1)?);
                            Ok::<_, semio_framework_value::ValueError>(actual)
                        })? else {
                            return Ok(());
                        };
                        assert_eq!(work, 2);
                        let observed = observed?;
                        match binding {
                            Some(saved) => {
                                assert_eq!(saved.source_turn(), observed.source_turn());
                                assert_eq!(saved.same_work(&observed), matches_original);
                                assert_eq!(saved == observed, matches_original);
                            }
                            None => binding = Some(observed),
                        }
                        completed = true;
                        Ok(())
                    })
                })?;
                if opened {
                    let outcome = out.take().expect("opened scope retains its original outcome");
                    account(cx, |_| {
                        assert!(outcome.source_refusal.is_none());
                        assert!(outcome.call.is_ok());
                    });
                    cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(), Default::default())?;
                }
                Ok(())
            });
            if completed { break; }
        }
        assert!(completed, "the admitted decoder never served original work");
    }

    measured(&mut caller, &mut original, |cx| {
        let given = cx.retained_grant();
        let same = cx.with_original_source_effect(given, |_, effect| binding.unwrap().matches_effect(effect))?;
        assert_eq!(same.map(|(matches, _)| matches), Some(false));
        Ok(())
    });
    for _ in 0..4096 {
        if foreign.terminal_is_empty() { break; }
        caller.bare_turn(quantum(), |cx| cx.with_original_retirement(|cx| {
            foreign.close_on_source(cx)?;
            Ok(())
        })).unwrap();
    }
    assert!(foreign.terminal_is_empty());
    super::close(caller, original);
}
