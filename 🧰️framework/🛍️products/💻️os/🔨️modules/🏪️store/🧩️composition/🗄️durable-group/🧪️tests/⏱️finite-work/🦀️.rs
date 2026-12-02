    use super::*;
    use semio_framework_value::native_decoding::{NativeDecodeControl,OriginalWorkAuthority,OriginalWorkRecipient,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete};
    struct BoundedWork;
    impl OriginalWorkRecipient for BoundedWork {
        type Context<'turn,'source> = u64 where 'source:'turn;
        fn validate_context<'turn,'source>(&self,_:&u64)->Result<(),semio_framework_value::ValueError> where 'source:'turn {Ok(())}
        fn source_turn<'turn,'source>(&self,_:&u64)->Option<semio_framework_value::native_decoding::OriginalSourceTurnIdentity> where 'source:'turn {None}
        fn admits<'reply,'turn,'source>(&mut self,limit:&mut u64,quote:OriginalWorkQuote<'reply>,observed:u64,additional:u64)->OriginalWorkQuoteComplete<'reply> where 'source:'turn {quote.complete(Ok(observed.checked_add(additional).is_some_and(|total|total<=*limit)))}
        fn settle_partial<'reply,'turn,'source>(&mut self,_:&mut u64,check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply> where 'source:'turn {check.complete(Ok(()))}
        fn recover_partial<'reply,'turn,'source>(&mut self,_:&mut u64,check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply> where 'source:'turn {check.complete(Ok(()))}
    }
    #[test]
    fn quoted_effect_refuses_below_its_exact_work_and_runs_when_admitted() {
        let grant=semio_os_store_one_item::ArtifactStoreOneItemGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:64};
        let mut admitted=|_|true;
        let mut native=NativeDecodeControl::new(4096,&mut admitted);
        let mut issuer=OriginalWorkAuthority::new(BoundedWork);
        let mut budget=2;
        let mut called=false;
        let denied=issuer.with_loan(&mut budget,|loan|native.with_work_recipient(loan,|native|quoted_effect_turn(native,grant,3,|_|{called=true;Ok(())}))).unwrap().unwrap();
        assert!(denied.is_none());
        assert!(!called);
        budget=4;
        let accepted=issuer.with_loan(&mut budget,|loan|native.with_work_recipient(loan,|native|quoted_effect_turn(native,grant,3,|effect|{assert!(effect.performed(3).map_err(DurableOwnedGroupDecisionError::Retirement)?);called=true;Ok(())}))).unwrap().unwrap();
        assert_eq!(accepted,Some(()));
        assert!(called);
    }
    #[test]
    fn controlled_owner_advances_with_a_finite_original_work_loan() {
        let grant=semio_os_store_one_item::ArtifactStoreOneItemGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:64};
        let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new("original owner".to_owned()).unwrap();
        let mut admitted=|_|true;
        let mut native=NativeDecodeControl::new(4096,&mut admitted);
        let mut issuer=OriginalWorkAuthority::new(BoundedWork);
        let mut denied=0;
        let blocked=issuer.with_loan(&mut denied,|loan|native.with_work_recipient(loan,|native|close_controlled_turn(native,grant,&mut owner))).unwrap().unwrap();
        assert_eq!(blocked,Default::default());
        assert!(!owner.terminal_is_empty());
        let mut budget=4096;
        let mut progress=false;
        for _ in 0..128 {
            let step=issuer.with_loan(&mut budget,|loan|native.with_work_recipient(loan,|native|close_controlled_turn(native,grant,&mut owner))).unwrap().unwrap();
            progress|=step!=Default::default();
            if owner.terminal_is_empty(){break;}
        }
        let actual=serde_json::json!({"progress":progress,"terminal":owner.terminal_is_empty()});
        let expected:serde_json::Value=serde_json::from_str(include_str!("../🔣️finite-controlled-work.json")).unwrap();
        assert_eq!(actual,expected);
    }
    #[test]
    fn factory_ticket_advances_with_its_selected_finite_work() {
        let grant=semio_os_store_one_item::ArtifactStoreOneItemGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:64};
        let mut owner:Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>=Some(Box::new(semio_framework_value::retirement::controlled::ControlledRetirement::new("original ticket".to_owned()).unwrap()));
        let mut admitted=|_|true;
        let mut native=NativeDecodeControl::new(4096,&mut admitted);
        let mut issuer=OriginalWorkAuthority::new(BoundedWork);
        let mut budget=4096;
        let mut progress=false;
        for _ in 0..128 {
            let step=issuer.with_loan(&mut budget,|loan|native.with_work_recipient(loan,|native|close_factory_turn(native,grant,&mut owner))).unwrap().unwrap();
            progress|=step.progress()!=Default::default();
            if owner.is_none(){break;}
        }
        let actual=serde_json::json!({"progress":progress,"terminal":owner.is_none()});
        let expected:serde_json::Value=serde_json::from_str(include_str!("../🔣️finite-controlled-work.json")).unwrap();
        assert_eq!(actual,expected);
    }

    #[test]
    fn decision_refusal_retires_original_diagnostic_backing_under_finite_work() {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        use semio_framework_value::retirement::RetireOwned;
        let cases = [
            DurableOwnedGroupDecisionError::InvalidFrontier,
            DurableOwnedGroupDecisionError::Codec(String::from("original codec diagnostic")),
            DurableOwnedGroupDecisionError::Retirement(ValueError::new(ValueRefusalKind::InvalidValue, String::from("original retained diagnostic"))),
        ];
        let mut observer = |_| true;
        let mut native = NativeDecodeControl::new(4096, &mut observer);
        let mut issuer = OriginalWorkAuthority::new(BoundedWork);
        let grant = semio_os_store_one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        for error in cases {
            let original_bytes = match &error {
                DurableOwnedGroupDecisionError::Codec(text) => text.capacity(),
                DurableOwnedGroupDecisionError::Retirement(error) => match &error.message { std::borrow::Cow::Owned(text) => text.capacity(), std::borrow::Cow::Borrowed(_) => 0 },
                _ => 0,
            };
            assert!(error.retirement_ready());
            let mut owner = semio_framework_value::retirement::controlled::ControlledRetirement::new(error).unwrap();
            let mut denied = 0;
            let blocked = issuer.with_loan(&mut denied, |loan| native.with_work_recipient(loan, |native| close_controlled_turn(native, grant, &mut owner))).unwrap().unwrap();
            assert_eq!(blocked, Default::default());
            assert!(!owner.terminal_is_empty());
            let mut capacity = 0usize;
            let mut released = 0usize;
            for _ in 0..128 {
                let mut budget = 4096;
                let step = issuer.with_loan(&mut budget, |loan| native.with_work_recipient(loan, |native| close_controlled_turn(native, grant, &mut owner))).unwrap().unwrap();
                capacity += step.retained_capacity_bytes;
                released += step.released_bytes;
                if owner.terminal_is_empty() { break; }
            }
            assert!(owner.terminal_is_empty());
            assert_eq!(released, original_bytes + capacity, "all original diagnostic and admitted retirement backing must be returned");
        }
    }
