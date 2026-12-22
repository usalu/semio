    use super::*;
    use super::super::NormalPreludeCursor;
    use semio_framework_value::{retained_clone::AuthoringWallet, RetainedCloneGrant};

    #[test]
    fn imageio_repeat_expands_then_builds_final_tree() {
        let source = [0x2f,0,0,0,0,0,0x01,0x12,0x09,0x11,0xfd,0x0f];
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🔣️normal-roster.json")).unwrap();
        let expected = &fixture["valid"][0];
        let table_bytes = size_of::<Vp8lHuffman<'_>>();
        let stock = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:table_bytes, maximum_depth:1, ..Default::default() };
        let mut wallet = AuthoringWallet::new(stock, (table_bytes * 3 + 100000) as u128);
        let birth = size_of::<NormalPreludeCursor<'_>>() as u64;
        let turn = wallet.run(stock, birth, |effect| NormalPreludeCursor::admit(&source, 44, 96, 256, false, effect)).unwrap().unwrap();
        let (mut prelude, _) = turn.output.unwrap().unwrap().unwrap();
        while prelude.outcome().is_none() { wallet.run(stock, 2, |effect| prelude.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        let header = prelude.outcome().unwrap().unwrap();
        assert_eq!(header.max_symbol as u64, expected["max_tokens"].as_u64().unwrap());
        let turn = wallet.run(stock, table_bytes as u64, |effect| Vp8lHuffman::admit(prelude.meta_lengths().unwrap(), false, effect)).unwrap().unwrap();
        let (mut meta, _) = turn.output.unwrap().unwrap().unwrap();
        while !meta.ready() { wallet.run(stock, 2, |effect| meta.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        let mut output = [0xffu8; 256];
        let turn = wallet.run(stock, 1, |effect| NormalRosterCursor::admit(&source, header.end_bit, 96, &meta, &mut output, header.max_symbol as usize, false, effect)).unwrap().unwrap();
        let (mut cursor, _) = turn.output.unwrap().unwrap().unwrap();
        let denied = RetainedCloneGrant { maximum_copy_bytes:0, ..stock };
        assert!(wallet.run(denied, 4, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(wallet.run(stock, 3, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(matches!(wallet.run(stock, 4, |effect| cursor.advance(true, effect)).unwrap().unwrap().output.unwrap(), Err(NormalRosterError::Cancelled)));
        assert_eq!(cursor.position_bits(), header.end_bit);
        while cursor.outcome().is_none() { wallet.run(stock, 4, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        let summary = cursor.outcome().unwrap().unwrap();
        assert_eq!(summary.end_bit as u64, expected["end_tokens"].as_u64().unwrap());
        assert_eq!((summary.written, summary.tokens), (5, 3));
        drop(cursor);
        assert_eq!(&output[..5], &[1,0,0,0,1]);
        assert!(output[5..].iter().all(|length| *length == 0));
        let turn = wallet.run(stock, table_bytes as u64, |effect| Vp8lHuffman::admit(&output, false, effect)).unwrap().unwrap();
        let (mut table, _) = turn.output.unwrap().unwrap().unwrap();
        while !table.ready() { wallet.run(stock, 2, |effect| table.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        for (bit, symbol) in [(false,0), (true,4)] {
            let turn = wallet.run(stock, 1, |effect| table.lookup(false, effect)).unwrap().unwrap();
            let (mut lookup, _) = turn.output.unwrap().unwrap().unwrap();
            let turn = wallet.run(stock, 1, |effect| lookup.advance(bit, false, effect)).unwrap().unwrap();
            assert_eq!(turn.output.unwrap().unwrap().unwrap().0.unwrap(), Some(symbol));
        }
    }

    #[test]
    fn repeat_overflow_and_default_previous() {
        for (token, alphabet, result) in [(17usize,2usize,Err(NormalRosterError::RepeatOverflow)), (16,3,Ok(vec![8u8;3])), (18,11,Ok(vec![0u8;11])), (18,10,Err(NormalRosterError::RepeatOverflow))] {
            let mut lengths = [0u8;19]; lengths[token] = 1;
            let table_bytes = size_of::<Vp8lHuffman<'_>>();
            let stock = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:table_bytes, maximum_depth:1, ..Default::default() };
            let mut wallet = AuthoringWallet::new(stock, (table_bytes + 10000) as u128);
            let turn = wallet.run(stock, table_bytes as u64, |effect| Vp8lHuffman::admit(&lengths, false, effect)).unwrap().unwrap();
            let (mut meta, _) = turn.output.unwrap().unwrap().unwrap();
            while !meta.ready() { wallet.run(stock, 2, |effect| meta.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            let input = [0u8]; let mut output = vec![0xffu8;alphabet];
            let turn = wallet.run(stock, 1, |effect| NormalRosterCursor::admit(&input, 0, 8, &meta, &mut output[..alphabet], 1, false, effect)).unwrap().unwrap();
            let (mut cursor, _) = turn.output.unwrap().unwrap().unwrap();
            while cursor.outcome().is_none() { wallet.run(stock, 4, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            let actual = cursor.outcome().unwrap(); drop(cursor);
            match result { Err(error) => assert_eq!(actual, Err(error)), Ok(expected) => { assert!(actual.is_ok()); assert_eq!(output, expected); } }
        }
    }

    #[test]
    fn paged_normal_roster_matches_imageio() {
        use semio_framework_value::paged::PagedBytes;
        use super::super::PagedNormalPreludeCursor;
        let payload = [0x2f,0,0,0,0,0,0x01,0x12,0x09,0x11,0xfd,0x0f];
        let mut bytes = vec![0u8; 4110]; bytes[4094..4106].copy_from_slice(&payload);
        let mut source = PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 8192, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 1_000_000);
        {
            let base = 4094 * 8;
            let (mut prelude, _) = wallet.run(grant, size_of::<PagedNormalPreludeCursor<'_,8192>>() as u64, |effect| PagedNormalPreludeCursor::admit(&source, base + 44, base + 96, 256, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            while prelude.outcome().is_none() { wallet.run(grant, prelude.work_demand().unwrap(), |effect| prelude.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            let header = prelude.outcome().unwrap().unwrap();
            let (mut meta, _) = wallet.run(grant, size_of::<Vp8lHuffman<'_>>() as u64, |effect| Vp8lHuffman::admit(prelude.meta_lengths().unwrap(), false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            while !meta.ready() { wallet.run(grant, 2, |effect| meta.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            let mut output = [0xffu8; 256];
            let (mut cursor, _) = wallet.run(grant, 1, |effect| PagedNormalRosterCursor::admit(&source, header.end_bit, base + 96, &meta, &mut output, header.max_symbol as usize, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            let mut denied_source = false;
            while cursor.outcome().is_none() {
                if !denied_source && cursor.demand().unwrap().depth > 1 {
                    let before = cursor.position_bits(); let denied = RetainedCloneGrant { maximum_depth: 1, ..grant };
                    assert!(wallet.run(denied, 4, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
                    assert_eq!(cursor.position_bits(), before); denied_source = true;
                }
                wallet.run(grant, cursor.work_demand().unwrap(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            }
            assert!(denied_source);
            let summary = cursor.outcome().unwrap().unwrap(); assert_eq!((summary.written, summary.tokens), (5, 3));
            drop(cursor); assert_eq!(&output[..5], &[1,0,0,0,1]); assert!(output[5..].iter().all(|length| *length == 0));
        }
        while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
    }
