    use super::*;
    use semio_framework_value::{retained_clone::AuthoringWallet, RetainedCloneGrant};

    fn parse(source: &[u8]) -> Result<&[u8], ContainerError> {
        let stock = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: size_of::<WebpLosslessCursor<'_>>(), maximum_depth: 1, ..Default::default() };
        let mut wallet = AuthoringWallet::new(stock, 256);
        let (mut cursor, _) = wallet.run(stock, 1, |effect| WebpLosslessCursor::admit(source, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        while cursor.outcome().is_none() {
            wallet.run(stock, 4, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        }
        cursor.payload().unwrap()
    }

    #[test]
    fn sharp_fixture_and_framing_failures() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️container.json")).unwrap();
        let hex = fixture["valid"][0]["bytes_hex"].as_str().unwrap();
        let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
        let payload = parse(&bytes).unwrap();
        let expected = fixture["valid"][0]["payload_hex"].as_str().unwrap();
        assert_eq!(payload.iter().map(|b| format!("{b:02x}")).collect::<String>(), expected);
        assert_eq!(parse(&bytes[..19]), Err(ContainerError::Truncated));
        for (index, error) in [(0,ContainerError::RiffSignature),(8,ContainerError::WebpSignature),(12,ContainerError::UnsupportedChunk),(4,ContainerError::RiffSize),(16,ContainerError::ChunkSize)] {
            let mut bad = bytes.clone(); bad[index] ^= 1;
            assert_eq!(parse(&bad), Err(error));
        }
        let mut extra = bytes.clone(); extra.push(0); assert_eq!(parse(&extra), Err(ContainerError::RiffSize));
        let mut odd = bytes.clone(); odd[16] = 15; odd[35] = 0;
        assert_eq!(parse(&odd).unwrap(), &odd[20..35]);
        odd[35] = 1; assert_eq!(parse(&odd), Err(ContainerError::Padding));
        odd.pop(); odd[4] -= 1; assert_eq!(parse(&odd), Err(ContainerError::ChunkSize));
    }

    #[test]
    fn denied_and_cancelled_turns_are_inert() {
        let source = [0u8;20];
        let stock = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:size_of::<WebpLosslessCursor<'_>>(), maximum_depth:1, ..Default::default() };
        let mut wallet = AuthoringWallet::new(stock, 100);
        let (mut cursor, _) = wallet.run(stock,1,|effect| WebpLosslessCursor::admit(&source,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let denied = RetainedCloneGrant { maximum_copy_bytes:0, ..stock };
        assert!(wallet.run(denied,4,|effect| cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert_eq!(wallet.run(stock,4,|effect| cursor.advance(true,effect)).unwrap().unwrap().output.unwrap().err(),Some(ContainerError::Cancelled));
        assert_eq!(cursor.position(),0);
        let turn = wallet.run(stock,4,|effect| cursor.advance(false,effect)).unwrap().unwrap();
        assert_eq!(turn.performed,4); assert_eq!(cursor.position(),1);
    }

    #[test]
    fn paged_container_preserves_source_and_funds_padding() {
        use semio_framework_value::{paged::PagedBytes, RetainedCloneGrant};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("paged-webp.json")).unwrap();
        let hex = fixture["bytes_hex"].as_str().unwrap();
        let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
        let mut pages = PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 8192, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 4096);
        {
            let pointer = pages.contiguous_at(0).unwrap().as_ptr();
            let (mut cursor, _) = wallet.run(grant, 1, |effect| PagedWebpLosslessCursor::admit(&pages, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            let denied = RetainedCloneGrant { maximum_depth: 1, ..grant };
            let work = cursor.work_demand(); assert!(work > 4); assert!(wallet.run(grant, work - 1, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none()); assert_eq!(cursor.position(), 0);
            assert!(wallet.run(denied, cursor.work_demand(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert!(matches!(wallet.run(grant, cursor.work_demand(), |effect| cursor.advance(true, effect)).unwrap().unwrap().output.unwrap(), Err(ContainerError::Cancelled)));
            assert_eq!(cursor.position(), 0);
            while cursor.position() < 20 { wallet.run(grant, cursor.work_demand(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            assert!(cursor.outcome().is_none());
            assert!(wallet.run(denied, cursor.work_demand(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert!(cursor.outcome().is_none());
            while cursor.outcome().is_none() { wallet.run(grant, cursor.work_demand(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            assert_eq!(cursor.outcome(), Some(Ok((fixture["payloadStart"].as_u64().unwrap() as usize, fixture["payloadEnd"].as_u64().unwrap() as usize))));
            let (start, end) = cursor.outcome().unwrap().unwrap();
            assert_eq!(&bytes[start..end], parse(&bytes).unwrap());
            assert_eq!(cursor.work_demand(), 0);
            assert_eq!(pages.contiguous_at(0).unwrap().as_ptr(), pointer);
        }
        while !pages.cold_retire_page(usize::MAX).unwrap().terminal {}
        for length in [0, 1, 19] {
            let mut source = PagedBytes::<8192>::try_from_slice(&bytes[..length]).unwrap();
            {
                let (mut cursor, _) = wallet.run(grant, 1, |effect| PagedWebpLosslessCursor::admit(&source, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
                while cursor.outcome().is_none() { wallet.run(grant, cursor.work_demand(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
                assert_eq!(cursor.outcome(), Some(Err(ContainerError::Truncated)));
                assert_eq!(parse(&bytes[..length]), Err(ContainerError::Truncated));
            }
            while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
        }
        for (index, expected) in [(12, ContainerError::UnsupportedChunk), (bytes.len() - 1, ContainerError::Padding)] {
            let mut altered = bytes.clone(); altered[index] ^= 1;
            let mut source = PagedBytes::<8192>::try_from_slice(&altered).unwrap();
            {
                let (mut cursor, _) = wallet.run(grant, 1, |effect| PagedWebpLosslessCursor::admit(&source, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
                while cursor.outcome().is_none() { wallet.run(grant, cursor.work_demand(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
                assert_eq!(cursor.outcome(), Some(Err(expected)));
                assert_eq!(parse(&altered), Err(expected));
            }
            while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
        }
    }
