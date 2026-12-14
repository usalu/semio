    use super::*;
    use super::super::{LiteralFeatures, Vp8lLiteralCursor};
    use super::super::super::huffman::Vp8lHuffman;
    use semio_framework_value::{retained_clone::AuthoringWallet, RetainedCloneGrant};

    fn table<'a>(lengths:&'a [u8], stock:RetainedCloneGrant, wallet:&mut AuthoringWallet) -> Vp8lHuffman<'a> {
        let bytes=size_of::<Vp8lHuffman<'_>>() as u64;
        let turn=wallet.run(stock,bytes,|effect|Vp8lHuffman::admit(lengths,false,effect)).unwrap().unwrap();
        let (mut tree,_)=turn.output.unwrap().unwrap().unwrap();
        while !tree.ready() { wallet.run(stock,2,|effect|tree.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        tree
    }

    #[test]
    fn extra_bit_frontier_waits_for_every_overlapping_pixel() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️output.json")).unwrap();
        let expected=&fixture["subtract_green_overlap"];
        let source=[0x2f,5,0,0,0,0x05,0x40,0x90,0xf0,0x5f,0xb7,0x5e,0x74,0xa8,0xff,0x29,0];
        let mut green=[0u8;280];green[138]=1;green[260]=1;
        let mut red=[0u8;256];red[23]=1;let mut blue=[0u8;256];blue[67]=1;let mut alpha=[0u8;256];alpha[255]=1;let mut distance=[0u8;40];distance[1]=1;
        let bytes=size_of::<Vp8lHuffman<'_>>();let stock=RetainedCloneGrant{maximum_items:3,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};
        let mut wallet=AuthoringWallet::new(stock,(bytes*10+100000) as u128);
        let g=table(&green,stock,&mut wallet);let r=table(&red,stock,&mut wallet);let b=table(&blue,stock,&mut wallet);let a=table(&alpha,stock,&mut wallet);let d=table(&distance,stock,&mut wallet);
        let trees=[&g,&r,&b,&a,&d];let features=LiteralFeatures{transforms:false,cache_bits:0,meta_groups:1};
        let turn=wallet.run(stock,1,|effect|Vp8lLiteralCursor::admit(&source,124,127,trees,6,1,6,features,false,effect)).unwrap().unwrap();
        let (mut literal,_)=turn.output.unwrap().unwrap().unwrap();let mut pixels=[[0xeeu8;4];6];
        let turn=wallet.run(stock,1,|effect|Vp8lOutputStore::admit(&mut literal,&mut pixels,false,effect)).unwrap().unwrap();
        let (mut output,_)=turn.output.unwrap().unwrap().unwrap();
        assert!(matches!(wallet.run(stock,1,|effect|output.begin_subtract_green(false,effect)).unwrap().unwrap().output.unwrap(),Err(OutputError::Mismatch)));
        while output.copy_remaining == 0 { let step=wallet.run(stock,5,|effect|output.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); assert_eq!(step.failure,None); }
        assert_eq!((output.written_pixels(),output.copy_remaining,output.position_bits(),output.copy_end_bit),(1,5,126,127));
        for count in 2..=6 {
            let step=wallet.run(stock,5,|effect|output.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            assert_eq!(step.written,count);
            assert_eq!(output.position_bits(),if count == 6 {127} else {126});
        }
        assert!(output.complete());
        assert!(output.destination.iter().all(|pixel| *pixel == [23,138,67,255]));
        let denied=RetainedCloneGrant { maximum_copy_bytes:0, ..stock };
        assert!(wallet.run(denied,1,|effect|output.begin_subtract_green(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(matches!(wallet.run(stock,1,|effect|output.begin_subtract_green(true,effect)).unwrap().unwrap().output.unwrap(),Err(OutputError::Cancelled)));
        assert!(wallet.run(stock,1,|effect|output.begin_subtract_green(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_some());
        assert!(!output.complete());
        assert!(wallet.run(stock,5,|effect|output.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(wallet.run(stock,3,|effect|output.advance_subtract_green(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(matches!(wallet.run(stock,4,|effect|output.advance_subtract_green(true,effect)).unwrap().unwrap().output.unwrap(),Err(OutputError::Cancelled)));
        for count in 1..=6 {
            let before = output.subtract_green_position;
            assert!(wallet.run(denied,4,|effect|output.advance_subtract_green(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert!(matches!(wallet.run(stock,4,|effect|output.advance_subtract_green(true,effect)).unwrap().unwrap().output.unwrap(),Err(OutputError::Cancelled)));
            assert_eq!(output.subtract_green_position,before);
            let turn=wallet.run(stock,4,|effect|output.advance_subtract_green(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            assert_eq!(turn.written,count); assert_eq!(turn.complete,count==6);
        }
        assert!(wallet.run(stock,4,|effect|output.advance_subtract_green(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(matches!(wallet.run(stock,1,|effect|output.begin_subtract_green(false,effect)).unwrap().unwrap().output.unwrap(),Err(OutputError::Mismatch)));
        drop(output);assert_eq!(literal.position_bits(),127);
        for (row,pixel) in pixels.iter().enumerate() { for (index,value) in pixel.iter().enumerate() { assert_eq!(u64::from(*value),expected["rgba_row"][row][index].as_u64().unwrap()); } }
    }

    #[test]
    fn completed_output_applies_nonzero_and_wrapping_inverse() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️subtract-green.json")).unwrap();
        for row in fixture["valid"].as_array().unwrap() {
            let rgba=&row["encoded_rgba"];
            let mut green=[0u8;280];green[rgba[1].as_u64().unwrap() as usize]=1;
            let mut red=[0u8;256];red[rgba[0].as_u64().unwrap() as usize]=1;
            let mut blue=[0u8;256];blue[rgba[2].as_u64().unwrap() as usize]=1;
            let mut alpha=[0u8;256];alpha[rgba[3].as_u64().unwrap() as usize]=1;
            let mut distance=[0u8;40];distance[0]=1;
            let bytes=size_of::<Vp8lHuffman<'_>>();let stock=RetainedCloneGrant{maximum_items:3,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};
            let mut wallet=AuthoringWallet::new(stock,(bytes*10+100000) as u128);
            let g=table(&green,stock,&mut wallet);let r=table(&red,stock,&mut wallet);let b=table(&blue,stock,&mut wallet);let a=table(&alpha,stock,&mut wallet);let d=table(&distance,stock,&mut wallet);
            let source=[0u8];let trees=[&g,&r,&b,&a,&d];let features=LiteralFeatures{transforms:false,cache_bits:0,meta_groups:1};
            let turn=wallet.run(stock,1,|effect|Vp8lLiteralCursor::admit(&source,0,0,trees,1,1,1,features,false,effect)).unwrap().unwrap();
            let (mut literal,_)=turn.output.unwrap().unwrap().unwrap();let mut pixels=[[0u8;4];1];
            let turn=wallet.run(stock,1,|effect|Vp8lOutputStore::admit(&mut literal,&mut pixels,false,effect)).unwrap().unwrap();
            let (mut output,_)=turn.output.unwrap().unwrap().unwrap();
            while !output.complete() { wallet.run(stock,5,|effect|output.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            wallet.run(stock,1,|effect|output.begin_subtract_green(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            wallet.run(stock,4,|effect|output.advance_subtract_green(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            assert!(output.complete());drop(output);
            for (i,channel) in pixels[0].iter().enumerate(){assert_eq!(u64::from(*channel),row["rgba"][i].as_u64().unwrap());}
        }
    }

    #[test]
    fn imageio_overlap_is_written_before_entropy_resumes() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️output.json")).unwrap();
        let expected=&fixture["overlap"];
        let source=[0x2f,3,0,0,0,0,8,0x12,0xfa,0xcf,0xd6,0x8b,0x0e,0xf5,0x3f,0x05];
        let mut green=[0u8;280];green[0]=1;green[258]=1;
        let mut red=[0u8;256];red[23]=1;let mut blue=[0u8;256];blue[67]=1;let mut alpha=[0u8;256];alpha[255]=1;let mut distance=[0u8;40];distance[1]=1;
        let bytes=size_of::<Vp8lHuffman<'_>>();let stock=RetainedCloneGrant{maximum_items:3,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};
        let mut wallet=AuthoringWallet::new(stock,(bytes*10+100000) as u128);
        let g=table(&green,stock,&mut wallet);let r=table(&red,stock,&mut wallet);let b=table(&blue,stock,&mut wallet);let a=table(&alpha,stock,&mut wallet);let d=table(&distance,stock,&mut wallet);
        let trees=[&g,&r,&b,&a,&d];let features=LiteralFeatures{transforms:false,cache_bits:0,meta_groups:1};
        let turn=wallet.run(stock,1,|effect|Vp8lLiteralCursor::admit(&source,121,123,trees,4,1,4,features,false,effect)).unwrap().unwrap();
        let (mut advanced,_)=turn.output.unwrap().unwrap().unwrap();
        wallet.run(stock,4,|effect|advanced.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let mut unused=[[0u8;4];4];
        let turn=wallet.run(stock,1,|effect|Vp8lOutputStore::admit(&mut advanced,&mut unused,false,effect)).unwrap().unwrap();
        assert!(matches!(turn.output.unwrap(),Err(OutputError::Mismatch)));
        let turn=wallet.run(stock,1,|effect|Vp8lLiteralCursor::admit(&source,121,123,trees,4,1,4,features,false,effect)).unwrap().unwrap();
        let (mut literal,_)=turn.output.unwrap().unwrap().unwrap();
        let mut wrong=[[0u8;4];3];
        let turn=wallet.run(stock,1,|effect|Vp8lOutputStore::admit(&mut literal,&mut wrong,false,effect)).unwrap().unwrap();
        assert!(matches!(turn.output.unwrap(),Err(OutputError::Mismatch)));
        let mut pixels=[[0xeeu8;4];4];
        let turn=wallet.run(stock,1,|effect|Vp8lOutputStore::admit(&mut literal,&mut pixels,false,effect)).unwrap().unwrap();
        let (mut output,_)=turn.output.unwrap().unwrap().unwrap();
        while output.copy_remaining == 0 {
            let turn=wallet.run(stock,5,|effect|output.advance(false,effect)).unwrap().unwrap();
            let step=turn.output.unwrap().unwrap().unwrap();assert_eq!(step.failure,None);
        }
        assert_eq!(output.written_pixels(),1);assert_eq!(output.copy_remaining,3);
        let position=output.position_bits();
        let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};
        assert!(wallet.run(denied,5,|effect|output.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(wallet.run(stock,4,|effect|output.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(matches!(wallet.run(stock,5,|effect|output.advance(true,effect)).unwrap().unwrap().output.unwrap(),Err(OutputError::Cancelled)));
        assert_eq!((output.written_pixels(),output.copy_remaining,output.position_bits()),(1,3,position));
        for count in 2..=4 {
            let turn=wallet.run(stock,5,|effect|output.advance(false,effect)).unwrap().unwrap();
            let step=turn.output.unwrap().unwrap().unwrap();assert_eq!(step.written,count);assert_eq!(step.progress.copied_items,1);
        }
        assert!(output.complete());assert_eq!(output.position_bits(),123);drop(output);
        assert!(literal.complete());assert_eq!(literal.position_bits(),123);assert_eq!(literal.failure(),None);
        for (row,pixel) in pixels.iter().enumerate() { for (index,value) in pixel.iter().enumerate() { assert_eq!(u64::from(*value),expected["rgba_row"][row][index].as_u64().unwrap()); } }
    }
    #[test]
    fn sharp_cache_follows_literals_and_backreferences() {
        use super::super::cache::ColorCache;
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️cache-output.json")).unwrap();
        let hex=fixture["payload_hex"].as_str().unwrap();
        let source=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();
        let mut green=[0u8;282];green[0]=1;green[256]=2;green[280]=2;
        let mut red=[0u8;256];red[0]=1;red[23]=1;
        let mut blue=[0u8;256];blue[67]=1;let mut alpha=[0u8;256];alpha[255]=1;let mut distance=[0u8;40];distance[4]=1;
        let bytes=size_of::<Vp8lHuffman<'_>>();let stock=RetainedCloneGrant{maximum_items:4,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};
        let mut wallet=AuthoringWallet::new(stock,(bytes*10+100000) as u128);
        let g=table(&green,stock,&mut wallet);let r=table(&red,stock,&mut wallet);let b=table(&blue,stock,&mut wallet);let a=table(&alpha,stock,&mut wallet);let d=table(&distance,stock,&mut wallet);
        let trees=[&g,&r,&b,&a,&d];let features=LiteralFeatures{transforms:false,cache_bits:1,meta_groups:1};
        let (mut literal,_)=wallet.run(stock,1,|effect|Vp8lLiteralCursor::admit(&source,fixture["start_bit"].as_u64().unwrap() as usize,fixture["end_bit"].as_u64().unwrap() as usize,trees,4,1,4,features,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let mut slots=[[9;4];2];let (mut cache,_)=wallet.run(stock,1,|effect|ColorCache::admit(&mut slots,1,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let mut pixels=[[0xeeu8;4];4];
        assert!(matches!(wallet.run(stock,1,|effect|Vp8lOutputStore::admit(&mut literal,&mut pixels,false,effect)).unwrap().unwrap().output.unwrap(),Err(OutputError::Mismatch)));
        assert!(matches!(wallet.run(stock,1,|effect|Vp8lOutputStore::admit_cached(&mut literal,&mut pixels,&mut cache,false,effect)).unwrap().unwrap().output.unwrap(),Err(OutputError::Mismatch)));
        while !cache.ready(){wallet.run(stock,2,|effect|cache.initialize(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();}
        let (mut output,_)=wallet.run(stock,1,|effect|Vp8lOutputStore::admit_cached(&mut literal,&mut pixels,&mut cache,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        while !output.complete() {
            let before=(output.written_pixels(),output.position_bits());let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};
            assert!(wallet.run(denied,8,|effect|output.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert!(matches!(wallet.run(stock,8,|effect|output.advance(true,effect)).unwrap().unwrap().output.unwrap(),Err(OutputError::Cancelled)));
            assert_eq!((output.written_pixels(),output.position_bits()),before);
            let step=wallet.run(stock,8,|effect|output.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();assert_eq!(step.failure,None);
        }
        assert_eq!(output.position_bits(),fixture["end_bit"].as_u64().unwrap() as usize);drop(output);
        for (row,pixel) in pixels.iter().enumerate(){for (channel,value) in pixel.iter().enumerate(){assert_eq!(u64::from(*value),fixture["rgba_row"][row][channel].as_u64().unwrap());}}
        let (mut second,_)=wallet.run(stock,1,|effect|Vp8lLiteralCursor::admit(&source,148,157,trees,4,1,4,features,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let mut next_pixels=[[0u8;4];4];
        assert!(matches!(wallet.run(stock,1,|effect|Vp8lOutputStore::admit_cached(&mut second,&mut next_pixels,&mut cache,false,effect)).unwrap().unwrap().output.unwrap(),Err(OutputError::Mismatch)));
    }

