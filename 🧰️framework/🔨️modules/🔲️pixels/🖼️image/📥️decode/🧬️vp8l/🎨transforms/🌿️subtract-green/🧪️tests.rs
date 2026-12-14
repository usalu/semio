    use super::*;
    use semio_framework_value::{retained_clone::AuthoringWallet,RetainedCloneGrant};

    #[test]
    fn independently_decoded_pixels_and_custody_refusals() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️subtract-green.json")).unwrap();
        for case in fixture["valid"].as_array().unwrap() {
            let mut raw=[0u8;4];for (i,channel) in raw.iter_mut().enumerate(){*channel=case["encoded_rgba"][i].as_u64().unwrap() as u8;}
            let stock=RetainedCloneGrant{maximum_items:2,maximum_copy_bytes:128,maximum_depth:1,..Default::default()};
            let mut wallet=AuthoringWallet::new(stock,100);let mut input=Some(raw);
            let denied=RetainedCloneGrant{maximum_items:1,..stock};
            assert!(wallet.run(denied,1,|effect|SubtractGreenCursor::admit(&mut input,false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert!(matches!(wallet.run(stock,1,|effect|SubtractGreenCursor::admit(&mut input,true,effect)).unwrap().unwrap().output.unwrap(),Err(SubtractGreenError::Cancelled)));
            assert_eq!(input,Some(raw));
            let turn=wallet.run(stock,1,|effect|SubtractGreenCursor::admit(&mut input,false,effect)).unwrap().unwrap();
            let (mut cursor,_)=turn.output.unwrap().unwrap().unwrap();assert_eq!(input,None);
            let mut output=None;
            assert!(matches!(wallet.run(stock,1,|effect|cursor.take(&mut output,false,effect)).unwrap().unwrap().output.unwrap(),Err(SubtractGreenError::NotReady)));
            assert!(wallet.run(stock,3,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            assert!(matches!(wallet.run(stock,4,|effect|cursor.advance(true,effect)).unwrap().unwrap().output.unwrap(),Err(SubtractGreenError::Cancelled)));
            assert!(!cursor.ready());
            let turn=wallet.run(stock,4,|effect|cursor.advance(false,effect)).unwrap().unwrap();assert_eq!(turn.performed,4);assert!(cursor.ready());
            assert!(wallet.run(stock,4,|effect|cursor.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            output=Some([0;4]);assert!(matches!(wallet.run(stock,1,|effect|cursor.take(&mut output,false,effect)).unwrap().unwrap().output.unwrap(),Err(SubtractGreenError::DestinationOccupied)));
            output=None;assert!(wallet.run(denied,1,|effect|cursor.take(&mut output,false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());assert!(cursor.ready());
            let progress=wallet.run(stock,1,|effect|cursor.take(&mut output,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();assert_eq!(progress.copied_items,2);
            for (i,channel) in output.unwrap().iter().enumerate(){assert_eq!(u64::from(*channel),case["rgba"][i].as_u64().unwrap());}
            assert!(!cursor.ready());
        }
    }
