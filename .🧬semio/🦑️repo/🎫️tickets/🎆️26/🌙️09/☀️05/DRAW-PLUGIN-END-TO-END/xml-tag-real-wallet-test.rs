#[cfg(test)]
mod actual_wallet_tag_test {
    use super::*;
    use codec::cursor::{XmlDocumentCursor, XmlTagAccumulator, XmlTagBuffer, XmlTagBuildTurn, XmlTagCaptureTurn, XmlTagCommitTurn, XmlTagItem, XmlStackAdvance, XmlCursorStep};
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};

    #[test]
    fn original_wallet_builds_and_publishes_attribute_owners() {
        let source = "<svg a=\"α&amp;x\" b=\"&#x000000000000000000000041;\"/>";
        let mut cursor = XmlDocumentCursor::new(source.into());
        let mut capture = None;
        let mut owner = Some(XmlTagAccumulator::new());
        let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 100 };
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 10 };
        let mut wallet = AuthoringWallet::new(stock, 1 << 28);
        macro_rules! turn {
            ($f:expr) => {{
                let turn = wallet.run_invoked(grant, 32768, $f).unwrap().expect("wallet admitted turn");
                let (out, receipt) = match turn.output { Ok(value) => value, Err(_) => panic!("turn rejected") };
                wallet.post(receipt).unwrap();
                out
            }}
        }
        macro_rules! allocate {
            ($f:expr) => {{
                let turn = wallet.run_invoked(grant, 32768, $f).unwrap().expect("wallet admitted allocation");
                let receipt = turn.output.unwrap();
                assert!(receipt.fits(grant));
                wallet.post(receipt).unwrap();
            }}
        }
        loop {
            let scanned = turn!(|effect| cursor.advance_with_funded_tag_capture(&mut capture, owner.as_ref().unwrap(), false, effect));
            match scanned {
                XmlTagCaptureTurn::Advanced(_) | XmlTagCaptureTurn::Scanned => {}
                XmlTagCaptureTurn::Item(item) => {
                    let queued = turn!(|effect| cursor.queue_captured_tag_item(&capture, owner.as_mut().unwrap(), effect));
                    assert!(queued);
                    loop {
                        match turn!(|effect| cursor.advance_tag_accumulator(&capture, owner.as_mut().unwrap(), effect)) {
                            XmlTagBuildTurn::More => {}
                            XmlTagBuildTurn::NeedsName => allocate!(|effect| owner.as_mut().unwrap().reserve_buffer(XmlTagBuffer::Name, 32, effect)),
                            XmlTagBuildTurn::NeedsAttributeName => allocate!(|effect| owner.as_mut().unwrap().reserve_buffer(XmlTagBuffer::AttributeName, 32, effect)),
                            XmlTagBuildTurn::NeedsAttributeValue => allocate!(|effect| owner.as_mut().unwrap().reserve_buffer(XmlTagBuffer::AttributeValue, 32, effect)),
                            XmlTagBuildTurn::NeedsAttributeSlot => allocate!(|effect| owner.as_mut().unwrap().reserve_attributes(1, effect)),
                            XmlTagBuildTurn::Accepted | XmlTagBuildTurn::Complete => break,
                            other => panic!("unexpected build turn {other:?}"),
                        }
                    }
                    if matches!(item, XmlTagItem::End { .. }) {
                        assert!(matches!(turn!(|effect| cursor.commit_captured_tag(&mut capture, &mut owner, effect)), XmlTagCommitTurn::Committed));
                        break;
                    }
                    assert!(matches!(turn!(|effect| cursor.advance_with_funded_tag_capture(&mut capture, owner.as_ref().unwrap(), true, effect)), XmlTagCaptureTurn::Scanned));
                }
                _ => panic!("unexpected capture turn"),
            }
        }
        loop {
            match cursor.advance_with_reserved_open_stack(1).unwrap() {
                XmlStackAdvance::Advanced(XmlCursorStep::More) => {}
                XmlStackAdvance::Advanced(XmlCursorStep::Complete(doc)) => {
                    let Some(schema::snapshot::XmlNode::Element { attrs, .. }) = doc.root else { panic!("missing root") };
                    assert_eq!((&*attrs[0].name, &*attrs[0].value), ("a", "α&x"));
                    assert_eq!((&*attrs[1].name, &*attrs[1].value), ("b", "A"));
                    break;
                }
                _ => panic!("unexpected completion"),
            }
        }
    }
}
