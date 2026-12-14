    use super::*;
    use semio_framework_value::{retained_clone::AuthoringWallet, RetainedCloneGrant};

    #[test]
    fn imageio_normal_prelude_builds_real_meta_tree() {
        let payload = [0x2f,0,0,0,0,0,0x40,0x12,0x1c,0xd1,0xff,0];
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️normal-prefix.json")).unwrap();
        let expected = &fixture["valid"][0];
        let bytes = size_of::<super::super::Vp8lHuffman<'_>>();
        let stock = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:bytes, maximum_depth:1, ..Default::default() };
        let mut wallet = AuthoringWallet::new(stock, (bytes + 10000) as u128);
        let turn = wallet.run(stock, size_of::<NormalPreludeCursor<'_>>() as u64, |effect| NormalPreludeCursor::admit(&payload, 44, 92, 256, false, effect)).unwrap().unwrap();
        let (mut cursor, _) = turn.output.unwrap().unwrap().unwrap();
        let denied = RetainedCloneGrant { maximum_copy_bytes:0, ..stock };
        assert!(wallet.run(denied, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(matches!(wallet.run(stock, 2, |effect| cursor.advance(true, effect)).unwrap().unwrap().output.unwrap(), Err(NormalPreludeError::Cancelled)));
        assert_eq!(cursor.position_bits(), 44);
        let tiny = wallet.run(stock, 1, |effect| cursor.advance(false, effect)).unwrap().unwrap();
        assert_eq!(tiny.performed, 0);
        assert!(tiny.output.unwrap().unwrap().is_none());
        assert_eq!(cursor.position_bits(), 44);
        while cursor.outcome().is_none() {
            let turn = wallet.run(stock, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap();
            assert_eq!(turn.performed, 2);
            assert_eq!(turn.output.unwrap().unwrap().unwrap().progress.copied_items, 1);
        }
        let prelude = cursor.outcome().unwrap().unwrap();
        assert_eq!(u64::from(prelude.max_symbol), expected["max_symbol"].as_u64().unwrap());
        assert_eq!(prelude.end_bit as u64, expected["end_prelude"].as_u64().unwrap());
        let roster = cursor.meta_lengths().unwrap();
        for (index, value) in roster.iter().enumerate() { assert_eq!(u64::from(*value), expected["meta_lengths"][index].as_u64().unwrap()); }
        let turn = wallet.run(stock, bytes as u64, |effect| super::super::Vp8lHuffman::admit(roster, false, effect)).unwrap().unwrap();
        let (mut table, _) = turn.output.unwrap().unwrap().unwrap();
        while !table.ready() { wallet.run(stock, 2, |effect| table.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        for i in 0..2 {
            let bit = super::super::super::source_bit(&payload, prelude.end_bit + i).unwrap();
            let turn = wallet.run(stock, 1, |effect| table.lookup(false, effect)).unwrap().unwrap();
            let (mut lookup, _) = turn.output.unwrap().unwrap().unwrap();
            let turn = wallet.run(stock, 1, |effect| lookup.advance(bit, false, effect)).unwrap().unwrap();
            assert_eq!(turn.output.unwrap().unwrap().unwrap().0.unwrap(), Some(1));
        }
    }

    #[test]
    fn truncated_prelude_preserves_paid_failure() {
        let source = [0u8];
        let bytes = size_of::<NormalPreludeCursor<'_>>();
        let stock = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:bytes, maximum_depth:1, ..Default::default() };
        let mut wallet = AuthoringWallet::new(stock, (bytes + 20) as u128);
        let turn = wallet.run(stock, bytes as u64, |effect| NormalPreludeCursor::admit(&source, 0, 2, 256, false, effect)).unwrap().unwrap();
        let (mut cursor, _) = turn.output.unwrap().unwrap().unwrap();
        for _ in 0..3 {
            let turn = wallet.run(stock, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap();
            assert_eq!(turn.output.unwrap().unwrap().unwrap().progress.copied_items, 1);
        }
        assert_eq!(cursor.outcome(), Some(Err(NormalPreludeError::Truncated)));
        assert!(cursor.meta_lengths().is_none());
    }
