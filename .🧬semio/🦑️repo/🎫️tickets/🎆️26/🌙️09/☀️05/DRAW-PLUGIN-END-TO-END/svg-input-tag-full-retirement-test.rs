#[cfg(test)]
mod tag_full_retirement_test {
    use super::*;
    use crate::codec::cursor::{XmlTagBuffer, XmlTagBuildTurn, XmlTagCaptureTurn, XmlTagItem};
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};

    fn funded_input(source: &str, wallet: &mut AuthoringWallet, grant: RetainedCloneGrant) -> Option<SvgXmlInput> {
        use semio_framework_value::{RetainedCloneProgress, ValueError};
        let turn = wallet.run_invoked(grant, 32768, |effect| -> Result<_, ValueError> {
            let copy = source.len() + std::mem::size_of::<String>();
            assert!(effect.performed(copy as u64)?);
            *effect.actual() = Some(0);
            let mut text = String::new();
            text.try_reserve_exact(source.len()).unwrap();
            text.push_str(source);
            let capacity = text.capacity();
            *effect.actual() = Some(capacity);
            Ok((text, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() }))
        }).unwrap().unwrap();
        let (source, receipt) = turn.output.unwrap();
        wallet.post(receipt).unwrap();
        let mut source = Some(source);
        let mut input = None;
        if let Some(turn) = wallet.run_invoked(RetainedCloneGrant::default(), 32768, |effect| SvgXmlInput::begin_from_source(&mut source, &mut input, effect)).unwrap() {
            assert_eq!(turn.output.unwrap(), Default::default());
        }
        assert!(source.is_some() && input.is_none());
        let turn = wallet.run_invoked(grant, 32768, |effect| SvgXmlInput::begin_from_source(&mut source, &mut input, effect)).unwrap().unwrap();
        wallet.post(turn.output.unwrap()).unwrap();
        assert!(source.is_none());
        input
    }

    fn cancelled_input_retires(cut: u8) {
        let source = __FIXTURE__;
        let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 4096 };
        let mut wallet = AuthoringWallet::new(stock, 1 << 28);
        let mut input = funded_input(source, &mut wallet, grant);
        macro_rules! turn {
            ($f:expr) => {{
                let t = wallet.run_invoked(grant, 32768, $f).unwrap().unwrap();
                let (out, receipt) = match t.output { Ok(v) => v, Err(_) => panic!("turn refused") };
                wallet.post(receipt).unwrap(); out
            }}
        }
        macro_rules! alloc {
            ($f:expr) => {{
                let t = wallet.run_invoked(grant, 32768, $f).unwrap().unwrap();
                let receipt = t.output.unwrap(); wallet.post(receipt).unwrap();
            }}
        }
        alloc!(|effect| input.as_mut().unwrap().begin_tag_accumulator(effect));
        assert!(input.as_mut().unwrap().advance(1).is_err());
        if cut != 0 { 'capture: loop {
            let item = {
                let v = input.as_mut().unwrap();
                match turn!(|effect| v.advance_funded_tag_capture(false, effect)) {
                    XmlTagCaptureTurn::Advanced(_) | XmlTagCaptureTurn::Scanned => continue,
                    XmlTagCaptureTurn::Item(item) => item,
                    _ => panic!("capture refused"),
                }
            };
            let v = input.as_mut().unwrap();
            assert!(turn!(|effect| v.queue_funded_tag_item(effect)));
            let mut steps = 0;
            loop {
                match turn!(|effect| v.advance_funded_tag_item(effect)) {
                    XmlTagBuildTurn::More => { steps += 1; if cut == 1 && matches!(item, XmlTagItem::Attribute { .. }) && steps >= 3 { break 'capture; } }
                    XmlTagBuildTurn::NeedsName => alloc!(|effect| v.reserve_funded_tag_buffer(XmlTagBuffer::Name, 32, effect)),
                    XmlTagBuildTurn::NeedsAttributeName => alloc!(|effect| v.reserve_funded_tag_buffer(XmlTagBuffer::AttributeName, 32, effect)),
                    XmlTagBuildTurn::NeedsAttributeValue => alloc!(|effect| v.reserve_funded_tag_buffer(XmlTagBuffer::AttributeValue, 32, effect)),
                    XmlTagBuildTurn::NeedsAttributeSlot => alloc!(|effect| v.reserve_funded_tag_attributes(1, effect)),
                    XmlTagBuildTurn::Accepted => break,
                    _ => panic!("unexpected build turn"),
                }
            }
            if matches!(item, XmlTagItem::Attribute { .. }) { break; }
            assert!(matches!(turn!(|effect| v.advance_funded_tag_capture(true, effect)), XmlTagCaptureTurn::Scanned));
        }
        }
        let before = input.as_ref().unwrap().cursor.consumed();
        let mut output = None;
        let mut retirement = None;
        let active = wallet.run_invoked(grant, 32768, |effect| SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap().unwrap();
        assert!(active.output.is_err());
        assert!(input.is_some() && retirement.is_none());
        input.as_mut().unwrap().cancel();
        assert!(input.as_mut().unwrap().take_cancelled_source().is_err());
        let cancelled_turn = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().advance_funded_tag_capture(false, effect)).unwrap().unwrap();
        assert!(cancelled_turn.output.is_err());
        if let Some(t) = wallet.run_invoked(RetainedCloneGrant::default(), 32768, |effect| SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap() {
            assert_eq!(t.output.unwrap(), Default::default());
        }
        let resident = input.as_ref().unwrap();
        assert_eq!(resident.cursor.consumed(), before);
        assert_eq!(resident.tag_capture.is_some(), cut != 0);
        assert!(resident.tag_accumulator.is_some() && retirement.is_none());
        let t = wallet.run_invoked(grant, 32768, |effect| SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap().unwrap();
        wallet.post(t.output.unwrap()).unwrap();
        assert!(input.is_none());
        let mut retirement = retirement.unwrap();
        let mut turns = 0;
        let mut released = 0;
        while !retirement.terminal_is_empty() {
            let d = retirement.next_demand(4096).unwrap();
            let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
            let (t, _) = wallet.run_settled(g, 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap();
            let receipt = t.result.unwrap().progress();
            released += receipt.released_bytes;
            wallet.post(receipt).unwrap();
            turns += 1;
            assert!(turns < 100000);
        }
        assert!(turns > 0 && released > 0);
    }

    #[test] fn cancel_before_capture() { cancelled_input_retires(0); }
    #[test] fn cancel_inside_attribute_value() { cancelled_input_retires(1); }
    #[test] fn cancel_after_owned_attribute() { cancelled_input_retires(2); }

    #[test]
    fn cancelled_input_retires_a_completed_nested_document() {
        let source = __NESTED_FIXTURE__;
        let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 4096 };
        let mut wallet = AuthoringWallet::new(stock, 1 << 28);
        let mut input = funded_input(source, &mut wallet, grant);
        while !input.as_mut().unwrap().advance(1).unwrap().ready {}
        assert!(input.as_ref().unwrap().pending.is_some());
        input.as_mut().unwrap().cancel();
        let mut output = None;
        let mut retirement = None;
        if let Some(t) = wallet.run_invoked(RetainedCloneGrant::default(), 32768, |effect| SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap() {
            assert_eq!(t.output.unwrap(), Default::default());
        }
        assert!(input.as_ref().unwrap().pending.is_some() && retirement.is_none());
        let t = wallet.run_invoked(grant, 32768, |effect| SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap().unwrap();
        wallet.post(t.output.unwrap()).unwrap();
        let mut retirement = retirement.unwrap();
        let mut turns = 0;
        let mut released = 0;
        while !retirement.terminal_is_empty() {
            let d = retirement.next_demand(4096).unwrap();
            let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
            let (t, _) = wallet.run_settled(g, 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap();
            let receipt = t.result.unwrap().progress();
            released += receipt.released_bytes;
            wallet.post(receipt).unwrap();
            turns += 1;
            assert!(turns < 100000);
        }
        assert!(input.is_none() && turns > 0 && released > 0);
    }
}
