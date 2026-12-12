    use super::*;
    use semio_framework_value::native_encoding::{OriginalWorkAuthority,OriginalWorkRecipient,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalSourceTurnIdentity};
    struct Source<'a>{panic:bool,text:&'a str}
    impl FieldProjectionSource for Source<'_>{
        fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{if self.panic{panic!("fixture source callback")};match path{[0]=>Ok(V::Text(self.text)),_=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"unexpected test path"))}}
    }
    #[test]
    fn token_text_source_slot_marks_projection_and_release(){
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🔣️.json")).unwrap();let text=fixture["cases"].as_array().unwrap().iter().find(|case|case["name"]=="unicode").unwrap()["value"].as_str().unwrap();
        let source=Source{panic:false,text};let other=Source{panic:false,text};let mut slot=BorrowedTextSourceSlot::new(&source);
        let mut performed=false;assert!(slot.borrow_effect(&other,&[0],false,&mut performed).is_err());assert!(!performed);assert!(slot.is_empty());
        slot.borrow_effect(&source,&[0],false,&mut performed).unwrap();assert!(performed);assert_eq!(slot.view(),Some(text));
        performed=false;assert!(slot.borrow_effect(&source,&[0],false,&mut performed).is_err());assert!(!performed);
        assert!(slot.release_effect(&mut performed));assert!(performed);assert!(slot.is_empty());performed=false;assert!(slot.release_effect(&mut performed));assert!(!performed);
    }
    #[test]
    fn token_text_source_slot_marks_panicking_projection(){
        let source=Source{panic:true,text:"ignored"};let mut slot=BorrowedTextSourceSlot::new(&source);let mut performed=false;
        let outcome=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||slot.borrow_effect(&source,&[0],false,&mut performed)));
        assert!(outcome.is_err());assert!(performed);assert!(slot.is_empty());
    }
    struct FixtureLoan{remaining:u64,committed:u64,refuse_post:bool}
    struct LoanDriver;
    impl OriginalWorkRecipient for LoanDriver{
        type Context<'t,'s>=FixtureLoan where 's:'t;
        fn validate_context<'t,'s>(&self,_:&FixtureLoan)->Result<(),ValueError> where 's:'t{Ok(())}
        fn source_turn<'t,'s>(&self,_:&FixtureLoan)->Option<OriginalSourceTurnIdentity> where 's:'t{None}
        fn admits<'r,'t,'s>(&mut self,c:&mut FixtureLoan,quote:OriginalWorkQuote<'r>,_:u64,work:u64)->OriginalWorkQuoteComplete<'r> where 's:'t{quote.complete(Ok(c.remaining>=work))}
        fn settle_partial<'r,'t,'s>(&mut self,c:&mut FixtureLoan,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{let work=u64::try_from(check.delta()).unwrap_or(u64::MAX);let result=(||->Result<(),ValueError>{c.remaining=c.remaining.saturating_sub(work);c.committed+=work;if c.refuse_post{Err(ValueError::literal(ValueRefusalKind::WorkLimit,"fixture work post refusal"))}else{Ok(())}})();check.complete(result)}
        fn recover_partial<'r,'t,'s>(&mut self,_:&mut FixtureLoan,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{check.pending()}
    }
    fn with_work<R>(control:&mut NativeEncodeControl<'_>,issuer:&mut OriginalWorkAuthority<LoanDriver>,loan:&mut FixtureLoan,operation:impl FnOnce(&mut NativeEncodeControl<'_>)->Result<R,ValueError>)->Result<R,ValueError>{issuer.with_loan(loan,|work|control.with_work_recipient(work,operation))?}
    #[test]
    fn token_text_source_slot_runs_under_work_quote_fixture(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
        use semio_framework_io_control::NativeSnapshotEncodeWorkQuote;
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🔣️.json")).unwrap();let text=fixture["cases"].as_array().unwrap().iter().find(|case|case["name"]=="unicode").unwrap()["value"].as_str().unwrap();
        let source=Source{panic:false,text};let mut slot=BorrowedTextSourceSlot::new(&source);let mut callback=|_|true;let mut control=NativeEncodeControl::new(0,&mut callback);let mut loan=FixtureLoan{remaining:4,committed:0,refuse_post:false};
        with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
            let mut performed=false;let mut failure=None;
            let quote=NativeSnapshotEncodeWorkQuote::reserve(control).unwrap();
            let outcome=quote.run(&mut performed,&mut failure,&mut |mark|slot.borrow_effect(&source,&[0],false,mark));
            assert!(outcome.result.is_ok());assert_eq!(outcome.work,1);assert!(performed);assert!(failure.is_none());assert_eq!(slot.view(),Some(text));
            performed=false;
            let quote=NativeSnapshotEncodeWorkQuote::reserve(control).unwrap();
            let outcome=quote.run(&mut performed,&mut failure,&mut |mark|{slot.release_effect(mark);Ok(())});
            assert!(outcome.result.is_ok());assert_eq!(outcome.work,1);assert!(performed);assert!(slot.is_empty());Ok::<_,ValueError>(())
        }).unwrap();
        assert_eq!(control.actual_work(),2);
    }
    #[test]
    fn token_text_source_slot_work_quote_parks_unwind_refusal(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
        use semio_framework_io_control::NativeSnapshotEncodeWorkQuote;
        let source=Source{panic:true,text:"ignored"};let mut slot=BorrowedTextSourceSlot::new(&source);let mut callback=|_|true;let mut control=NativeEncodeControl::new(0,&mut callback);let mut loan=FixtureLoan{remaining:1,committed:0,refuse_post:true};let mut performed=false;let mut failure=None;
        let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
            let _=with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
                let quote=NativeSnapshotEncodeWorkQuote::reserve(control).unwrap();
                let _=quote.run(&mut performed,&mut failure,&mut |mark|slot.borrow_effect(&source,&[0],false,mark));Ok::<_,ValueError>(())
            });
        }));
        assert!(caught.is_err());assert!(performed);assert!(slot.is_empty());assert_eq!(control.actual_work(),1);
    }
