    use super::*;
    use semio_framework_value::{retained_clone::AuthoringWallet, RetainedCloneGrant};

    #[test]
    fn header_paid_progress_refusal_and_cancellation() {
        let source = [0x2f, 0x01, 0x80, 0x00, 0x10];
        let stock = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: size_of::<Vp8lHeaderCursor<'_>>(), maximum_depth: 1, ..Default::default() };
        let mut wallet = AuthoringWallet::new(stock, 128);
        let turn = wallet.run(stock, 1, |effect| Vp8lHeaderCursor::admit(&source, 100, false, effect)).unwrap().unwrap();
        let (mut cursor, _) = turn.output.unwrap().unwrap().unwrap();
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
        let turn = wallet.run(denied, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap();
        assert!(turn.output.unwrap().unwrap().is_none());
        assert_eq!(cursor.position_bits(), 0);
        let turn = wallet.run(stock, 2, |effect| cursor.advance(true, effect)).unwrap().unwrap();
        assert_eq!(turn.output.unwrap().err(), Some(Vp8lHeaderError::Cancelled));
        assert_eq!(cursor.position_bits(), 0);
        for _ in 0..40 {
            let turn = wallet.run(stock, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap();
            assert_eq!(turn.performed, 2);
            let step = turn.output.unwrap().unwrap().unwrap();
            assert_eq!(step.progress.copied_items, 1);
        }
        assert_eq!(cursor.outcome(), Some(Ok(Vp8lHeader { width: 2, height: 3, alpha_hint: true })));
    }

    #[test]
    fn paged_bit_cursor_preserves_frontier_and_reads_across_pages() {
        use semio_framework_value::paged::PagedBytes;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("📦️container/paged-webp.json")).unwrap();
        let hex = fixture["bytes_hex"].as_str().unwrap();
        let mut bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
        bytes[4095] = 0x80; bytes[4096] = 0x01;
        let mut source = PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 8192, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 1024);
        {
            let start = 4095 * 8 + 7;
            let (mut cursor, _) = wallet.run(grant, 1, |effect| PagedVp8lBitCursor::admit(&source, start, start + 2, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            let denied = RetainedCloneGrant { maximum_depth: 1, ..grant };
            assert!(wallet.run(denied, cursor.work_demand(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert_eq!(cursor.position_bits(), start);
            assert_eq!(wallet.run(grant, cursor.work_demand(), |effect| cursor.advance(true, effect)).unwrap().unwrap().output.unwrap().err(), Some(Vp8lHeaderError::Cancelled));
            for index in start..start + 2 {
                let (bit, _) = wallet.run(grant, cursor.work_demand(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
                assert_eq!(bit, Some(((bytes[index / 8] >> (index % 8)) & 1) != 0));
            }
            assert_eq!(cursor.position_bits(), start + 2);
            assert_eq!(wallet.run(grant, cursor.work_demand(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap().0, None);
        }
        while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
    }

    #[test]
    fn paged_header_crosses_page_and_matches_header_fixture() {
        use semio_framework_value::paged::PagedBytes;
        let mut bytes = vec![0u8; 4100];
        bytes[4094..4099].copy_from_slice(&[0x2f, 0x01, 0x80, 0x00, 0x10]);
        let mut source = PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 8192, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 1024);
        {
            let (mut cursor, _) = wallet.run(grant, 1, |effect| PagedVp8lHeaderCursor::admit(&source, 4094, 100, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            let denied = RetainedCloneGrant { maximum_depth: 1, ..grant };
            assert!(wallet.run(denied, cursor.work_demand(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert_eq!(cursor.position_bits(), 0);
            while cursor.outcome().is_none() { wallet.run(grant, cursor.work_demand(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            assert_eq!(cursor.outcome(), Some(Ok(Vp8lHeader { width: 2, height: 3, alpha_hint: true })));
        }
        while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
    }
