#[cfg(test)]
mod funded_stack_tests {
    use super::*;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};

    fn fund_child(cursor: &mut XmlDocumentCursor, wallet: &mut AuthoringWallet) {
        let before = cursor.consumed();
        let demand = cursor.child_growth_demand(1).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        if let Some(turn) = wallet.run_invoked(grant, 1, |effect| cursor.grow_pending_children(1, effect)).unwrap() {
            assert_eq!(turn.output.unwrap(), Default::default());
        }
        assert_eq!(cursor.consumed(), before);
        assert!(matches!(cursor.advance_with_reserved_open_stack(1).unwrap(), XmlStackAdvance::NeedsChildSlot));
        let turn = wallet.run_invoked(grant, demand.copy_bytes as u64, |effect| cursor.grow_pending_children(1, effect)).unwrap().unwrap();
        let receipt = turn.output.unwrap();
        assert!(receipt.fits(grant));
        assert_eq!(receipt.released_bytes, demand.release_bytes);
        wallet.post(receipt).unwrap();
        assert_eq!(cursor.consumed(), before);
    }

    #[test]
    fn initial_open_stack_is_reserved_only_under_the_original_grant() {
        let case: serde_json::Value = serde_json::from_str(include_str!("funded-stack.json")).unwrap();
        let source = case["source"].as_str().unwrap();
        let slots = case["slots"].as_u64().unwrap() as usize;
        let mut cursor = XmlDocumentCursor::new(source.to_owned());
        let demand = cursor.initial_open_stack_demand(slots).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 100, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 100 };
        let mut wallet = AuthoringWallet::new(stock, 1 << 20);
        if let Some(turn) = wallet.run_invoked(RetainedCloneGrant::default(), 1, |effect| cursor.reserve_initial_open_stack(slots, effect)).unwrap() {
            assert_eq!(turn.output.unwrap(), Default::default());
        }
        assert_eq!(cursor.open.capacity(), 0);
        assert_eq!(cursor.consumed(), 0);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: 0, maximum_depth: demand.depth };
        let turn = wallet.run_invoked(grant, 1, |effect| cursor.reserve_initial_open_stack(slots, effect)).unwrap().unwrap();
        let receipt = turn.output.unwrap();
        assert!(receipt.fits(grant));
        assert_eq!(receipt.retained_capacity_bytes, cursor.open.capacity() * std::mem::size_of::<OpenElement>());
        wallet.post(receipt).unwrap();
        let capacity = cursor.open.capacity();
        assert!(capacity >= slots);
        assert!(cursor.initial_open_stack_demand(slots).is_err());
        let before = cursor.consumed();
        assert!(matches!(cursor.advance_with_reserved_open_stack(0).unwrap(), XmlStackAdvance::NoWork));
        assert_eq!(cursor.consumed(), before);
        loop {
            match cursor.advance_with_reserved_open_stack(1).unwrap() {
                XmlStackAdvance::Advanced(XmlCursorStep::More) => assert_eq!(cursor.open.capacity(), capacity),
                XmlStackAdvance::NeedsChildSlot => fund_child(&mut cursor, &mut wallet),
                XmlStackAdvance::Advanced(XmlCursorStep::Complete(document)) => {
                    assert!(matches!(document.root, Some(XmlNode::Element { .. })));
                    assert_eq!(cursor.open.capacity(), capacity);
                    break;
                }
                _ => panic!("funded stack unexpectedly stalled"),
            }
        }
    }

    #[test]
    fn exhausted_open_stack_does_not_consume_the_next_tag() {
        let mut cursor = XmlDocumentCursor::new("<svg><g/></svg>".into());
        let demand = cursor.initial_open_stack_demand(1).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 10, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 10 };
        let mut wallet = AuthoringWallet::new(stock, 32768);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: 0, maximum_depth: demand.depth };
        let turn = wallet.run_invoked(grant, 1, |effect| cursor.reserve_initial_open_stack(1, effect)).unwrap().unwrap();
        wallet.post(turn.output.unwrap()).unwrap();
        loop {
            let before = cursor.consumed();
            match cursor.advance_with_reserved_open_stack(1).unwrap() {
                XmlStackAdvance::Advanced(XmlCursorStep::More) => {}
                XmlStackAdvance::NeedsOpenSlot => {
                    assert_eq!(cursor.consumed(), before);
                    assert_eq!(cursor.open.len(), 1);
                    assert_eq!(cursor.open[0].name, "svg");
                    assert!(matches!(cursor.advance_with_reserved_open_stack(1).unwrap(), XmlStackAdvance::NeedsOpenSlot));
                    assert_eq!(cursor.consumed(), before);
                    let demand = cursor.open_stack_growth_demand(1).unwrap();
                    let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                    if let Some(turn) = wallet.run_invoked(denied, 1, |effect| cursor.grow_open_stack(1, effect)).unwrap() {
                        assert_eq!(turn.output.unwrap(), Default::default());
                    }
                    assert_eq!(cursor.consumed(), before);
                    assert_eq!(cursor.open.len(), 1);
                    assert!(matches!(cursor.advance_with_reserved_open_stack(1).unwrap(), XmlStackAdvance::NeedsOpenSlot));
                    let turn = wallet.run_invoked(denied, demand.copy_bytes as u64, |effect| cursor.grow_open_stack(1, effect)).unwrap().unwrap();
                    let receipt = turn.output.unwrap();
                    assert_eq!(receipt.released_bytes, demand.release_bytes);
                    assert!(receipt.fits(denied));
                    wallet.post(receipt).unwrap();
                    assert!(cursor.open.capacity() >= 2);
                    assert_eq!(cursor.open[0].name, "svg");
                    assert!(matches!(cursor.advance_with_reserved_open_stack(1).unwrap(), XmlStackAdvance::NeedsChildSlot));
                    fund_child(&mut cursor, &mut wallet);
                    assert!(matches!(cursor.advance_with_reserved_open_stack(1).unwrap(), XmlStackAdvance::Advanced(XmlCursorStep::More)));
                    break;
                }
                _ => panic!("expected a denied nested start tag"),
            }
        }
    }

    #[test]
    fn every_denied_initial_stack_axis_preserves_the_original_cursor() {
        let stock = RetainedCloneGrant { maximum_items: 10, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 10 };
        for axis in 0..5 {
            let mut cursor = XmlDocumentCursor::new("<svg/>".into());
            let demand = cursor.initial_open_stack_demand(1).unwrap();
            let mut grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: 0, maximum_depth: demand.depth };
            match axis { 0 => grant.maximum_items = 0, 1 => grant.maximum_copy_bytes = 0, 2 => grant.maximum_capacity_bytes = 0, 3 => grant.maximum_depth = 0, _ => {} }
            let mut wallet = AuthoringWallet::new(stock, 32768);
            let work = usize::from(axis != 4) as u64;
            if let Some(turn) = wallet.run_invoked(grant, work, |effect| cursor.reserve_initial_open_stack(1, effect)).unwrap() {
                assert_eq!(turn.output.unwrap(), Default::default());
            }
            assert_eq!(cursor.consumed(), 0);
            assert_eq!(cursor.total(), 6);
            assert_eq!(cursor.open.capacity(), 0);
            assert!(cursor.open.is_empty());
        }
    }

    #[test]
    fn text_frontier_waits_for_original_buffer_grant() {
        let mut cursor = XmlDocumentCursor::new("<svg>α&amp;x</svg>".into());
        let stock = RetainedCloneGrant { maximum_items: 10, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 10 };
        let mut wallet = AuthoringWallet::new(stock, 32768);
        let d = cursor.initial_open_stack_demand(1).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: 0, maximum_depth: d.depth };
        let turn = wallet.run_invoked(grant, 1, |effect| cursor.reserve_initial_open_stack(1, effect)).unwrap().unwrap();
        wallet.post(turn.output.unwrap()).unwrap();
        loop {
            let before = cursor.consumed();
            match cursor.advance_with_reserved_open_stack(1).unwrap() {
                XmlStackAdvance::Advanced(XmlCursorStep::More) => {}
                XmlStackAdvance::NeedsTextBuffer => {
                    assert_eq!(cursor.consumed(), before);
                    if let Some(turn) = wallet.run_invoked(RetainedCloneGrant::default(), 1, |effect| cursor.reserve_initial_text_buffer(16, effect)).unwrap() {
                        assert_eq!(turn.output.unwrap(), Default::default());
                    }
                    assert!(cursor.content_text.is_none());
                    assert_eq!(cursor.consumed(), before);
                    let d = cursor.initial_text_buffer_demand(16).unwrap();
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: 0, maximum_depth: d.depth };
                    let turn = wallet.run_invoked(grant, 1, |effect| cursor.reserve_initial_text_buffer(16, effect)).unwrap().unwrap();
                    wallet.post(turn.output.unwrap()).unwrap();
                    break;
                }
                _ => panic!("expected a text buffer frontier"),
            }
        }
        loop {
            match cursor.advance_with_reserved_open_stack(1).unwrap() {
                XmlStackAdvance::Advanced(XmlCursorStep::More) => {}
                XmlStackAdvance::NeedsChildSlot => fund_child(&mut cursor, &mut wallet),
                XmlStackAdvance::Advanced(XmlCursorStep::Complete(document)) => {
                    let Some(XmlNode::Element { children, .. }) = document.root else { panic!("missing root") };
                    assert!(matches!(&children[0], XmlNode::Text { text } if text == "α&x"));
                    break;
                }
                _ => panic!("unexpected text capacity refusal"),
            }
        }
    }

    #[test]
    fn original_wallet_funds_text_growth_without_consuming_the_frontier() {
        let case: serde_json::Value = serde_json::from_str(include_str!("funded-stack.json")).unwrap();
        let case = &case["textGrowth"];
        let mut cursor = XmlDocumentCursor::new(case["source"].as_str().unwrap().into());
        let stock = RetainedCloneGrant { maximum_items: 10, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 10 };
        let mut wallet = AuthoringWallet::new(stock, 32768);
        let d = cursor.initial_open_stack_demand(1).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: 0, maximum_depth: d.depth };
        let turn = wallet.run_invoked(grant, 1, |effect| cursor.reserve_initial_open_stack(1, effect)).unwrap().unwrap();
        wallet.post(turn.output.unwrap()).unwrap();
        loop { if matches!(cursor.advance_with_reserved_open_stack(1).unwrap(), XmlStackAdvance::NeedsTextBuffer) { break; } }
        let initial = case["initialBytes"].as_u64().unwrap() as usize;
        let d = cursor.initial_text_buffer_demand(initial).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: 0, maximum_depth: d.depth };
        let turn = wallet.run_invoked(grant, 1, |effect| cursor.reserve_initial_text_buffer(initial, effect)).unwrap().unwrap();
        wallet.post(turn.output.unwrap()).unwrap();
        let mut growths = 0;
        loop {
            let before = cursor.consumed();
            match cursor.advance_with_reserved_open_stack(1).unwrap() {
                XmlStackAdvance::Advanced(XmlCursorStep::More) => {}
                XmlStackAdvance::NeedsTextCapacity => {
                    let bytes = case["growthBytes"].as_u64().unwrap() as usize;
                    let d = cursor.text_buffer_growth_demand(bytes).unwrap();
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
                    if let Some(turn) = wallet.run_invoked(grant, 1, |effect| cursor.grow_text_buffer(bytes, effect)).unwrap() { assert_eq!(turn.output.unwrap(), Default::default()); }
                    assert_eq!(cursor.consumed(), before);
                    let turn = wallet.run_invoked(grant, d.copy_bytes as u64, |effect| cursor.grow_text_buffer(bytes, effect)).unwrap().unwrap();
                    let receipt = turn.output.unwrap();
                    assert!(receipt.fits(grant));
                    assert_eq!(receipt.released_bytes, d.release_bytes);
                    wallet.post(receipt).unwrap();
                    assert_eq!(cursor.consumed(), before);
                    growths += 1;
                }
                XmlStackAdvance::NeedsChildSlot => fund_child(&mut cursor, &mut wallet),
                XmlStackAdvance::Advanced(XmlCursorStep::Complete(document)) => {
                    let Some(XmlNode::Element { children, .. }) = document.root else { panic!("missing root") };
                    assert!(matches!(&children[0], XmlNode::Text { text } if text == case["expected"].as_str().unwrap()));
                    break;
                }
                _ => panic!("unexpected text growth frontier"),
            }
        }
        assert_eq!(growths, 1);
    }
}
