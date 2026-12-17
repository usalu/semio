#[test]
fn populated_svg_path_retires_without_vector_readiness_scans() {
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    use semio_framework_value::retirement::RetireOwned;
    use std::sync::atomic::Ordering;
    let count = __COUNT__;
    let fixture = format!("<svg d=\"{}\"/>", "M0 0 ".repeat(count));
    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 4096 };
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
    let mut wallet = AuthoringWallet::new(stock, 1 << 30);
    let mut input = funded_input(&fixture, &mut wallet, grant);
    let mut output = None;
    let turn = wallet.run_invoked(grant, 1 << 20, |effect| crate::schema::snapshot::SvgDocument::test_create_root(&mut output, effect)).unwrap().unwrap();
    wallet.post(turn.output.unwrap()).unwrap();
    let turn = wallet.run_invoked(grant, 1 << 20, |effect| output.as_mut().unwrap().test_reserve_path_attr(effect)).unwrap().unwrap();
    wallet.post(turn.output.unwrap()).unwrap();
    let turn = wallet.run_invoked(grant, 1 << 20, |effect| output.as_mut().unwrap().test_add_path_attr(effect)).unwrap().unwrap();
    wallet.post(turn.output.unwrap()).unwrap();
    let turn = wallet.run_invoked(grant, 1 << 20, |effect| output.as_mut().unwrap().test_reserve_commands(count, effect)).unwrap().unwrap();
    wallet.post(turn.output.unwrap()).unwrap();
    let turn = wallet.run_invoked(grant, 1 << 20, |effect| output.as_mut().unwrap().test_push_commands(count, effect)).unwrap().unwrap();
    wallet.post(turn.output.unwrap()).unwrap();
    let counter = &crate::schema::snapshot::SVG_PATH_READY_CALLS;
    counter.store(0, Ordering::SeqCst);
    assert!(output.as_ref().unwrap().test_plain_path_ready());
    assert_eq!(counter.load(Ordering::SeqCst), count);
    counter.store(0, Ordering::SeqCst);
    input.as_mut().unwrap().cancel();
    let mut retirement = None;
    if let Some(turn) = wallet.run_invoked(RetainedCloneGrant::default(), 1 << 20, |effect| SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap() {
        assert_eq!(turn.output.unwrap(), Default::default());
    }
    assert!(input.is_some() && output.is_some() && retirement.is_none());
    assert_eq!(counter.load(Ordering::SeqCst), 0);
    let turn = wallet.run_invoked(grant, 1 << 20, |effect| SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap().unwrap();
    wallet.post(turn.output.unwrap()).unwrap();
    let mut retirement = retirement.unwrap();
    assert!(input.is_none() && output.is_none());
    assert!(retirement.original().unwrap().retirement_ready());
    assert_eq!(counter.load(Ordering::SeqCst), 0);
    let mut turns = 0;
    let mut maximum_checks = 0;
    while !retirement.terminal_is_empty() {
        let before = counter.load(Ordering::SeqCst);
        let d = retirement.next_demand(4096).unwrap();
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
        let (turn, _) = wallet.run_settled(g, 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap();
        wallet.post(turn.result.unwrap().progress()).unwrap();
        maximum_checks = maximum_checks.max(counter.load(Ordering::SeqCst) - before);
        turns += 1;
        assert!(turns < 1000000);
    }
    assert!(turns > 0 && maximum_checks < 64);
    println!("path_commands={count} baseline_checks={count} max_checks_per_turn={maximum_checks} retirement_turns={turns}");
}
