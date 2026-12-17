#[test]
fn funded_input_retains_the_completed_document_before_binding() {
    use crate::codec::cursor::{XmlTagBuffer, XmlTagBuildTurn, XmlTagCaptureTurn, XmlTagCommitTurn, XmlTagItem};
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
    let grant = RetainedCloneGrant { maximum_items: 2, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 4096 };
    let mut wallet = AuthoringWallet::new(stock, 1 << 28);
    let mut input = funded_input(__COMPLETION_FIXTURE__, &mut wallet, grant);
    let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().reserve_initial_xml_stack(1, effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap();
    let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().begin_tag_accumulator(effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap();
    macro_rules! turn { ($f:expr) => {{ let t = wallet.run_invoked(grant, 32768, $f).unwrap().unwrap(); let (value, receipt) = match t.output { Ok(v) => v, Err(_) => panic!("turn refused") }; assert!(receipt.fits(grant)); wallet.post(receipt).unwrap(); value }} }
    loop {
        let item = match turn!(|effect| input.as_mut().unwrap().advance_funded_input(false, effect)) {
            SvgFundedInputTurn::Yield(XmlTagCaptureTurn::Advanced(_)) | SvgFundedInputTurn::Yield(XmlTagCaptureTurn::Scanned) => continue,
            SvgFundedInputTurn::Yield(XmlTagCaptureTurn::Item(item)) => item,
            _ => panic!("unexpected capture frontier"),
        };
        assert!(turn!(|effect| input.as_mut().unwrap().queue_funded_tag_item(effect)));
        loop {
            match turn!(|effect| input.as_mut().unwrap().advance_funded_tag_item(effect)) {
                XmlTagBuildTurn::More => {}
                XmlTagBuildTurn::NeedsName => { let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().reserve_funded_tag_buffer(XmlTagBuffer::Name, 8, effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap(); }
                XmlTagBuildTurn::Accepted | XmlTagBuildTurn::Complete => break,
                _ => panic!("unexpected tag build"),
            }
        }
        if matches!(item, XmlTagItem::End { .. }) {
            assert!(matches!(turn!(|effect| input.as_mut().unwrap().commit_funded_tag(effect)), XmlTagCommitTurn::Committed));
            break;
        }
        assert!(matches!(turn!(|effect| input.as_mut().unwrap().advance_funded_input(true, effect)), SvgFundedInputTurn::Yield(XmlTagCaptureTurn::Scanned)));
    }
    let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().begin_tag_accumulator(effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap();
    let before = input.as_ref().unwrap().cursor.consumed();
    if let Some(t) = wallet.run_invoked(RetainedCloneGrant::default(), 32768, |effect| input.as_mut().unwrap().advance_funded_input(false, effect)).unwrap() {
        let (step, receipt) = match t.output { Ok(v) => v, Err(_) => panic!("denied turn") };
        assert!(matches!(step, SvgFundedInputTurn::Denied)); assert_eq!(receipt, Default::default());
    }
    assert!(input.as_ref().unwrap().pending.is_none());
    assert_eq!(input.as_ref().unwrap().cursor.consumed(), before);
    loop {
        match turn!(|effect| input.as_mut().unwrap().advance_funded_input(false, effect)) {
            SvgFundedInputTurn::Complete => break,
            SvgFundedInputTurn::Yield(XmlTagCaptureTurn::Advanced(_)) => {}
            _ => panic!("unexpected completion frontier"),
        }
    }
    assert!(input.as_ref().unwrap().pending.is_some());
    let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().discard_pristine_tag_accumulator(effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap();
    assert!(input.as_ref().unwrap().tag_accumulator.is_none());
    let t = wallet.run_invoked(grant, 32768, |effect| input.as_mut().unwrap().begin_funded_binding(effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap();
    assert!(input.as_ref().unwrap().pending.is_none() && input.as_ref().unwrap().binding.is_some());
    input.as_mut().unwrap().cancel();
    let mut output = None; let mut retirement = None;
    let t = wallet.run_invoked(grant, 32768, |effect| SvgXmlInput::begin_retirement(&mut input, &mut output, &mut retirement, effect)).unwrap().unwrap(); wallet.post(t.output.unwrap()).unwrap();
    let mut retirement = retirement.unwrap(); let mut turns = 0;
    while !retirement.terminal_is_empty() {
        let d = retirement.next_demand(4096).unwrap();
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
        let (t, _) = wallet.run_settled(g, 1 << 20, |effect| retirement.step(4096, effect)).unwrap().unwrap();
        wallet.post(t.result.unwrap().progress()).unwrap(); turns += 1; assert!(turns < 100000);
    }
    assert!(input.is_none() && turns > 0);
}
