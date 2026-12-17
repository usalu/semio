#[test]
fn populated_deep_xml_retires_without_recursive_cold_quote() {
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    use semio_framework_value::retirement::RetireOwned;
    use std::sync::atomic::Ordering;
    let depth = __DEPTH__;
    let fixture = format!("<svg>{}{}</svg>", "<g>".repeat(depth), "</g>".repeat(depth));
    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 4096 };
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
    let mut wallet = AuthoringWallet::new(stock, 1 << 30);
    let mut input = funded_input(&fixture, &mut wallet, grant);
    while !input.as_mut().unwrap().advance(1).unwrap().ready {}
    input.as_mut().unwrap().cancel();
    let mut output = None;
    let mut retirement = None;
    let turn = wallet.run_invoked(grant, 1 << 20, |effect| SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap().unwrap();
    wallet.post(turn.output.unwrap()).unwrap();
    let mut retirement = retirement.unwrap();
    let counter = &crate::schema::snapshot::XML_NODE_READY_CALLS;
    counter.store(0, Ordering::SeqCst);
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
    assert!(turns > depth && maximum_checks < 64);
    println!("depth={depth} max_checks_per_turn={maximum_checks} retirement_turns={turns}");
}
