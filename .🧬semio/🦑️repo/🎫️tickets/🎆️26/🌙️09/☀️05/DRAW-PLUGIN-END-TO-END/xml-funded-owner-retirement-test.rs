#[test]
fn cancelled_funded_xml_prefix_retires_stack_and_text_owners() {
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::document_cursor::XmlStackAdvance;
    let stock = RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
    let mut wallet = AuthoringWallet::new(stock, 1 << 28);
    let mut input = Some(super::SvgXmlInput::new("<svg>αβγ</svg>".into()));
    let cursor = &mut input.as_mut().unwrap().cursor;
    let demand = cursor.initial_open_stack_demand(1).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let turn = wallet.run_invoked(grant, 1, |effect| cursor.reserve_initial_open_stack(1, effect)).unwrap().unwrap();
    wallet.post(turn.output.unwrap()).unwrap();
    loop {
        match cursor.advance_with_reserved_open_stack(1).unwrap() {
            XmlStackAdvance::NeedsTextBuffer => break,
            XmlStackAdvance::Advanced(_) => {}
            _ => panic!("expected text frontier"),
        }
    }
    let demand = cursor.initial_text_buffer_demand(16).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let turn = wallet.run_invoked(grant, 1, |effect| cursor.reserve_initial_text_buffer(16, effect)).unwrap().unwrap();
    wallet.post(turn.output.unwrap()).unwrap();
    assert!(matches!(cursor.advance_with_reserved_open_stack(1).unwrap(), XmlStackAdvance::Advanced(_)));
    let consumed = cursor.consumed();
    input.as_mut().unwrap().cancel();
    let mut output = None;
    let mut retirement = None;
    if let Some(turn) = wallet.run_invoked(RetainedCloneGrant::default(), 1, |effect| super::SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap() {
        assert_eq!(turn.output.unwrap(), Default::default());
    }
    assert_eq!(input.as_ref().unwrap().cursor.consumed(), consumed);
    assert!(retirement.is_none() && output.is_none());
    let demand = super::SvgXmlInput::retirement_demand();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let turn = wallet.run_invoked(grant, 1 << 20, |effect| super::SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap().unwrap();
    wallet.post(turn.output.unwrap()).unwrap();
    assert!(input.is_none() && output.is_none());
    let mut owner = retirement.take().unwrap();
    let mut turns = 0;
    while !owner.terminal_is_empty() {
        let demand = owner.next_demand(4096).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let (turn, _) = wallet.run_settled(grant, 1 << 20, |effect| owner.step(4096, effect)).unwrap().unwrap();
        let receipt = turn.result.unwrap().progress();
        assert!(receipt.fits(grant));
        wallet.post(receipt).unwrap();
        turns += 1;
        assert!(turns < 100000);
    }
    assert!(turns > 0);
}
