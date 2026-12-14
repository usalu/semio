    use super::*;
    use semio_framework_value::{retained_clone::AuthoringWallet,RetainedCloneGrant};

    #[test]
    fn admission_refuses_unfunded_canceled_or_unbound_ranges() {
        let source=[0u8];let stock=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<TransformTagCursor<'_>>(),maximum_depth:1,..Default::default()};
        let mut wallet=AuthoringWallet::new(stock,100);
        let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};
        assert!(wallet.run(denied,1,|effect|TransformTagCursor::admit(&source,0,8,0,false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert!(matches!(wallet.run(stock,1,|effect|TransformTagCursor::admit(&source,0,8,0,true,effect)).unwrap().unwrap().output.unwrap(),Err(TransformTagError::Cancelled)));
        assert!(matches!(wallet.run(stock,1,|effect|TransformTagCursor::admit(&source,0,9,0,false,effect)).unwrap().unwrap().output.unwrap(),Err(TransformTagError::Bounds)));
        assert!(matches!(wallet.run(stock,1,|effect|TransformTagCursor::admit(&source,0,8,16,false,effect)).unwrap().unwrap().output.unwrap(),Err(TransformTagError::Bounds)));
    }

    #[test]
    fn neutral_tags_obey_paid_frontiers_and_refusals() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️transform-tags.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let hex=row["hex"].as_str().unwrap();
            let source=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();
            let start=row["start"].as_u64().unwrap() as usize;let end=row["end"].as_u64().unwrap() as usize;let seen=row["seen"].as_u64().unwrap() as u8;
            let stock=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<TransformTagCursor<'_>>(),maximum_depth:1,..Default::default()};
            let mut wallet=AuthoringWallet::new(stock,1000);
            let turn=wallet.run(stock,1,|effect|TransformTagCursor::admit(&source,start,end,seen,false,effect)).unwrap().unwrap();
            let (mut cursor,_)=turn.output.unwrap().unwrap().unwrap();
            while cursor.outcome().is_none(){
                let before=cursor.position_bits();let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};
                assert!(wallet.run(denied,2,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
                assert!(wallet.run(stock,1,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
                assert!(matches!(wallet.run(stock,2,|effect|cursor.advance(true,effect)).unwrap().unwrap().output.unwrap(),Err(TransformTagError::Cancelled)));
                assert_eq!(cursor.position_bits(),before);
                let turn=wallet.run(stock,2,|effect|cursor.advance(false,effect)).unwrap().unwrap();assert_eq!(turn.performed,2);
                turn.output.unwrap().unwrap().unwrap();
            }
            assert_eq!(cursor.position_bits(),row["next"].as_u64().unwrap() as usize,"{}",row["name"]);
            let name=match cursor.outcome().unwrap(){
                Err(TransformTagError::Truncated)=>"truncated",Err(TransformTagError::Duplicate)=>"duplicate",
                Ok(TransformTag::End{next_bit,seen})=>{assert_eq!(next_bit,cursor.position_bits());assert_eq!(u64::from(seen),row["seen"].as_u64().unwrap());"end"},
                Ok(TransformTag::Transform{kind,seen,next_bit})=>{
                    assert_eq!(next_bit,cursor.position_bits());
                    assert_eq!(u64::from(seen),row["mask"].as_u64().unwrap());
                    match kind{TransformKind::Predictor=>"predictor",TransformKind::Color=>"color",TransformKind::SubtractGreen=>"subtract-green",TransformKind::Index=>"index"}
                },other=>panic!("unexpected tag: {other:?}"),
            };
            assert_eq!(name,row["result"].as_str().unwrap(),"{}",row["name"]);
            assert!(wallet.run(stock,2,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        }
    }
