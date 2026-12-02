    use super::*;
    use semio_framework_value::native_decoding::{NativeDecodeControl,OriginalWorkAuthority,OriginalWorkRecipient,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalSourceTurnIdentity};
    struct BoundedWork;
    impl OriginalWorkRecipient for BoundedWork{
        type Context<'turn,'source>=u64 where 'source:'turn;
        fn validate_context<'turn,'source>(&self,_:&u64)->Result<(),semio_framework_value::ValueError> where 'source:'turn{Ok(())}
        fn source_turn<'turn,'source>(&self,_:&u64)->Option<OriginalSourceTurnIdentity> where 'source:'turn{None}
        fn admits<'reply,'turn,'source>(&mut self,limit:&mut u64,quote:OriginalWorkQuote<'reply>,observed:u64,additional:u64)->OriginalWorkQuoteComplete<'reply> where 'source:'turn{quote.complete(Ok(observed.checked_add(additional).is_some_and(|total|total<=*limit)))}
        fn settle_partial<'reply,'turn,'source>(&mut self,_:&mut u64,check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply> where 'source:'turn{check.complete(Ok(()))}
        fn recover_partial<'reply,'turn,'source>(&mut self,_:&mut u64,check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply> where 'source:'turn{check.complete(Ok(()))}
    }
    #[test]
    fn admission_keeps_original_on_denial_and_posts_exact_receipt(){
        let grant=semio_os_store_one_item::ArtifactStoreOneItemGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:64,maximum_release_bytes:64,maximum_depth:8};
        let mut observer=|_|true;let mut native=NativeDecodeControl::new(64,&mut observer);let mut authority=OriginalWorkAuthority::new(BoundedWork);
        let mut pending=None;let mut original=Some(37u8);let mut output=None;let receipt=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:2,..Default::default()};
        let mut denied=1;let blocked=authority.with_loan(&mut denied,|loan|native.with_work_recipient(loan,|native|admission_effect(native,grant,&mut pending,|effect|{assert!(effect.performed(1).map_err(DurableOwnedGroupDecisionError::Retirement)?);output=original.take();Ok(Some(receipt))}))).unwrap().unwrap();
        assert_eq!(blocked,None);assert_eq!(original,Some(37));assert_eq!(output,None);assert_eq!(pending,None);
        let mut funded=2;let accepted=authority.with_loan(&mut funded,|loan|native.with_work_recipient(loan,|native|admission_effect(native,grant,&mut pending,|effect|{assert!(effect.performed(1).map_err(DurableOwnedGroupDecisionError::Retirement)?);output=original.take();Ok(Some(receipt))}))).unwrap().unwrap();
        assert_eq!(accepted,Some(receipt));assert_eq!(original,None);assert_eq!(output,Some(37));assert_eq!(pending,None);
    }
    #[test]
    fn published_member_preserves_all_physical_axes(){
        let receipt=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:13,retained_capacity_bytes:17,released_bytes:19};
        let step=semio_os_store_one_item::ArtifactStoreOneItemAdvance::Published(semio_os_store_one_item::LaneItemReceipt{generation_before:4,generation_after:5},receipt);
        assert_eq!(preparation_receipt(step),Some(receipt));
        assert_eq!(preparation_receipt(semio_os_store_one_item::ArtifactStoreOneItemAdvance::Blocked),None);
    }
