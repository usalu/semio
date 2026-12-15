    use super::*;
    use semio_framework_pixels_vp8l_huffman::dispatch::{PrefixDispatch,PrefixDispatchCursor,DispatchError,PrefixKind};
    use semio_framework_value::{retained_clone::AuthoringWallet,RetainedCloneGrant};
    use semio_framework_pixels_vp8l_huffman::{Vp8lHuffman,HuffmanBuildStatus,normal::{NormalPreludeCursor,roster::NormalRosterCursor},simple::{SimpleCodeCursor,SimpleRosterWriter}};
    fn select(source:&[u8],start:usize,end:usize,stock:RetainedCloneGrant,wallet:&mut AuthoringWallet)->Result<PrefixDispatch,DispatchError>{
        let(mut cursor,_)=wallet.run(stock,1,|effect|PrefixDispatchCursor::admit(source,start,end,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};assert!(wallet.run(denied,2,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(wallet.run(stock,1,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());assert!(matches!(wallet.run(stock,2,|effect|cursor.advance(true,effect)).unwrap().unwrap().output.unwrap(),Err(DispatchError::Cancelled)));assert_eq!(cursor.position_bits(),start);
        wallet.run(stock,2,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap().outcome
    }
    #[test]
    fn discriminator_paid_cases(){let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🔣️huffman-dispatch.json")).unwrap();let stock=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1024,maximum_depth:1,..Default::default()};let mut wallet=AuthoringWallet::new(stock,1000);for row in fixture["cases"].as_array().unwrap(){let source=[u8::from_str_radix(row["hex"].as_str().unwrap(),16).unwrap()];let result=select(&source,row["start"].as_u64().unwrap() as usize,row["end"].as_u64().unwrap() as usize,stock,&mut wallet);match result{Ok(x)=>{assert_eq!(x.next_bit as u64,row["next"].as_u64().unwrap());assert_eq!(if x.kind==PrefixKind::Simple{"simple"}else{"normal"},row["kind"].as_str().unwrap());},Err(e)=>{assert_eq!(e,DispatchError::Truncated);assert_eq!(row["kind"].as_str(),Some("truncated"));}}}}
    #[test]
    fn sharp_five_descriptions_follow_actual_frontiers(){
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🔣️huffman-dispatch.json")).unwrap();let row=&fixture["sharp"];let hex=row["payload_hex"].as_str().unwrap();let source=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();
        let bytes=size_of::<Vp8lHuffman<'_>>();let stock=RetainedCloneGrant{maximum_items:3,maximum_copy_bytes:bytes+256,maximum_depth:1,..Default::default()};let mut wallet=AuthoringWallet::new(stock,(bytes*10+100000) as u128);let end=row["end"].as_u64().unwrap() as usize;
        let choice=select(&source,46,end,stock,&mut wallet).unwrap();assert_eq!(choice.kind,PrefixKind::Normal);assert_eq!(choice.next_bit,47);
        let (mut prelude,_)=wallet.run(stock,size_of::<NormalPreludeCursor<'_>>() as u64,|effect|NormalPreludeCursor::admit(&source,choice.next_bit,end,280,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        while prelude.outcome().is_none(){wallet.run(stock,2,|effect|prelude.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();}let header=prelude.outcome().unwrap().unwrap();assert_eq!((header.end_bit,header.max_symbol),(69,4));
        let(mut meta,_)=wallet.run(stock,bytes as u64,|effect|Vp8lHuffman::admit(prelude.meta_lengths().unwrap(),false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();while !meta.ready(){let step=wallet.run(stock,2,|effect|meta.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();assert!(!matches!(step.status,HuffmanBuildStatus::Invalid(_)));}
        let mut green=[0xffu8;280];let(mut roster,_)=wallet.run(stock,1,|effect|NormalRosterCursor::admit(&source,header.end_bit,end,&meta,&mut green,header.max_symbol as usize,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();while roster.outcome().is_none(){wallet.run(stock,4,|effect|roster.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();}let summary=roster.outcome().unwrap().unwrap();assert_eq!((summary.end_bit,summary.written,summary.tokens),(87,261,4));drop(roster);assert_eq!(green.iter().enumerate().filter_map(|(i,x)|(*x!=0).then_some(i)).collect::<Vec<_>>(),vec![138,260]);
        let(mut tree,_)=wallet.run(stock,bytes as u64,|effect|Vp8lHuffman::admit(&green,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();while !tree.ready(){let step=wallet.run(stock,2,|effect|tree.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();assert!(!matches!(step.status,HuffmanBuildStatus::Invalid(_)));}
        let mut next = summary.end_bit;
        let mut channels = [vec![0xff; 256], vec![0xff; 256], vec![0xff; 256], vec![0xff; 40]];
        for (expected, lengths) in row["simple"].as_array().unwrap().iter().zip(&mut channels) {
            assert_eq!(next as u64, expected["start"].as_u64().unwrap());
            let choice = select(&source, next, end, stock, &mut wallet).unwrap();
            assert_eq!(choice.kind, PrefixKind::Simple);
            let (mut cursor, _) = wallet.run(stock, 1, |effect| SimpleCodeCursor::admit(&source, choice.next_bit, end, lengths.len() as u16, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            while cursor.outcome().is_none() {
                wallet.run(stock, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            }
            let code = cursor.outcome().unwrap().unwrap();
            assert_eq!(u64::from(code.first), expected["symbol"].as_u64().unwrap());
            assert_eq!(code.second, None);
            next = cursor.position_bits();
            assert_eq!(next as u64, expected["end"].as_u64().unwrap());
            let (mut writer, _) = wallet.run(stock, 1, |effect| SimpleRosterWriter::admit(lengths, code, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            while !writer.complete() {
                wallet.run(stock, 2, |effect| writer.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            }
        }
        let [red, blue, alpha, distance] = channels.each_ref().map(|lengths| {
            let (mut table, _) = wallet.run(stock, bytes as u64, |effect| Vp8lHuffman::admit(lengths, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            while !table.ready() {
                let step = wallet.run(stock, 2, |effect| table.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
                assert!(!matches!(step.status, HuffmanBuildStatus::Invalid(_)));
            }
            table
        });
        let pixels_fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️output.json")).unwrap();
        let pixels_fixture = &pixels_fixture["subtract_green_overlap"];
        assert_eq!(row["payload_hex"], pixels_fixture["payload_hex"]);
        assert_eq!(next as u64, pixels_fixture["source_start_bit"].as_u64().unwrap());
        use output::Vp8lOutputStore;
        let features = LiteralFeatures { transforms: false, cache_bits: 0, meta_groups: 1 };
        let (mut literal, _) = wallet.run(stock, 1, |effect| Vp8lLiteralCursor::admit(&source, next, end, [&tree, &red, &blue, &alpha, &distance], 6, 1, 6, features, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let mut pixels = [[0xee; 4]; 6];
        let (mut output, _) = wallet.run(stock, 1, |effect| Vp8lOutputStore::admit(&mut literal, &mut pixels, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        for _ in 0..128 {
            if output.complete() { break; }
            let step = wallet.run(stock, 5, |effect| output.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            assert_eq!(step.failure, None);
        }
        assert!(output.complete());
        assert_eq!(output.position_bits() as u64, pixels_fixture["source_end_bit"].as_u64().unwrap());
        wallet.run(stock, 1, |effect| output.begin_subtract_green(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        for _ in 0..6 {
            wallet.run(stock, 4, |effect| output.advance_subtract_green(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        }
        assert!(output.complete());
        drop(output);
        assert_eq!(serde_json::json!(pixels), pixels_fixture["rgba_row"]);
    }
