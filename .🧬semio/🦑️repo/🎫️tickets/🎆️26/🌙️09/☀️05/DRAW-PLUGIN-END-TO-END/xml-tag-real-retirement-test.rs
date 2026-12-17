#[cfg(test)]
mod actual_wallet_tag_retirement_test {
    use super::*;
    use codec::cursor::{XmlDocumentCursor, XmlTagAccumulator, XmlTagBuffer, XmlTagCaptureTurn, XmlTagRetirement};
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};

    #[test]
    fn cancelled_tag_allocations_reach_terminal_empty_through_original_wallet() {
        let mut cursor = XmlDocumentCursor::new("<svg a=\"hello\"/>".into());
        let mut capture = None;
        let mut accumulator = Some(XmlTagAccumulator::new());
        let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 4096 };
        let mut wallet = AuthoringWallet::new(stock, 1 << 28);
        loop {
            let turn = wallet.run_invoked(grant, 32768, |effect| cursor.advance_with_funded_tag_capture(&mut capture, accumulator.as_ref().unwrap(), false, effect)).unwrap().unwrap();
            let (step, receipt) = match turn.output { Ok(v) => v, Err(_) => panic!("capture refused") };
            wallet.post(receipt).unwrap();
            if matches!(step, XmlTagCaptureTurn::Item(_)) { break; }
        }
        let turn = wallet.run_invoked(grant, 32768, |effect| accumulator.as_mut().unwrap().reserve_buffer(XmlTagBuffer::Name, 32, effect)).unwrap().unwrap();
        wallet.post(turn.output.unwrap()).unwrap();
        let before = cursor.consumed();
        let mut retirement = None;
        if let Some(turn) = wallet.run_invoked(RetainedCloneGrant::default(), 32768, |effect| XmlTagRetirement::begin(&mut capture, &mut accumulator, &mut retirement, effect)).unwrap() {
            assert_eq!(turn.output.unwrap(), Default::default());
        }
        assert!(capture.is_some() && accumulator.is_some() && retirement.is_none());
        assert_eq!(cursor.consumed(), before);
        let turn = wallet.run_invoked(grant, 32768, |effect| XmlTagRetirement::begin(&mut capture, &mut accumulator, &mut retirement, effect)).unwrap().unwrap();
        wallet.post(turn.output.unwrap()).unwrap();
        assert!(capture.is_none() && accumulator.is_none());
        let mut retirement = retirement.unwrap();
        let mut steps = 0;
        while !retirement.terminal_is_empty() {
            let d = retirement.next_demand(4096).unwrap();
            let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
            let (turn, _) = wallet.run_settled(g, 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap();
            let receipt = turn.result.unwrap().progress();
            wallet.post(receipt).unwrap();
            steps += 1;
            assert!(steps < 10000);
        }
        assert!(steps > 0);
    }
}
