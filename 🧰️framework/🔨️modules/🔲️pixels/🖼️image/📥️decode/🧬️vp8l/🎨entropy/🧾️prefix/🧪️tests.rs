    use super::*;
    use semio_framework_value::{retained_clone::AuthoringWallet,RetainedCloneGrant};
    #[test]
    fn neutral_prefixes_obey_funding_and_frontier(){
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️entropy-prefix.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap(){
            let hex=row["hex"].as_str().unwrap();let source=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();
            let start=row["start"].as_u64().unwrap() as usize;let end=row["end"].as_u64().unwrap() as usize;
            let stock=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<EntropyPrefixCursor<'_>>(),maximum_depth:1,..Default::default()};let mut wallet=AuthoringWallet::new(stock,1000);
            let (mut cursor,_)=wallet.run(stock,1,|effect|EntropyPrefixCursor::admit(&source,start,end,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            while cursor.outcome().is_none(){
                let before=cursor.position_bits();let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};
                assert!(wallet.run(denied,2,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
                assert!(wallet.run(stock,1,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
                assert!(matches!(wallet.run(stock,2,|effect|cursor.advance(true,effect)).unwrap().unwrap().output.unwrap(),Err(EntropyPrefixError::Cancelled)));
                assert_eq!(cursor.position_bits(),before);let turn=wallet.run(stock,2,|effect|cursor.advance(false,effect)).unwrap().unwrap();assert_eq!(turn.performed,2);turn.output.unwrap().unwrap().unwrap();
            }
            assert_eq!(cursor.position_bits(),row["next"].as_u64().unwrap() as usize,"{}",row["name"]);
            match cursor.outcome().unwrap(){Ok(value)=>{assert_eq!(u64::from(value.cache_bits),row["cache"].as_u64().unwrap());assert_eq!(value.has_meta_image,row["meta"].as_bool().unwrap());assert_eq!(value.next_bit,cursor.position_bits());},Err(e)=>assert_eq!(Some(match e{EntropyPrefixError::CacheBits=>"cache",EntropyPrefixError::Truncated=>"truncated",_=>panic!("unexpected error")}),row["error"].as_str())}
        }
    }
    #[test]
    fn sharp_header_transform_frontier(){
        use super::super::super::{Vp8lHeaderCursor,transform_tag::{TransformKind,TransformTag,TransformTagCursor}};
        let source=[0x2f,0x05,0,0,0,0x05,0x40,0x90,0xf0,0x5f,0xb7,0x5e,0x74,0xa8,0xff,0x29,0];
        let stock=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1024,maximum_depth:1,..Default::default()};let mut wallet=AuthoringWallet::new(stock,1000);
        let (mut header,_)=wallet.run(stock,1,|effect|Vp8lHeaderCursor::admit(&source,6,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        while header.outcome().is_none(){wallet.run(stock,2,|effect|header.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();}
        let dimensions=header.outcome().unwrap().unwrap();assert_eq!((dimensions.width,dimensions.height),(6,1));
        let (mut tag,_)=wallet.run(stock,1,|effect|TransformTagCursor::admit(&source,usize::from(header.position_bits()),source.len()*8,0,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        while tag.outcome().is_none(){wallet.run(stock,2,|effect|tag.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();}
        let (next,seen)=match tag.outcome().unwrap().unwrap(){TransformTag::Transform{kind:TransformKind::SubtractGreen,next_bit,seen}=>(next_bit,seen),_=>panic!("expected subtract green")};
        let (mut end,_)=wallet.run(stock,1,|effect|TransformTagCursor::admit(&source,next,source.len()*8,seen,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        while end.outcome().is_none(){wallet.run(stock,2,|effect|end.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();}
        let next=match end.outcome().unwrap().unwrap(){TransformTag::End{next_bit,..}=>next_bit,_=>panic!("expected transform end")};
        let (mut prefix,_)=wallet.run(stock,1,|effect|EntropyPrefixCursor::admit(&source,next,source.len()*8,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        while prefix.outcome().is_none(){wallet.run(stock,2,|effect|prefix.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();}
        assert_eq!(prefix.outcome(),Some(Ok(EntropyPrefix{cache_bits:0,has_meta_image:false,next_bit:46})));
    }


    #[test]
    fn paged_prefix_matches_neutral_across_pages() {
        use semio_framework_value::paged::PagedBytes;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️entropy-prefix.json")).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 8192, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 100000);
        for row in fixture["cases"].as_array().unwrap() {
            let hex = row["hex"].as_str().unwrap();
            let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
            let mut input = vec![0u8; 4096 + bytes.len()]; input[4095..4095+bytes.len()].copy_from_slice(&bytes);
            let mut source = PagedBytes::<8192>::try_from_slice(&input).unwrap();
            let base = 4095 * 8; let start = base + row["start"].as_u64().unwrap() as usize; let end = base + row["end"].as_u64().unwrap() as usize;
            {
                let (mut cursor, _) = wallet.run(grant, 1, |effect| PagedEntropyPrefixCursor::admit(&source, start, end, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
                let denied = RetainedCloneGrant { maximum_depth: 1, ..grant };
                assert!(wallet.run(denied, cursor.work_demand(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
                while cursor.outcome().is_none() { wallet.run(grant, cursor.work_demand(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
                assert_eq!(cursor.position_bits(), base + row["next"].as_u64().unwrap() as usize);
                match cursor.outcome().unwrap() { Ok(value) => { assert_eq!(u64::from(value.cache_bits), row["cache"].as_u64().unwrap()); assert_eq!(value.has_meta_image, row["meta"].as_bool().unwrap()); }, Err(error) => assert_eq!(Some(match error { EntropyPrefixError::CacheBits => "cache", EntropyPrefixError::Truncated => "truncated", _ => panic!("unexpected error") }), row["error"].as_str()) }
            }
            while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
        }
    }
