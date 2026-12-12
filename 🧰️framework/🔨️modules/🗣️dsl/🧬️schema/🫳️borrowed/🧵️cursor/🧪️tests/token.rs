    use super::*;
    use semio_framework_value::native_encoding::{OriginalWorkAuthority,OriginalWorkRecipient,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalSourceTurnIdentity};
    struct Loan { remaining:u64, committed:u64 }
    struct LoanDriver;
    impl OriginalWorkRecipient for LoanDriver{
        type Context<'t,'s>=Loan where 's:'t;
        fn validate_context<'t,'s>(&self,_:&Loan)->Result<(),ValueError> where 's:'t{Ok(())}
        fn source_turn<'t,'s>(&self,_:&Loan)->Option<OriginalSourceTurnIdentity> where 's:'t{None}
        fn admits<'r,'t,'s>(&mut self,c:&mut Loan,quote:OriginalWorkQuote<'r>,_:u64,work:u64)->OriginalWorkQuoteComplete<'r> where 's:'t{quote.complete(Ok(c.remaining>=work))}
        fn settle_partial<'r,'t,'s>(&mut self,c:&mut Loan,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{let work=u64::try_from(check.delta()).unwrap_or(u64::MAX);let result=(||->Result<(),ValueError>{c.remaining=c.remaining.saturating_sub(work);c.committed+=work;Ok(())})();check.complete(result)}
        fn recover_partial<'r,'t,'s>(&mut self,_:&mut Loan,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{check.pending()}
    }
    fn with_work<R>(control:&mut NativeEncodeControl<'_>,issuer:&mut OriginalWorkAuthority<LoanDriver>,loan:&mut Loan,operation:impl FnOnce(&mut NativeEncodeControl<'_>)->Result<R,ValueError>)->Result<R,ValueError>{issuer.with_loan(loan,|work|control.with_work_recipient(work,operation))?}
    #[test]
    fn token_corpus_emits_one_byte_and_denial_preserves_frontier(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);let mut denied_issuer=OriginalWorkAuthority::new(LoanDriver);
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🔣️.json")).unwrap();
        for input in fixture["invalidSurrogateJson"].as_array().unwrap(){assert!(serde_json::from_str::<String>(input.as_str().unwrap()).is_err())}
        for case in fixture["cases"].as_array().unwrap() {
            let text=case["value"].as_str().unwrap();
            let expected=case["document"].as_str().unwrap().strip_prefix("name=").unwrap().strip_suffix('\n').unwrap();
            let mut cursor=BorrowedTextToken::new(false);let mut accepted=|_|true;
            let mut control=NativeEncodeControl::new(0,&mut accepted);
            let mut denied=Loan{remaining:0,committed:0};let mut byte=[0u8;1];
            with_work(&mut control,&mut denied_issuer,&mut denied,|control|{
                let progress=cursor.advance(text,&mut byte,control).map_err(|failure|failure.reason)?;
                assert_eq!(progress.written_bytes,0);assert_eq!(cursor.emitted_bytes(),0);Ok::<_,ValueError>(())
            }).unwrap();
            assert_eq!(denied.committed,0);
            let mut loan=Loan{remaining:10000,committed:0};let mut result=Vec::new();
            with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
                for _ in 0..10000 {
                    let progress=cursor.advance(text,&mut byte,control).map_err(|failure|failure.reason)?;
                    result.extend_from_slice(&byte[..progress.written_bytes]);
                    if !result.is_empty(){break}
                }
                assert_eq!(result.len(),1);Ok::<_,ValueError>(())
            }).unwrap();
            let before=cursor.emitted_bytes();byte[0]=0xaa;
            with_work(&mut control,&mut denied_issuer,&mut denied,|control|{
                let progress=cursor.advance(text,&mut byte,control).map_err(|failure|failure.reason)?;
                assert_eq!(progress.written_bytes,0);assert_eq!(cursor.emitted_bytes(),before);assert_eq!(byte[0],0xaa);Ok::<_,ValueError>(())
            }).unwrap();
            with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
                for _ in 0..10000 {
                    let progress=cursor.advance(text,&mut byte,control).map_err(|failure|failure.reason)?;
                    result.extend_from_slice(&byte[..progress.written_bytes]);
                    if progress.complete {break}
                }
                assert!(cursor.is_complete());assert_eq!(result,expected.as_bytes());Ok::<_,ValueError>(())
            }).unwrap();
            with_work(&mut control,&mut denied_issuer,&mut denied,|control|{
                assert!(!cursor.close(control)?);assert!(!cursor.terminal_is_empty());Ok::<_,ValueError>(())
            }).unwrap();
            with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
                assert!(cursor.close(control)?);assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
            }).unwrap();
            assert!(control.actual_work()>result.len() as u128);
        }
    }
    #[test]
    fn token_cancellation_preserves_prefix_and_resumes(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
        let enabled=std::cell::Cell::new(true);let mut accept=|_|enabled.get();
        let mut control=NativeEncodeControl::new(0,&mut accept);
        let mut loan=Loan{remaining:1000,committed:0};
        let mut cursor=BorrowedTextToken::new(false);let text="é😀";let mut output=Vec::new();let mut byte=[0u8;1];
        with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
            for _ in 0..10000 {
                let turn=cursor.advance(text,&mut byte,control).map_err(|failure|failure.reason)?;
                output.extend_from_slice(&byte[..turn.written_bytes]);
                if !output.is_empty(){break}
            }
            assert_eq!(output.len(),1);
            let before=control.actual_work();enabled.set(false);
            let failure=cursor.advance(text,&mut byte,control).unwrap_err();
            assert_eq!(failure.reason.kind,ValueRefusalKind::Canceled);
            assert_eq!(failure.written_bytes,0);assert_eq!(cursor.emitted_bytes(),1);assert_eq!(control.actual_work(),before);
            enabled.set(true);
            for _ in 0..10000{
                if cursor.is_complete(){break}
                let turn=cursor.advance(text,&mut byte,control).map_err(|failure|failure.reason)?;
                output.extend_from_slice(&byte[..turn.written_bytes]);
            }
            assert!(cursor.is_complete());
            assert_eq!(output,"\"é😀\"".as_bytes());assert!(cursor.close(control)?);Ok::<_,ValueError>(())
        }).unwrap();
    }

    #[test]
    fn token_effect_marks_exact_output_for_caller_quote(){
        let text="a\n😀";let mut cursor=BorrowedTextToken::new(false);let mut output=Vec::new();let mut byte=[0u8;1];let mut denied_once=false;
        for _ in 0..10000{
            let demand=cursor.next_output_byte_demand();let mut performed=false;let mut receipt=RetainedCloneProgress::default();
            if demand==1&&!denied_once{let before=cursor.emitted_bytes();let turn=cursor.advance_effect(text,&mut[],&mut performed,&mut receipt).unwrap();assert_eq!(turn.written_bytes,0);assert!(!performed);assert_eq!(receipt,RetainedCloneProgress::default());assert_eq!(cursor.emitted_bytes(),before);denied_once=true;}
            let progress=cursor.advance_effect(text,&mut byte,&mut performed,&mut receipt).unwrap();
            assert!(performed);assert_eq!(receipt.copied_items,0);assert_eq!(receipt.copied_bytes,demand);assert_eq!(progress.written_bytes,demand);
            output.extend_from_slice(&byte[..progress.written_bytes]);if progress.complete{break}
        }
        assert!(cursor.is_complete());assert_eq!(output,"\"a\\n😀\"".as_bytes());
        let mut performed=false;let mut receipt=RetainedCloneProgress::default();assert!(cursor.close_effect(&mut performed,&mut receipt).unwrap());assert!(performed);assert_eq!(receipt.copied_items,0);assert_eq!(receipt.copied_bytes,0);assert!(cursor.terminal_is_empty());
    }

 struct PoisonLoan{poisoned:std::cell::Cell<bool>}
 struct PoisonDriver;
 impl OriginalWorkRecipient for PoisonDriver{
  type Context<'t,'s>=PoisonLoan where 's:'t;
  fn validate_context<'t,'s>(&self,c:&PoisonLoan)->Result<(),ValueError> where 's:'t{if c.poisoned.replace(false){Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"original work settlement refusal"))}else{Ok(())}}
  fn source_turn<'t,'s>(&self,_:&PoisonLoan)->Option<OriginalSourceTurnIdentity> where 's:'t{None}
  fn admits<'r,'t,'s>(&mut self,c:&mut PoisonLoan,quote:OriginalWorkQuote<'r>,_:u64,_:u64)->OriginalWorkQuoteComplete<'r> where 's:'t{c.poisoned.set(true);quote.complete(Ok(true))}
  fn settle_partial<'r,'t,'s>(&mut self,_:&mut PoisonLoan,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{check.complete(Ok(()))}
  fn recover_partial<'r,'t,'s>(&mut self,_:&mut PoisonLoan,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{check.pending()}
 }
 fn with_poison<R>(control:&mut NativeEncodeControl<'_>,issuer:&mut OriginalWorkAuthority<PoisonDriver>,loan:&mut PoisonLoan,operation:impl FnOnce(&mut NativeEncodeControl<'_>)->Result<R,ValueError>)->Result<R,ValueError>{issuer.with_loan(loan,|work|control.with_work_recipient(work,operation))?}
    #[test]
    fn token_maps_refused_settlement_into_reason(){let mut loan_issuer=OriginalWorkAuthority::new(PoisonDriver);
        let mut cursor=BorrowedTextToken::new(false);let mut accepted=|_|true;let mut control=NativeEncodeControl::new(0,&mut accepted);let mut loan=PoisonLoan{poisoned:std::cell::Cell::new(false)};let mut byte=[0u8;1];
        with_poison(&mut control,&mut loan_issuer,&mut loan,|control|{
            let failure=cursor.advance("x",&mut byte,control).unwrap_err();
            assert_eq!(failure.reason.kind,ValueRefusalKind::OwnershipLimit);assert!(failure.settlement.is_none());assert!(!control.has_live_work());Ok::<_,ValueError>(())
        }).unwrap();
    }
