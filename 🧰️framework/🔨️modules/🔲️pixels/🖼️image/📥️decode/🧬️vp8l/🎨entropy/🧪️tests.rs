    use super::*;
    use semio_framework_value::{retained_clone::AuthoringWallet, RetainedCloneGrant};

    fn table<'a>(lengths: &'a [u8], stock: RetainedCloneGrant, wallet: &mut AuthoringWallet) -> Vp8lHuffman<'a> {
        let bytes = size_of::<Vp8lHuffman<'_>>() as u64;
        let turn = wallet.run(stock, bytes, |effect| Vp8lHuffman::admit(lengths, false, effect)).unwrap().unwrap();
        let (mut tree, _) = turn.output.unwrap().unwrap().unwrap();
        while !tree.ready() {
            let turn = wallet.run(stock, 2, |effect| tree.advance(false, effect)).unwrap().unwrap();
            assert!(!matches!(turn.output.unwrap().unwrap().unwrap().status, super::super::huffman::HuffmanBuildStatus::Invalid(_)));
        }
        tree
    }

    fn read_roster(source: &[u8], start: usize, destination: &mut [u8], stock: RetainedCloneGrant, wallet: &mut AuthoringWallet) {
        use super::super::huffman::simple::{SimpleCodeCursor, SimpleRosterWriter};
        let turn = wallet.run(stock,1,|effect|SimpleCodeCursor::admit(source,start,91,destination.len() as u16,false,effect)).unwrap().unwrap();
        let (mut cursor, _) = turn.output.unwrap().unwrap().unwrap();
        while cursor.outcome().is_none() { wallet.run(stock,2,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        let code = cursor.outcome().unwrap().unwrap();
        let turn = wallet.run(stock,1,|effect|SimpleRosterWriter::admit(destination,code,false,effect)).unwrap().unwrap();
        let (mut writer, _) = turn.output.unwrap().unwrap().unwrap();
        while !writer.complete() { wallet.run(stock,2,|effect|writer.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
    }

    #[test]
    fn imageio_literal_pixel_and_paid_refusals() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️literal.json")).unwrap();
        let expected = &fixture["valid"][0];
        let source = [0x2f,0,0,0,0,0,0x01,0x12,0x09,0x11,0xfd,0x8f];
        let mut green = [0u8;280]; green[0]=1; green[4]=1;
        let mut red = [0u8;256]; red[0]=1;
        let mut blue = [0u8;256]; blue[0]=1;
        let mut alpha = [0u8;256]; alpha[255]=1;
        let mut distance = [0u8;40]; distance[0]=1;
        let bytes = size_of::<Vp8lHuffman<'_>>();
        let stock = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:bytes, maximum_depth:1, ..Default::default() };
        let mut wallet = AuthoringWallet::new(stock, (bytes*10 + 100000) as u128);
        let g = table(&green,stock,&mut wallet); let r = table(&red,stock,&mut wallet); let b = table(&blue,stock,&mut wallet); let a = table(&alpha,stock,&mut wallet); let d = table(&distance,stock,&mut wallet);
        let trees = [&g,&r,&b,&a,&d]; let features = LiteralFeatures { transforms:false, cache_bits:0, meta_groups:1 };
        let turn = wallet.run(stock, 1, |effect| Vp8lLiteralCursor::admit(&source,95,96,trees,1,1,1,features,false,effect)).unwrap().unwrap();
        let (mut cursor, _) = turn.output.unwrap().unwrap().unwrap();
        let denied = RetainedCloneGrant { maximum_copy_bytes:0, ..stock };
        assert!(wallet.run(denied,4,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(wallet.run(stock,3,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(matches!(wallet.run(stock,4,|effect|cursor.advance(true,effect)).unwrap().unwrap().output.unwrap(),Err(LiteralError::Cancelled)));
        assert_eq!(cursor.position_bits(),95);
        let mut pixel = None;
        while !cursor.complete() {
            let turn = wallet.run(stock,4,|effect|cursor.advance(false,effect)).unwrap().unwrap();
            assert_eq!(turn.performed,4);
            let step = turn.output.unwrap().unwrap().unwrap(); assert_eq!(step.failure,None);
            if step.pixel.is_some() { assert!(pixel.replace(step.pixel.unwrap()).is_none()); }
        }
        assert_eq!(cursor.position_bits(),96);
        let rgba = pixel.unwrap();
        for (index, value) in rgba.iter().enumerate() { assert_eq!(u64::from(*value),expected["rgba"][index].as_u64().unwrap()); }
        assert!(wallet.run(stock,4,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
    }

    #[test]
    fn independent_distinct_channels_consume_no_singleton_bits() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️literal.json")).unwrap();
        let expected = &fixture["valid"][1];
        let source = [0x2f,0,0,0,0,0x68,0x4b,0x2f,0x3a,0xd4,0xff,0];
        let mut green = [0u8;280];
        let mut red = [0u8;256];
        let mut blue = [0u8;256];
        let mut alpha = [0u8;256];
        let mut distance = [0u8;40];
        let bytes = size_of::<Vp8lHuffman<'_>>();
        let stock = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:bytes, maximum_depth:1, ..Default::default() };
        let mut wallet = AuthoringWallet::new(stock, (bytes*10 + 100000) as u128);
        read_roster(&source,44,&mut green,stock,&mut wallet);
        read_roster(&source,55,&mut red,stock,&mut wallet);
        read_roster(&source,66,&mut blue,stock,&mut wallet);
        read_roster(&source,77,&mut alpha,stock,&mut wallet);
        read_roster(&source,88,&mut distance,stock,&mut wallet);
        let g = table(&green,stock,&mut wallet); let r = table(&red,stock,&mut wallet); let b = table(&blue,stock,&mut wallet); let a = table(&alpha,stock,&mut wallet); let d = table(&distance,stock,&mut wallet);
        let trees = [&g,&r,&b,&a,&d]; let features = LiteralFeatures { transforms:false, cache_bits:0, meta_groups:1 };
        let turn = wallet.run(stock,1,|effect|Vp8lLiteralCursor::admit(&source,91,91,trees,1,1,1,features,false,effect)).unwrap().unwrap();
        let (mut cursor, _) = turn.output.unwrap().unwrap().unwrap();
        let mut pixel = None;
        while !cursor.complete() { let step = wallet.run(stock,4,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); assert_eq!(step.failure,None); if step.pixel.is_some() { pixel=step.pixel; } }
        assert_eq!(cursor.position_bits(),91);
        for (index,value) in pixel.unwrap().iter().enumerate() { assert_eq!(u64::from(*value),expected["rgba"][index].as_u64().unwrap()); }
    }

    #[test]
    fn unsupported_modes_backreferences_and_truncation_refuse() {
        let mut green = [0u8;280]; green[0]=1; green[256]=1;
        let mut red = [0u8;256]; red[0]=1;
        let mut blue = [0u8;256]; blue[0]=1;
        let mut alpha = [0u8;256]; alpha[255]=1;
        let mut distance = [0u8;40]; distance[0]=1;
        let bytes = size_of::<Vp8lHuffman<'_>>();
        let stock = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:bytes, maximum_depth:1, ..Default::default() };
        let mut wallet = AuthoringWallet::new(stock, (bytes*10 + 100000) as u128);
        let g = table(&green,stock,&mut wallet); let r = table(&red,stock,&mut wallet); let b = table(&blue,stock,&mut wallet); let a = table(&alpha,stock,&mut wallet); let d = table(&distance,stock,&mut wallet);
        let trees = [&g,&r,&b,&a,&d]; let source = [1u8];
        for (features, error) in [(LiteralFeatures { transforms:true, cache_bits:0, meta_groups:1 }, LiteralError::Transforms), (LiteralFeatures { transforms:false, cache_bits:12, meta_groups:1 }, LiteralError::ColorCache), (LiteralFeatures { transforms:false, cache_bits:1, meta_groups:1 }, LiteralError::Trees), (LiteralFeatures { transforms:false, cache_bits:0, meta_groups:2 }, LiteralError::MetaGroups)] {
            let turn = wallet.run(stock,1,|effect|Vp8lLiteralCursor::admit(&source,0,1,trees,1,1,1,features,false,effect)).unwrap().unwrap();
            assert!(matches!(turn.output.unwrap(),Err(found) if found == error));
        }
        let features = LiteralFeatures { transforms:false, cache_bits:0, meta_groups:1 };
        for (end, error) in [(1,LiteralError::BackReference),(0,LiteralError::Truncated)] {
            let turn = wallet.run(stock,1,|effect|Vp8lLiteralCursor::admit(&source,0,end,trees,1,1,1,features,false,effect)).unwrap().unwrap();
            let (mut cursor, _) = turn.output.unwrap().unwrap().unwrap();
            let turn = wallet.run(stock,4,|effect|cursor.advance(false,effect)).unwrap().unwrap();
            let step = turn.output.unwrap().unwrap().unwrap();
            assert_eq!(step.failure,Some(error)); assert_eq!(step.pixel,None); assert_eq!(step.progress.copied_items,1);
        }
    }

    #[test]
    fn paged_literal_matches_imageio_and_denies_depth() {
        use semio_framework_value::paged::PagedBytes;
        let payload = [0x2f,0,0,0,0,0,0x01,0x12,0x09,0x11,0xfd,0x8f];
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️literal.json")).unwrap();
        let mut bytes = vec![0u8; 4110]; bytes[4094..4106].copy_from_slice(&payload);
        let mut source = PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 8192, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 1_000_000);
        {
            let mut green = [0u8;280]; green[0] = 1; green[4] = 1;
            let mut red = [0u8;256]; red[0] = 1; let mut blue = [0u8;256]; blue[0] = 1; let mut alpha = [0u8;256]; alpha[255] = 1; let mut distance = [0u8;40]; distance[0] = 1;
            let g = table(&green,grant,&mut wallet); let r = table(&red,grant,&mut wallet); let b = table(&blue,grant,&mut wallet); let a = table(&alpha,grant,&mut wallet); let d = table(&distance,grant,&mut wallet);
            let trees = [&g,&r,&b,&a,&d]; let start = 4094 * 8 + 95; let features = LiteralFeatures { transforms:false, cache_bits:0, meta_groups:1 };
            let (mut cursor, _) = wallet.run(grant, 1, |effect| PagedVp8lLiteralCursor::admit(&source, start, start + 1, trees, 1, 1, 1, features, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            let denied = RetainedCloneGrant { maximum_depth: 1, ..grant };
            assert!(wallet.run(denied, 4, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert_eq!(cursor.position_bits(), start);
            let mut pixel = None;
            while !cursor.complete() { let turn = wallet.run(grant, 4, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); assert_eq!(turn.failure, None); if turn.pixel.is_some() { pixel = turn.pixel; } }
            assert_eq!(serde_json::json!(pixel.unwrap()), fixture["valid"][0]["rgba"]);
        }
        while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
    }
