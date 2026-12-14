    use super::*;
    use semio_framework_value::{retained_clone::AuthoringWallet,RetainedCloneGrant};
    fn pixel(value:&serde_json::Value)->[u8;4] { let mut p=[0;4]; for (i,c) in p.iter_mut().enumerate(){*c=value[i].as_u64().unwrap() as u8;} p }
    #[test]
    fn fixture_cache_initialization_insertion_and_collision() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️color-cache.json")).unwrap();
        let stock=RetainedCloneGrant{maximum_items:2,maximum_copy_bytes:256,maximum_depth:1,..Default::default()};
        let mut wallet=AuthoringWallet::new(stock,100000);
        for row in fixture["cases"].as_array().unwrap() {
            let bits=row["bits"].as_u64().unwrap() as u8; let mut slots=vec![[9;4];1usize<<bits];
            let (mut cache,_)=wallet.run(stock,1,|effect|ColorCache::admit(&mut slots,bits,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            assert_eq!(wallet.run(stock,2,|effect|cache.lookup(0,false,effect)).unwrap().unwrap().output.unwrap().err(),Some(ColorCacheError::NotReady));
            let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};
            assert!(wallet.run(denied,2,|effect|cache.initialize(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert_eq!(wallet.run(stock,2,|effect|cache.initialize(true,effect)).unwrap().unwrap().output.unwrap().err(),Some(ColorCacheError::Cancelled));
            assert_eq!(cache.initialized(),0);
            while !cache.ready(){wallet.run(stock,2,|effect|cache.initialize(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();}
            assert!(wallet.run(denied,2,|effect|cache.lookup(0,false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert_eq!(wallet.run(stock,2,|effect|cache.lookup(0,true,effect)).unwrap().unwrap().output.unwrap().err(),Some(ColorCacheError::Cancelled));
            assert_eq!(wallet.run(stock,2,|effect|cache.lookup(0,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap().0,[0;4]);
            let input=pixel(&row["pixel"]); let expected=row["slot"].as_u64().unwrap() as usize;
            assert!(wallet.run(denied,3,|effect|cache.insert(input,false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert_eq!(wallet.run(stock,3,|effect|cache.insert(input,true,effect)).unwrap().unwrap().output.unwrap().err(),Some(ColorCacheError::Cancelled));
            let (slot,_)=wallet.run(stock,3,|effect|cache.insert(input,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); assert_eq!(slot,expected);
            assert_eq!(wallet.run(stock,2,|effect|cache.lookup(slot,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap().0,input);
            assert_eq!(wallet.run(stock,2,|effect|cache.lookup(1usize<<bits,false,effect)).unwrap().unwrap().output.unwrap().err(),Some(ColorCacheError::Bounds));
        }
        let row=&fixture["collision"]; let mut slots=[[1;4];2];
        let (mut cache,_)=wallet.run(stock,1,|effect|ColorCache::admit(&mut slots,1,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        while !cache.ready(){wallet.run(stock,2,|effect|cache.initialize(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();}
        for key in ["first","second","third"] { assert_eq!(wallet.run(stock,3,|effect|cache.insert(pixel(&row[key]),false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap().0,1); }
        assert_eq!(wallet.run(stock,2,|effect|cache.lookup(1,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap().0,pixel(&row["lookup"]));
    }
    #[test]
    fn rejects_invalid_size_and_cache_bits() {
        let stock=RetainedCloneGrant{maximum_items:2,maximum_copy_bytes:256,maximum_depth:1,..Default::default()}; let mut wallet=AuthoringWallet::new(stock,100);
        let mut slots=[[0;4];2];
        for bits in [0,2,12] { assert!(matches!(wallet.run(stock,1,|effect|ColorCache::admit(&mut slots,bits,false,effect)).unwrap().unwrap().output.unwrap(),Err(ColorCacheError::Bounds))); }
        assert!(matches!(wallet.run(stock,1,|effect|ColorCache::admit(&mut slots,1,true,effect)).unwrap().unwrap().output.unwrap(),Err(ColorCacheError::Cancelled)));
    }
