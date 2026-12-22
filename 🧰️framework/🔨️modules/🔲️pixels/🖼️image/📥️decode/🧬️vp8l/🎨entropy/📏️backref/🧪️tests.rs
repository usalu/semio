    use super::*;
    use super::super::{LiteralError, LiteralFeatures, Vp8lLiteralCursor};
    use semio_framework_value::{retained_clone::AuthoringWallet, RetainedCloneGrant};

    fn table<'a>(lengths:&'a [u8], stock:RetainedCloneGrant, wallet:&mut AuthoringWallet) -> Vp8lHuffman<'a> {
        let bytes = size_of::<Vp8lHuffman<'_>>() as u64;
        let turn = wallet.run(stock,bytes,|effect|Vp8lHuffman::admit(lengths,false,effect)).unwrap().unwrap();
        let (mut tree,_) = turn.output.unwrap().unwrap().unwrap();
        while !tree.ready() { wallet.run(stock,2,|effect|tree.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        tree
    }

    #[test]
    fn prefix_and_plane_reference_vectors() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️backref.json")).unwrap();
        for case in fixture["prefix"].as_array().unwrap() {
            assert_eq!(u64::from(prefix_value(case["prefix"].as_u64().unwrap() as u16,case["extra"].as_u64().unwrap() as u32)),case["value"].as_u64().unwrap());
        }
        for case in fixture["mapping"].as_array().unwrap() {
            assert_eq!(map_distance(case["code"].as_u64().unwrap() as u32,case["width"].as_u64().unwrap() as u32) as u64,case["distance"].as_u64().unwrap());
        }
        let reference = fixture["reference_plane_hex"].as_str().unwrap().as_bytes();
        assert_eq!(reference.len(),240);
        for (index, digits) in reference.chunks_exact(2).enumerate() {
            let packed = u8::from_str_radix(std::str::from_utf8(digits).unwrap(),16).unwrap();
            for width in [1u32,2,8,16384] {
                let expected = (i64::from(packed >> 4) * i64::from(width) + 8 - i64::from(packed & 15)).max(1) as usize;
                assert_eq!(map_distance(index as u32 + 1,width),expected);
            }
        }
    }

    #[test]
    fn independently_decoded_overlap_command_and_literal_handoff() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️backref.json")).unwrap(); let expected=&fixture["overlap"];
        let source = [0x2f,3,0,0,0,0,8,0x12,0xfa,0xcf,0xd6,0x8b,0x0e,0xf5,0x3f,0x05];
        let mut green=[0u8;280]; green[0]=1; green[258]=1;
        let mut red=[0u8;256]; red[23]=1; let mut blue=[0u8;256]; blue[67]=1; let mut alpha=[0u8;256]; alpha[255]=1;
        let mut distance=[0u8;40]; distance[1]=1;
        let bytes=size_of::<Vp8lHuffman<'_>>(); let stock=RetainedCloneGrant{maximum_items:2,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};
        let mut wallet=AuthoringWallet::new(stock,(bytes*10+100000) as u128);
        let g=table(&green,stock,&mut wallet); let r=table(&red,stock,&mut wallet); let b=table(&blue,stock,&mut wallet); let a=table(&alpha,stock,&mut wallet); let d=table(&distance,stock,&mut wallet);
        let trees=[&g,&r,&b,&a,&d]; let features=LiteralFeatures{transforms:false,cache_bits:0,meta_groups:1};
        let turn=wallet.run(stock,1,|effect|Vp8lLiteralCursor::admit(&source,121,123,trees,4,1,4,features,false,effect)).unwrap().unwrap();
        let (mut literal,_)=turn.output.unwrap().unwrap().unwrap(); let mut pixels=Vec::new();
        while literal.failure().is_none() {
            let step=wallet.run(stock,4,|effect|literal.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            if let Some(pixel)=step.pixel { pixels.push(pixel); }
        }
        assert_eq!(literal.failure(),Some(LiteralError::BackReference));
        let (symbol,start,written)=literal.backreference().unwrap(); assert_eq!((symbol,start,written),(258,123,1));
        let insufficient=RetainedCloneGrant{maximum_items:1,..stock};
        assert!(wallet.run(insufficient,2,|effect|Vp8lBackrefCursor::admit_from_literal(&mut literal,false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(wallet.run(stock,1,|effect|Vp8lBackrefCursor::admit_from_literal(&mut literal,false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert_eq!(literal.backreference(),Some((symbol,start,written)));
        let turn=wallet.run(stock,2,|effect|Vp8lBackrefCursor::admit_from_literal(&mut literal,false,effect)).unwrap().unwrap();
        let (mut cursor,receipt)=turn.output.unwrap().unwrap().unwrap();
        assert_eq!(receipt.copied_items,2);
        assert!(literal.backreference().is_none());
        assert!(matches!(wallet.run(stock,2,|effect|Vp8lBackrefCursor::admit_from_literal(&mut literal,false,effect)).unwrap().unwrap().output.unwrap(),Err(BackrefError::Bounds)));
        let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};
        assert!(wallet.run(denied,4,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(wallet.run(stock,3,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(matches!(wallet.run(stock,4,|effect|cursor.advance(true,effect)).unwrap().unwrap().output.unwrap(),Err(BackrefError::Cancelled)));
        while cursor.outcome().is_none() { wallet.run(stock,4,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        let command=cursor.outcome().unwrap().unwrap(); assert_eq!((command.length,command.distance,command.end_bit),(3,1,123));
        for _ in 0..command.length { let pixel=pixels[pixels.len()-command.distance]; pixels.push(pixel); }
        assert_eq!(pixels.len(),4);
        for pixel in pixels { for (index,value) in pixel.iter().enumerate() { assert_eq!(u64::from(*value),expected["rgba"][index].as_u64().unwrap()); } }
    }

    #[test]
    fn maximum_prefix_extra_bits_are_funded_and_exact() {
        let mut lengths=[0u8;40]; lengths[39]=1;
        let bytes=size_of::<Vp8lHuffman<'_>>(); let stock=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};
        let mut wallet=AuthoringWallet::new(stock,(bytes+10000) as u128); let tree=table(&lengths,stock,&mut wallet);
        let source=[255u8,255,255,15]; let written=1_048_456usize;
        let turn=wallet.run(stock,1,|effect|Vp8lBackrefCursor::admit(&source,0,28,&tree,279,1,written,written+4096,false,effect)).unwrap().unwrap();
        let (mut cursor,_)=turn.output.unwrap().unwrap().unwrap();
        while cursor.outcome().is_none() {
            let turn=wallet.run(stock,4,|effect|cursor.advance(false,effect)).unwrap().unwrap();
            assert_eq!(turn.performed,4); assert_eq!(turn.output.unwrap().unwrap().unwrap().progress.copied_items,1);
        }
        assert_eq!(cursor.outcome(),Some(Ok(BackrefCommand { length:4096, distance:1_048_456, end_bit:28 })));
    }

    #[test]
    fn rejects_history_and_output_overrun() {
        let lengths=[1u8;1]; let mut distance=[0u8;40]; distance[0]=lengths[0];
        let bytes=size_of::<Vp8lHuffman<'_>>(); let stock=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};
        let mut wallet=AuthoringWallet::new(stock,(bytes+10000) as u128); let tree=table(&distance,stock,&mut wallet); let source=[];
        for (width,written,total,error) in [(4,1,4,BackrefError::Distance),(1,1,3,BackrefError::OutputLimit)] {
            let turn=wallet.run(stock,1,|effect|Vp8lBackrefCursor::admit(&source,0,0,&tree,258,width,written,total,false,effect)).unwrap().unwrap();
            let (mut cursor,_)=turn.output.unwrap().unwrap().unwrap();
            while cursor.outcome().is_none() { wallet.run(stock,4,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            assert_eq!(cursor.outcome(),Some(Err(error)));
        }
    }

    #[test]
    fn paged_backref_preserves_literal_custody() {
        use semio_framework_value::paged::PagedBytes;
        use super::super::PagedVp8lLiteralCursor;
        let payload = [0x2f,3,0,0,0,0,8,0x12,0xfa,0xcf,0xd6,0x8b,0x0e,0xf5,0x3f,0x05];
        let mut bytes = vec![0u8; 4112]; bytes[4094..4110].copy_from_slice(&payload);
        let mut source = PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 8192, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 1_000_000);
        {
            let mut green=[0u8;280]; green[0]=1; green[258]=1; let mut red=[0u8;256]; red[23]=1; let mut blue=[0u8;256]; blue[67]=1; let mut alpha=[0u8;256]; alpha[255]=1; let mut distance=[0u8;40]; distance[1]=1;
            let g=table(&green,grant,&mut wallet); let r=table(&red,grant,&mut wallet); let b=table(&blue,grant,&mut wallet); let a=table(&alpha,grant,&mut wallet); let d=table(&distance,grant,&mut wallet);
            let trees=[&g,&r,&b,&a,&d]; let base=4094*8; let features=LiteralFeatures{transforms:false,cache_bits:0,meta_groups:1};
            let (mut literal,_) = wallet.run(grant,1,|effect|PagedVp8lLiteralCursor::admit(&source,base+121,base+123,trees,4,1,4,features,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            while literal.failure().is_none() { wallet.run(grant,4,|effect|literal.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            let before=literal.backreference().unwrap(); assert_eq!((before.0,before.1,before.2),(258,base+123,1));
            let denied=RetainedCloneGrant{maximum_items:1,..grant};
            assert!(wallet.run(denied,2,|effect|PagedVp8lBackrefCursor::admit_from_literal(&mut literal,false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert_eq!(literal.backreference(),Some(before));
            let (mut cursor,_) = wallet.run(grant,2,|effect|PagedVp8lBackrefCursor::admit_from_literal(&mut literal,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            assert!(literal.backreference().is_none());
            while cursor.outcome().is_none() { wallet.run(grant,4,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            let command=cursor.outcome().unwrap().unwrap(); assert_eq!((command.length,command.distance,command.end_bit),(3,1,base+123));
        }
        while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
    }
