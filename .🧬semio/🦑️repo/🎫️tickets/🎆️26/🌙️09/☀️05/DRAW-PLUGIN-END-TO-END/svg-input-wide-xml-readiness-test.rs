#[test]
fn populated_wide_xml_retires_without_vector_readiness_scans() {
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    use semio_framework_value::retirement::RetireOwned;
    use std::sync::atomic::Ordering;
    let count = __COUNT__;
    let fixture = format!("<svg>{}</svg>", "<g/>".repeat(count));
    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 4096 };
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
    let mut wallet = AuthoringWallet::new(stock, 1 << 30);
    let mut input = funded_input(&fixture, &mut wallet, grant);
    let turn = wallet.run_invoked(grant, 1 << 20, |effect| crate::schema::snapshot::XmlDocument::test_create_root(&mut input.as_mut().unwrap().pending, effect)).unwrap().unwrap();
    wallet.post(turn.output.unwrap()).unwrap();
    let turn = wallet.run_invoked(grant, 1 << 20, |effect| input.as_mut().unwrap().pending.as_mut().unwrap().test_reserve_children(count, effect)).unwrap().unwrap();
    wallet.post(turn.output.unwrap()).unwrap();
    for _ in 0..count {
        let turn = wallet.run_invoked(grant, 1 << 20, |effect| input.as_mut().unwrap().pending.as_mut().unwrap().test_push_child(effect)).unwrap().unwrap();
        wallet.post(turn.output.unwrap()).unwrap();
    }
    let counter = &crate::schema::snapshot::XML_NODE_READY_CALLS;
    counter.store(0, Ordering::SeqCst);
    assert!(input.as_ref().unwrap().pending.as_ref().unwrap().test_plain_children_ready());
    assert_eq!(counter.load(Ordering::SeqCst), count);
    counter.store(0, Ordering::SeqCst);
    input.as_mut().unwrap().cancel();
    let mut output = None;
    let mut retirement = None;
    if let Some(turn) = wallet.run_invoked(RetainedCloneGrant::default(), 1 << 20, |effect| SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap() {
        assert_eq!(turn.output.unwrap(), Default::default());
    }
    assert!(input.is_some() && retirement.is_none());
    assert_eq!(counter.load(Ordering::SeqCst), 0);
    let turn = wallet.run_invoked(grant, 1 << 20, |effect| SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap().unwrap();
    wallet.post(turn.output.unwrap()).unwrap();
    let mut retirement = retirement.unwrap();
    assert!(retirement.original().unwrap().retirement_ready());
    assert_eq!(counter.load(Ordering::SeqCst), 0);
    let mut turns = 0;
    let mut released = 0;
    let mut maximum_checks = 0;
    while !retirement.terminal_is_empty() {
        let before = counter.load(Ordering::SeqCst);
        let d = retirement.next_demand(4096).unwrap();
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
        let (turn, _) = wallet.run_settled(g, 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap();
        let receipt = turn.result.unwrap().progress();
        released += receipt.released_bytes;
        wallet.post(receipt).unwrap();
        maximum_checks = maximum_checks.max(counter.load(Ordering::SeqCst) - before);
        turns += 1;
        assert!(turns < 1000000);
    }
    assert!(input.is_none() && released > 0 && turns > count);
    assert!(maximum_checks < 64, "one turn scanned {maximum_checks} nodes");
    println!("nodes={count} baseline_checks={count} max_checks_per_turn={maximum_checks} retirement_turns={turns} released_bytes={released}");
}
