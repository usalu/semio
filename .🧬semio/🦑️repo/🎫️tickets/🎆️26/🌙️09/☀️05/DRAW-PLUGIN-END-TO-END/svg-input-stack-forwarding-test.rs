#[test]
fn input_funds_open_stack_and_commits_a_nonempty_tag() {
    use crate::codec::cursor::{XmlTagBuffer, XmlTagBuildTurn, XmlTagCaptureTurn, XmlTagCommitTurn, XmlTagItem, XmlStackAdvance, XmlCursorStep};
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 4096 };
    let mut wallet = AuthoringWallet::new(stock, 1 << 28);
    let mut input = funded_input("<svg>α</svg>", &mut wallet, grant);
    let demand = input.as_ref().unwrap().initial_xml_stack_demand(1).unwrap();
    if let Some(t) = wallet.run_invoked(RetainedCloneGrant::default(), 32768, |effect| input.as_mut().unwrap().reserve_initial_xml_stack(1, effect)).unwrap() {
        assert_eq!(t.output.unwrap(), Default::default());
    }
    assert_eq!(input.as_ref().unwrap().initial_xml_stack_demand(1).unwrap().capacity_bytes, demand.capacity_bytes);
    let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().reserve_initial_xml_stack(1, effect)).unwrap().unwrap();
    let receipt = t.output.unwrap(); assert!(receipt.retained_capacity_bytes >= demand.capacity_bytes); wallet.post(receipt).unwrap();
    let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().begin_tag_accumulator(effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap();
    if let Some(t) = wallet.run_invoked(RetainedCloneGrant::default(), 32768, |effect| input.as_mut().unwrap().discard_pristine_tag_accumulator(effect)).unwrap() {
        assert_eq!(t.output.unwrap(), Default::default());
    }
    assert!(input.as_ref().unwrap().tag_accumulator.is_some());
    let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().discard_pristine_tag_accumulator(effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap();
    assert!(input.as_ref().unwrap().tag_accumulator.is_none());
    let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().begin_tag_accumulator(effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap();
    macro_rules! turn { ($f:expr) => {{ let t = wallet.run_invoked(grant, 32768, $f).unwrap().unwrap(); let (value, receipt) = match t.output { Ok(v) => v, Err(_) => panic!("turn refused") }; wallet.post(receipt).unwrap(); value }} }
    loop {
        let item = match turn!(|effect| input.as_mut().unwrap().advance_funded_tag_capture(false, effect)) {
            XmlTagCaptureTurn::Advanced(_) | XmlTagCaptureTurn::Scanned => continue,
            XmlTagCaptureTurn::Item(item) => item,
            _ => panic!("unexpected capture frontier"),
        };
        let rejected = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().discard_pristine_tag_accumulator(effect)).unwrap().unwrap();
        assert!(rejected.output.is_err());
        assert!(turn!(|effect| input.as_mut().unwrap().queue_funded_tag_item(effect)));
        loop {
            match turn!(|effect| input.as_mut().unwrap().advance_funded_tag_item(effect)) {
                XmlTagBuildTurn::More => {}
                XmlTagBuildTurn::NeedsName => { let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().reserve_funded_tag_buffer(XmlTagBuffer::Name, 8, effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap(); }
                XmlTagBuildTurn::Accepted | XmlTagBuildTurn::Complete => break,
                _ => panic!("unexpected build frontier"),
            }
        }
        if matches!(item, XmlTagItem::End { .. }) {
            assert!(matches!(turn!(|effect| input.as_mut().unwrap().commit_funded_tag(effect)), XmlTagCommitTurn::Committed));
            break;
        }
        assert!(matches!(turn!(|effect| input.as_mut().unwrap().advance_funded_tag_capture(true, effect)), XmlTagCaptureTurn::Scanned));
    }
    assert!(input.as_ref().unwrap().tag_capture.is_none() && input.as_ref().unwrap().tag_accumulator.is_none());
    let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().begin_tag_accumulator(effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap();
    let mut text_reserved = false; let mut text_grown = false; let mut children_grown = false;
    loop {
        let before = input.as_ref().unwrap().cursor.consumed();
        match turn!(|effect| input.as_mut().unwrap().advance_funded_tag_capture(false, effect)) {
            XmlTagCaptureTurn::Advanced(XmlStackAdvance::NeedsTextBuffer) => {
                assert!(!text_reserved);
                let demand = input.as_ref().unwrap().initial_xml_text_demand(1).unwrap();
                let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().reserve_initial_xml_text(1, effect)).unwrap().unwrap();
                let receipt = t.output.unwrap(); assert!(receipt.retained_capacity_bytes >= demand.capacity_bytes); wallet.post(receipt).unwrap(); text_reserved = true;
            }
            XmlTagCaptureTurn::Advanced(XmlStackAdvance::NeedsTextCapacity) => {
                let demand = input.as_ref().unwrap().xml_text_growth_demand(4).unwrap();
                if let Some(t) = wallet.run_invoked(RetainedCloneGrant::default(), 32768, |effect| input.as_mut().unwrap().grow_xml_text(4, effect)).unwrap() { assert_eq!(t.output.unwrap(), Default::default()); }
                assert_eq!(before, input.as_ref().unwrap().cursor.consumed());
                let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().grow_xml_text(4, effect)).unwrap().unwrap();
                let receipt = t.output.unwrap(); assert_eq!(receipt.released_bytes, demand.release_bytes); wallet.post(receipt).unwrap(); text_grown = true;
            }
            XmlTagCaptureTurn::Advanced(XmlStackAdvance::NeedsChildSlot) => {
                let demand = input.as_ref().unwrap().xml_child_growth_demand(1).unwrap();
                if let Some(t) = wallet.run_invoked(RetainedCloneGrant::default(), 32768, |effect| input.as_mut().unwrap().grow_xml_children(1, effect)).unwrap() { assert_eq!(t.output.unwrap(), Default::default()); }
                assert_eq!(before, input.as_ref().unwrap().cursor.consumed());
                let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().grow_xml_children(1, effect)).unwrap().unwrap();
                let receipt = t.output.unwrap(); assert_eq!(receipt.released_bytes, demand.release_bytes); wallet.post(receipt).unwrap(); children_grown = true;
            }
            XmlTagCaptureTurn::Advanced(XmlStackAdvance::Advanced(XmlCursorStep::More)) if text_reserved && text_grown && children_grown => break,
            XmlTagCaptureTurn::Advanced(XmlStackAdvance::Advanced(XmlCursorStep::More)) => {},
            _ => panic!("unexpected forwarded XML frontier"),
        }
    }
    input.as_mut().unwrap().cancel();
    let mut output = None; let mut retirement = None;
    let t = wallet.run_invoked(grant, 32768, |effect| SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap();
    let mut retirement = retirement.unwrap();
    let mut turns = 0;
    while !retirement.terminal_is_empty() {
        let d = retirement.next_demand(4096).unwrap();
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
        let (t, _) = wallet.run_settled(g, 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap();
        wallet.post(t.result.unwrap().progress()).unwrap();
        turns += 1; assert!(turns < 100000);
    }
    assert!(input.is_none() && turns > 0);
}
