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
