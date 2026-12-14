    use super::*;
    use semio_framework_value::{retained_clone::AuthoringWallet,RetainedCloneGrant};
    #[test]
    fn rgba_publication_waits_for_paid_source_retirement(){
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️decoder.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap(){let source=row["rgba_row"].as_array().unwrap().iter().map(|pixel|{let mut p=[0u8;4];for (i,c) in p.iter_mut().enumerate(){*c=pixel[i].as_u64().unwrap() as u8;}p}).collect::<Vec<_>>();let expected=source.iter().flat_map(|p|p.iter().copied()).collect::<Vec<_>>();let released=source.capacity()*size_of::<[u8;4]>();
            let mut input=Some(source);let mut output=Some(Vec::with_capacity(expected.len()));let stock=RetainedCloneGrant{maximum_items:3,maximum_copy_bytes:1024,maximum_capacity_bytes:0,maximum_release_bytes:released,maximum_depth:1,..Default::default()};let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};let mut wallet=AuthoringWallet::new(stock,1000);
            assert!(wallet.run(denied,1,|effect|RgbaTransfer::admit(&mut input,&mut output,false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());assert!(input.is_some()&&output.is_some());
            let (mut owner,_)=wallet.run(stock,1,|effect|RgbaTransfer::admit(&mut input,&mut output,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();assert!(input.is_none()&&output.is_none());
            while !owner.copied(){let before=owner.copied_pixels();assert!(wallet.run(denied,5,|effect|owner.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());assert!(matches!(wallet.run(stock,5,|effect|owner.advance(true,effect)).unwrap().unwrap().output.unwrap(),Err(RgbaTransferError::Cancelled)));assert_eq!(owner.copied_pixels(),before);wallet.run(stock,5,|effect|owner.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();}
            assert!(matches!(wallet.run(stock,1,|effect|owner.take_result(false,effect)).unwrap().unwrap().output.unwrap(),Err(RgbaTransferError::NotReady)));let no_release=RetainedCloneGrant{maximum_release_bytes:0,..stock};assert!(wallet.run(no_release,1,|effect|owner.retire_source(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
            let receipt=wallet.run(stock,1,|effect|owner.retire_source(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();assert_eq!(receipt.released_bytes,released);let (result,_)=wallet.run(stock,1,|effect|owner.take_result(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();assert_eq!(result,expected);
        }
    }
