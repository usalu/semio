    use super::*;
    use semio_framework_value::{retained_clone::AuthoringWallet, RetainedCloneGrant};

    #[test]
    fn invalid_trees_preserve_failure_receipts() {
        for (lengths, expected) in [(&[1, 1, 1][..], HuffmanError::Oversubscribed), (&[2, 2][..], HuffmanError::Incomplete), (&[16][..], HuffmanError::Length)] {
            let bytes = size_of::<Vp8lHuffman<'_>>();
            let stock = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:bytes, maximum_depth:1, ..Default::default() };
            let mut wallet = AuthoringWallet::new(stock, (bytes + 1000) as u128);
            let turn = wallet.run(stock, bytes as u64, |effect| Vp8lHuffman::admit(lengths, false, effect)).unwrap().unwrap();
            let (mut table, _) = turn.output.unwrap().unwrap().unwrap();
            loop {
                let turn = wallet.run(stock, 2, |effect| table.advance(false, effect)).unwrap().unwrap();
                let step = turn.output.unwrap().unwrap().unwrap();
                assert_eq!(step.progress.copied_items, 1);
                if let HuffmanBuildStatus::Invalid(error) = step.status { assert_eq!(error, expected); break; }
            }
            assert!(!table.ready());
        }
    }

    #[test]
    fn canonical_symbols_and_refused_turns() {
        let lengths = [1, 2, 2];
        let bytes = size_of::<Vp8lHuffman<'_>>();
        let stock = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:bytes, maximum_depth:1, ..Default::default() };
        let mut wallet = AuthoringWallet::new(stock, (bytes + 1000) as u128);
        let turn = wallet.run(stock, bytes as u64, |effect| Vp8lHuffman::admit(&lengths, false, effect)).unwrap().unwrap();
        let (mut table, _) = turn.output.unwrap().unwrap().unwrap();
        let denied = RetainedCloneGrant { maximum_copy_bytes:0, ..stock };
        let turn = wallet.run(denied, 2, |effect| table.advance(false, effect)).unwrap().unwrap();
        assert!(turn.output.unwrap().unwrap().is_none());
        assert_eq!(table.core.index, 0);
        let turn = wallet.run(stock, 2, |effect| table.advance(true, effect)).unwrap().unwrap();
        assert!(matches!(turn.output.unwrap(), Err(HuffmanError::Cancelled)));
        assert_eq!(table.core.index, 0);
        while !table.ready() {
            let turn = wallet.run(stock, 2, |effect| table.advance(false, effect)).unwrap().unwrap();
            assert_eq!(turn.performed, 2);
            let step = turn.output.unwrap().unwrap().unwrap();
            assert!(!matches!(step.status, HuffmanBuildStatus::Invalid(_)));
        }
        for (bits, expected) in [("0", 0), ("10", 1), ("11", 2)] {
            let turn = wallet.run(stock, 1, |effect| table.lookup(false, effect)).unwrap().unwrap();
            let (mut lookup, _) = turn.output.unwrap().unwrap().unwrap();
            for bit in bits.bytes() {
                let turn = wallet.run(stock, 1, |effect| lookup.advance(bit == b'1', false, effect)).unwrap().unwrap();
                let (_, progress) = turn.output.unwrap().unwrap().unwrap();
                assert_eq!(progress.copied_items, 1);
            }
            assert_eq!(lookup.result(), Some(expected));
        }
    }
    #[test]
    fn completed_table_releases_roster_with_paid_transfer() {
        let bytes=2*size_of::<Option<Vp8lHuffman<'_>>>();
        let stock=RetainedCloneGrant{maximum_items:2,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};
        let mut wallet=AuthoringWallet::new(stock,(bytes*10+10000) as u128);
        let table={
            let lengths=vec![1u8,2,2];
            let (builder,_)=wallet.run(stock,size_of::<Vp8lHuffman<'_>>() as u64,|effect|Vp8lHuffman::admit(&lengths,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            let mut slot=Some(builder);
            assert!(matches!(wallet.run(stock,bytes as u64,|effect|Vp8lHuffman::detach(&mut slot,false,effect)).unwrap().unwrap().output.unwrap(),Err(HuffmanError::NotReady)));
            while !slot.as_ref().unwrap().ready(){wallet.run(stock,2,|effect|slot.as_mut().unwrap().advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();}
            let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};
            assert!(wallet.run(denied,bytes as u64,|effect|Vp8lHuffman::detach(&mut slot,false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert!(matches!(wallet.run(stock,bytes as u64,|effect|Vp8lHuffman::detach(&mut slot,true,effect)).unwrap().unwrap().output.unwrap(),Err(HuffmanError::Cancelled)));
            assert!(slot.as_ref().unwrap().ready());
            let (table,progress)=wallet.run(stock,bytes as u64,|effect|Vp8lHuffman::detach(&mut slot,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            assert_eq!(progress.copied_items,2);assert!(slot.is_none());table
        };
        assert_eq!(table.alphabet_size(),3);assert_eq!(table.prefix_symbol(0,1),Some(0));assert_eq!(table.prefix_symbol(2,2),Some(1));assert_eq!(table.prefix_symbol(3,2),Some(2));
    }


    #[test]
    fn bounded_ordered_table_initialization_preserves_frontier(){
        let law:serde_json::Value=serde_json::from_str(include_str!("../📦️container/paged-webp.json")).unwrap();let spec=&law["huffmanInitialization"];
        let lengths=vec![0u8;spec["maxSymbols"].as_u64().unwrap()as usize];let stock=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<Vp8lHuffman<'_>>(),maximum_depth:1,..Default::default()};let mut wallet=AuthoringWallet::new(stock,1_000_000);
        let denied=wallet.run(stock,spec["birthWork"].as_u64().unwrap()-1,|effect|Vp8lHuffman::admit(&lengths,false,effect)).unwrap().unwrap();assert!(denied.output.unwrap().unwrap().is_none());assert_eq!(denied.performed,0);
        let birth=wallet.run(stock,spec["workBudget"].as_u64().unwrap(),|effect|Vp8lHuffman::admit(&lengths,false,effect)).unwrap().unwrap();assert_eq!(birth.performed,spec["birthWork"].as_u64().unwrap()as u128);let(mut table,_)=birth.output.unwrap().unwrap().unwrap();
        let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};let stopped=wallet.run(denied,64,|effect|table.advance(false,effect)).unwrap().unwrap();assert!(stopped.output.unwrap().unwrap().is_none());assert_eq!(table.core.index,0);assert_eq!(table.core.phase,4);
        let mut initialized=0usize;while table.core.phase==4{let before=table.core.index;let turn=wallet.run(stock,64,|effect|table.advance(false,effect)).unwrap().unwrap();assert!(turn.performed<=64);let step=turn.output.unwrap().unwrap().unwrap();assert_eq!(step.status,HuffmanBuildStatus::Progress);let written=if table.core.phase==4{table.core.index-before}else{lengths.len()-before};assert!(written>0&&written<=spec["maxSymbolsPerTurn"].as_u64().unwrap()as usize);initialized+=written;}assert_eq!(initialized,lengths.len());assert!(!table.ready());
    }
