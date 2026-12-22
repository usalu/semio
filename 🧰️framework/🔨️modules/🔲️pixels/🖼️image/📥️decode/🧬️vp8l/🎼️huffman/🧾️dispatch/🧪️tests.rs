    use super::*;
    use semio_framework_value::{retained_clone::AuthoringWallet,RetainedCloneGrant};
    fn select(source:&[u8],start:usize,end:usize,stock:RetainedCloneGrant,wallet:&mut AuthoringWallet)->Result<PrefixDispatch,DispatchError>{
        let(mut cursor,_)=wallet.run(stock,1,|effect|PrefixDispatchCursor::admit(source,start,end,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};assert!(wallet.run(denied,2,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(wallet.run(stock,1,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());assert!(matches!(wallet.run(stock,2,|effect|cursor.advance(true,effect)).unwrap().unwrap().output.unwrap(),Err(DispatchError::Cancelled)));assert_eq!(cursor.position_bits(),start);
        wallet.run(stock,2,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap().outcome
    }
    #[test]
    fn discriminator_paid_cases(){let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️huffman-dispatch.json")).unwrap();let stock=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1024,maximum_depth:1,..Default::default()};let mut wallet=AuthoringWallet::new(stock,1000);for row in fixture["cases"].as_array().unwrap(){let source=[u8::from_str_radix(row["hex"].as_str().unwrap(),16).unwrap()];let result=select(&source,row["start"].as_u64().unwrap() as usize,row["end"].as_u64().unwrap() as usize,stock,&mut wallet);match result{Ok(x)=>{assert_eq!(x.next_bit as u64,row["next"].as_u64().unwrap());assert_eq!(if x.kind==PrefixKind::Simple{"simple"}else{"normal"},row["kind"].as_str().unwrap());},Err(e)=>{assert_eq!(e,DispatchError::Truncated);assert_eq!(row["kind"].as_str(),Some("truncated"));}}}}
    #[test]
    fn paged_dispatch_obeys_depth_and_matches_original() {
        use semio_framework_value::paged::PagedBytes;
        let grant = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 8192, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 1024);
        for (byte, kind) in [(0u8, PrefixKind::Normal), (1u8, PrefixKind::Simple)] {
            let mut input = vec![0u8; 4097]; input[4096] = byte;
            let mut source = PagedBytes::<8192>::try_from_slice(&input).unwrap();
            {
                let start = 4096 * 8;
                let (mut cursor, _) = wallet.run(grant, 1, |effect| PagedPrefixDispatchCursor::admit(&source, start, start + 1, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
                let denied = RetainedCloneGrant { maximum_depth: 1, ..grant };
                assert!(wallet.run(denied, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
                assert_eq!(cursor.position_bits(), start);
                let turn = wallet.run(grant, cursor.work_demand().unwrap(), |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
                assert_eq!(turn.outcome, Ok(PrefixDispatch { kind, next_bit: start + 1 }));
            }
            while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
        }
    }
