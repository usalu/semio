    use super::*;
    use semio_framework_value::{retained_clone::AuthoringWallet, RetainedCloneGrant};

    #[test]
    fn simple_vectors_and_paid_refusals() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️simple-prefix.json")).unwrap();
        for valid in [true, false] {
            let key = if valid { "valid" } else { "invalid" };
            for case in fixture[key].as_array().unwrap() {
                let bits = case["bits"].as_array().unwrap();
                let mut source = vec![0u8; (bits.len() + 7) / 8];
                for (i, bit) in bits.iter().enumerate() { source[i / 8] |= (bit.as_u64().unwrap() as u8) << (i % 8); }
                let stock = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:size_of::<SimpleCodeCursor<'_>>(), maximum_depth:1, ..Default::default() };
                let mut wallet = AuthoringWallet::new(stock, 1000);
                let turn = wallet.run(stock, 1, |effect| SimpleCodeCursor::admit(&source, 0, bits.len(), case["alphabet"].as_u64().unwrap() as u16, false, effect)).unwrap().unwrap();
                let (mut cursor, _) = turn.output.unwrap().unwrap().unwrap();
                let denied = RetainedCloneGrant { maximum_copy_bytes:0, ..stock };
                let turn = wallet.run(denied, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap();
                assert!(turn.output.unwrap().unwrap().is_none());
                let turn = wallet.run(stock, 2, |effect| cursor.advance(true, effect)).unwrap().unwrap();
                assert!(matches!(turn.output.unwrap(), Err(SimpleCodeError::Cancelled)));
                assert_eq!(cursor.position_bits(), 0);
                while cursor.outcome().is_none() {
                    let turn = wallet.run(stock, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap();
                    assert_eq!(turn.performed, 2);
                    assert_eq!(turn.output.unwrap().unwrap().unwrap().progress.copied_items, 1);
                }
                if valid {
                    let code = cursor.outcome().unwrap().unwrap();
                    let expected = case["symbols"].as_array().unwrap();
                    assert_eq!(u64::from(code.first), expected[0].as_u64().unwrap());
                    assert_eq!(code.second.map(u64::from), expected.get(1).map(|x| x.as_u64().unwrap()));
                } else { assert!(cursor.outcome().unwrap().is_err()); }
            }
        }
    }

    #[test]
    fn simple_description_feeds_funded_canonical_table() {
        let source = [0x11, 0x00];
        let bytes = size_of::<super::super::Vp8lHuffman<'_>>();
        let stock = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:bytes, maximum_depth:1, ..Default::default() };
        let mut wallet = AuthoringWallet::new(stock, (bytes + 10000) as u128);
        let turn = wallet.run(stock, 1, |effect| SimpleCodeCursor::admit(&source, 0, 11, 3, false, effect)).unwrap().unwrap();
        let (mut cursor, _) = turn.output.unwrap().unwrap().unwrap();
        while cursor.outcome().is_none() { wallet.run(stock, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        let code = cursor.outcome().unwrap().unwrap();
        assert_eq!(code, SimpleCode { first:0, second:Some(2) });
        let mut roster = [0xffu8; 3];
        let turn = wallet.run(stock, 1, |effect| SimpleRosterWriter::admit(&mut roster, code, false, effect)).unwrap().unwrap();
        let (mut writer, _) = turn.output.unwrap().unwrap().unwrap();
        while !writer.complete() { wallet.run(stock, 2, |effect| writer.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        drop(writer);
        assert_eq!(roster, [1, 0, 1]);
        let turn = wallet.run(stock, bytes as u64, |effect| super::super::Vp8lHuffman::admit(&roster, false, effect)).unwrap().unwrap();
        let (mut table, _) = turn.output.unwrap().unwrap().unwrap();
        while !table.ready() { wallet.run(stock, 2, |effect| table.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        for (bit, symbol) in [(false, 0), (true, 2)] {
            let turn = wallet.run(stock, 1, |effect| table.lookup(false, effect)).unwrap().unwrap();
            let (mut lookup, _) = turn.output.unwrap().unwrap().unwrap();
            let turn = wallet.run(stock, 1, |effect| lookup.advance(bit, false, effect)).unwrap().unwrap();
            assert_eq!(turn.output.unwrap().unwrap().unwrap().0.unwrap(), Some(symbol));
        }
    }

    #[test]
    fn imageio_verified_lossless_prefixes() {
        let payload = [0x2f, 0, 0, 0, 0, 0x88, 0x88, 0xfe, 0x07];
        for (start, symbol) in [(44, 0), (56, 255)] {
            let stock = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:size_of::<SimpleCodeCursor<'_>>(), maximum_depth:1, ..Default::default() };
            let mut wallet = AuthoringWallet::new(stock, 1000);
            let turn = wallet.run(stock, 1, |effect| SimpleCodeCursor::admit(&payload, start, 70, 256, false, effect)).unwrap().unwrap();
            let (mut cursor, _) = turn.output.unwrap().unwrap().unwrap();
            while cursor.outcome().is_none() {
                wallet.run(stock, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            }
            assert_eq!(cursor.outcome(), Some(Ok(SimpleCode { first:symbol, second:None })));
        }
    }

    #[test]
    fn paged_simple_codes_match_neutral_fixture() {
        use semio_framework_value::paged::PagedBytes;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️simple-prefix.json")).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 8192, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 100000);
        for valid in [true, false] {
            for case in fixture[if valid { "valid" } else { "invalid" }].as_array().unwrap() {
                let bits = case["bits"].as_array().unwrap();
                let mut encoded = vec![0u8; 4098];
                let start = 4095 * 8 + 5;
                for (i, bit) in bits.iter().enumerate() { let at = start + i; encoded[at / 8] |= (bit.as_u64().unwrap() as u8) << (at % 8); }
                let mut source = PagedBytes::<8192>::try_from_slice(&encoded).unwrap();
                {
                    let (mut cursor, _) = wallet.run(grant, 1, |effect| PagedSimpleCodeCursor::admit(&source, start, start + bits.len(), case["alphabet"].as_u64().unwrap() as u16, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
                    let denied = RetainedCloneGrant { maximum_depth: 1, ..grant };
                    assert!(wallet.run(denied, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
                    assert_eq!(cursor.position_bits(), start);
                    while cursor.outcome().is_none() { wallet.run(grant, cursor.work_demand().unwrap(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
                    if valid { let code = cursor.outcome().unwrap().unwrap(); let expected = case["symbols"].as_array().unwrap(); assert_eq!(u64::from(code.first), expected[0].as_u64().unwrap()); assert_eq!(code.second.map(u64::from), expected.get(1).map(|value| value.as_u64().unwrap())); } else { assert!(cursor.outcome().unwrap().is_err()); }
                }
                while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
            }
        }
    }
