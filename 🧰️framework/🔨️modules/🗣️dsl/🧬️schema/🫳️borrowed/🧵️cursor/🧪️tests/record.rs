 use super::*;
 use semio_framework_value::native_encoding::{OriginalWorkAuthority,OriginalWorkRecipient,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalSourceTurnIdentity};
 struct Loan(u64);
    struct LoanDriver;
    impl OriginalWorkRecipient for LoanDriver{
        type Context<'t,'s>=Loan where 's:'t;
        fn validate_context<'t,'s>(&self,_:&Loan)->Result<(),ValueError> where 's:'t{Ok(())}
        fn source_turn<'t,'s>(&self,_:&Loan)->Option<OriginalSourceTurnIdentity> where 's:'t{None}
        fn admits<'r,'t,'s>(&mut self,c:&mut Loan,quote:OriginalWorkQuote<'r>,_:u64,work:u64)->OriginalWorkQuoteComplete<'r> where 's:'t{quote.complete(Ok(c.0>=work))}
        fn settle_partial<'r,'t,'s>(&mut self,c:&mut Loan,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{let work=u64::try_from(check.delta()).unwrap_or(u64::MAX);let result=(||->Result<(),ValueError>{c.0=c.0.saturating_sub(work);Ok(())})();check.complete(result)}
        fn recover_partial<'r,'t,'s>(&mut self,_:&mut Loan,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{check.pending()}
    }
    fn with_work<R>(control:&mut NativeEncodeControl<'_>,issuer:&mut OriginalWorkAuthority<LoanDriver>,loan:&mut Loan,operation:impl FnOnce(&mut NativeEncodeControl<'_>)->Result<R,ValueError>)->Result<R,ValueError>{issuer.with_loan(loan,|work|control.with_work_recipient(work,operation))?}
 struct Source<'a>(&'a str);
 impl FieldProjectionSource for Source<'_>{
  fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{match path{[]=>Ok(V::Record(&[0])),[0]=>Ok(V::Text(self.0)),_=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"unexpected test path"))}}
 }
 #[test]
 fn scalar_record_corpus_emits_one_byte_and_retains_denied_frontier(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);let mut denied_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec;
  const FIELDS:&[BorrowedFieldSpec]=&[BorrowedFieldSpec::new(0,"name",H::Text)];
  let spec=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🔣️.json")).unwrap();
  for case in fixture["cases"].as_array().unwrap(){
   let source=Source(case["value"].as_str().unwrap());let expected=case["document"].as_str().unwrap().as_bytes();
   let mut cursor=BorrowedScalarRecordCursor::default();let mut callback=|_|true;let mut control=NativeEncodeControl::new(0,&mut callback);
   let mut byte=[0u8;1];let mut result=Vec::new();let mut loan=Loan(10000);
   with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
    for _ in 0..10000{let demand=cursor.next_output_byte_demand();let step=cursor.advance(&source,spec,&mut byte,control).map_err(|failure|failure.reason)?;assert_eq!(step.written_bytes,demand);result.extend_from_slice(&byte[..step.written_bytes]);if !result.is_empty(){break}}assert!(!result.is_empty());
    Ok::<_,ValueError>(())
   }).unwrap();
   let before=cursor.emitted_bytes();byte[0]=0xaa;
   let replacement=Source(source.0);
   with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
    let work=control.actual_work();let failure=cursor.advance(&replacement,spec,&mut byte,control).unwrap_err();
    assert_eq!(failure.reason.kind,ValueRefusalKind::InvalidValue);assert_eq!(failure.written_bytes,0);assert_eq!(cursor.emitted_bytes(),before);assert_eq!(control.actual_work(),work);Ok::<_,ValueError>(())
   }).unwrap();
   let mut denied=Loan(0);
   with_work(&mut control,&mut denied_issuer,&mut denied,|control|{
    let step=cursor.advance(&source,spec,&mut byte,control).map_err(|failure|failure.reason)?;
    assert_eq!(step.written_bytes,0);assert_eq!(cursor.emitted_bytes(),before);assert_eq!(byte[0],0xaa);
    assert!(!cursor.close(control)?);assert!(!cursor.terminal_is_empty());assert_eq!(cursor.emitted_bytes(),before);Ok::<_,ValueError>(())
   }).unwrap();
   with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
    for _ in 0..10000{let demand=cursor.next_output_byte_demand();let step=cursor.advance(&source,spec,&mut byte,control).map_err(|failure|failure.reason)?;assert_eq!(step.written_bytes,demand);result.extend_from_slice(&byte[..step.written_bytes]);if step.complete{break}}
    assert!(cursor.is_complete());assert_eq!(result,expected);
    for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());
    assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
   }).unwrap();
  }
 }
 struct OrderedSource;
 impl FieldProjectionSource for OrderedSource{
  fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{match path{[]=>Ok(V::Record(&[0,1,2,3,4])),[0]=>Ok(V::Int(9)),[1]=>Ok(V::Text("a b")),[2]=>Ok(V::Int(7)),[3]=>Ok(V::Absent),[4]=>Ok(V::Bool(true)),_=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"unexpected test path"))}}
 }
 #[test]
 fn scalar_record_positional_and_named_order_matches_corpus(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[
   F{position:Some(2),..F::new(0,"late",H::Int)},F::new(1,"label",H::Text),
   F{position:Some(0),..F::new(2,"first",H::Int)},F{position:Some(1),optional:true,..F::new(3,"missing",H::Int)},
   F::new(4,"active",H::Bool),
  ];
  let spec=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🔢️scalar-record.json")).unwrap();
  let oracle=std::process::Command::new("bun").args(["-e",r#"import{Database}from"bun:sqlite";const db=new Database(":memory:");const result=db.query("SELECT printf('%d _ %d label=\"%s\" active=%s',7,9,'a b','true') AS document").get();process.stdout.write(result.document+"\n");db.close();"#]).output().unwrap();
  assert!(oracle.status.success(),"{}",String::from_utf8_lossy(&oracle.stderr));assert_eq!(oracle.stdout,fixture["document"].as_str().unwrap().as_bytes());
  let owned_spec=RecordSpec::new(None,RecordLayout::Inline,vec![
   FieldSpec::new(0,"late",Shape::Int).positional(2),FieldSpec::new(1,"label",Shape::Text),
   FieldSpec::new(2,"first",Shape::Int).positional(0),FieldSpec::new(3,"missing",Shape::Int).positional(1).optional(),
   FieldSpec::new(4,"active",Shape::Bool),
  ]);
  let mut owned=RecordValue::default();owned.fields.insert(0,FieldValue::Int(9));owned.fields.insert(1,FieldValue::Text("a b".into()));owned.fields.insert(2,FieldValue::Int(7));owned.fields.insert(4,FieldValue::Bool(true));
  assert_eq!(crate::print(&owned,&owned_spec,JoinMode::Document),fixture["document"].as_str().unwrap());
  let source=OrderedSource;let mut cursor=BorrowedScalarRecordCursor::default();let mut accept=|_|true;let mut control=NativeEncodeControl::new(0,&mut accept);let mut loan=Loan(10000);let mut output=Vec::new();let mut byte=[0u8;1];
  with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
   for _ in 0..10000{let turn=cursor.advance(&source,spec,&mut byte,control).map_err(|failure|failure.reason)?;output.extend_from_slice(&byte[..turn.written_bytes]);if turn.complete{break}}
   assert!(cursor.is_complete());assert_eq!(output,fixture["document"].as_str().unwrap().as_bytes());for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
  }).unwrap();
 }

 struct CountingSource(std::cell::Cell<usize>);
 impl FieldProjectionSource for CountingSource{
  fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{self.0.set(self.0.get()+1);match path{[]=>Ok(V::Record(&[0])),[0]=>Ok(V::Text("name")),_=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"unexpected test path"))}}
 }
 #[test]
 fn scalar_record_zero_work_does_not_project_source(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"name",H::Text)];
  let spec=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};let source=CountingSource(std::cell::Cell::new(0));
  let mut cursor=BorrowedScalarRecordCursor::default();let mut accept=|_|true;let mut control=NativeEncodeControl::new(0,&mut accept);let mut loan=Loan(0);let mut byte=[0u8;1];
  with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
   let step=cursor.advance(&source,spec,&mut byte,control).map_err(|failure|failure.reason)?;
   assert_eq!(step.written_bytes,0);assert_eq!(source.0.get(),0);assert_eq!(control.actual_work(),0);Ok::<_,ValueError>(())
  }).unwrap();
 }

 #[test]
 fn scalar_record_cancellation_retains_prefix_and_resumes(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"name",H::Text)];
  let spec=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};let source=Source("é😀");
  let enabled=std::cell::Cell::new(true);let mut callback=|_|enabled.get();let mut control=NativeEncodeControl::new(0,&mut callback);
  let mut cursor=BorrowedScalarRecordCursor::default();let mut loan=Loan(10000);let mut result=Vec::new();let mut byte=[0u8;1];
  with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
   for _ in 0..10000{let turn=cursor.advance(&source,spec,&mut byte,control).map_err(|failure|failure.reason)?;result.extend_from_slice(&byte[..turn.written_bytes]);if result.len()>=6{break}}assert_eq!(result.len(),6);
   let before=control.actual_work();let emitted=cursor.emitted_bytes();enabled.set(false);
   let failure=cursor.advance(&source,spec,&mut byte,control).unwrap_err();
   assert_eq!(failure.reason.kind,ValueRefusalKind::Canceled);assert_eq!(failure.written_bytes,0);assert_eq!(cursor.emitted_bytes(),emitted);assert_eq!(control.actual_work(),before);
   enabled.set(true);
   for _ in 0..10000{let turn=cursor.advance(&source,spec,&mut byte,control).map_err(|failure|failure.reason)?;result.extend_from_slice(&byte[..turn.written_bytes]);if turn.complete{break}}
   assert!(cursor.is_complete());assert_eq!(result,"name=\"é😀\"\n".as_bytes());for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
  }).unwrap();
 }

 struct RefusingSource;
 impl FieldProjectionSource for RefusingSource{
  fn projection_view(&self,_:&[usize])->Result<V<'_>,ValueError>{Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original source refusal"))}
 }
 struct RefusingSettlement;
 struct RefusingDriver;
 fn with_refusing<R>(control:&mut NativeEncodeControl<'_>,issuer:&mut OriginalWorkAuthority<RefusingDriver>,loan:&mut RefusingSettlement,operation:impl FnOnce(&mut NativeEncodeControl<'_>)->Result<R,ValueError>)->Result<R,ValueError>{issuer.with_loan(loan,|work|control.with_work_recipient(work,operation))?}
 impl OriginalWorkRecipient for RefusingDriver{
  type Context<'t,'s>=RefusingSettlement where 's:'t;
  fn validate_context<'t,'s>(&self,_:&RefusingSettlement)->Result<(),ValueError> where 's:'t{Ok(())}
  fn source_turn<'t,'s>(&self,_:&RefusingSettlement)->Option<OriginalSourceTurnIdentity> where 's:'t{None}
  fn admits<'r,'t,'s>(&mut self,_:&mut RefusingSettlement,quote:OriginalWorkQuote<'r>,_:u64,_:u64)->OriginalWorkQuoteComplete<'r> where 's:'t{quote.complete(Ok(true))}
  fn settle_partial<'r,'t,'s>(&mut self,_:&mut RefusingSettlement,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{check.complete(Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"original work settlement refusal")))}
  fn recover_partial<'r,'t,'s>(&mut self,_:&mut RefusingSettlement,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{check.pending()}
 }
 #[test]
 fn scalar_record_preserves_source_refusal_without_settlement(){let mut loan_issuer=OriginalWorkAuthority::new(RefusingDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"name",H::Text)];
  let spec=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};let mut cursor=BorrowedScalarRecordCursor::default();
  let mut callback=|_|true;let mut control=NativeEncodeControl::new(0,&mut callback);let mut loan=RefusingSettlement;let mut byte=[0u8;1];
  with_refusing(&mut control,&mut loan_issuer,&mut loan,|control|{
   let failure=cursor.advance(&RefusingSource,spec,&mut byte,control).unwrap_err();
   assert_eq!(failure.reason.kind,ValueRefusalKind::InvalidValue);assert!(failure.settlement.is_none());
   assert_eq!(failure.written_bytes,0);assert_eq!(control.actual_work(),1);Ok::<_,ValueError>(())
  }).unwrap();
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
 fn scalar_record_maps_refused_settlement_into_reason(){let mut loan_issuer=OriginalWorkAuthority::new(PoisonDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"name",H::Text)];
  let spec=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};let mut cursor=BorrowedScalarRecordCursor::default();
  let mut callback=|_|true;let mut control=NativeEncodeControl::new(0,&mut callback);let mut loan=PoisonLoan{poisoned:std::cell::Cell::new(false)};let mut byte=[0u8;1];let source=Source("x");
  with_poison(&mut control,&mut loan_issuer,&mut loan,|control|{
   let failure=cursor.advance(&source,spec,&mut byte,control).unwrap_err();
   assert_eq!(failure.reason.kind,ValueRefusalKind::OwnershipLimit);assert_eq!(failure.written_bytes,0);assert!(failure.settlement.is_none());assert!(!control.has_live_work());Ok::<_,ValueError>(())
  }).unwrap();
 }

 struct ScalarSource;
 impl FieldProjectionSource for ScalarSource{
  fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{match path{[]=>Ok(V::Record(&[0,1,2])),[0]=>Ok(V::Float(1.5)),[1]=>Ok(V::Enum(4)),[2]=>Ok(V::UInt(7)),_=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"unexpected test path"))}}
 }
 #[test]
 fn scalar_record_float_enum_and_count_match_corpus(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"value",H::Float),F::new(1,"kind",H::Enum(&[("other",3),("ready",4)])),F::new(2,"count",H::Count)];
  let spec=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🔬️scalars.json")).unwrap();
  let source=ScalarSource;let mut cursor=BorrowedScalarRecordCursor::default();let mut accept=|_|true;let mut control=NativeEncodeControl::new(0,&mut accept);let mut loan=Loan(10000);let mut output=Vec::new();let mut byte=[0u8;1];
  with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
   for _ in 0..10000{let demand=cursor.next_output_byte_demand();let turn=cursor.advance(&source,spec,&mut byte,control).map_err(|failure|failure.reason)?;assert_eq!(turn.written_bytes,demand);output.extend_from_slice(&byte[..turn.written_bytes]);if turn.complete{break}}
   assert!(cursor.is_complete());assert_eq!(output,fixture["document"].as_str().unwrap().as_bytes());for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
  }).unwrap();
 }

 struct ListSource;
 impl FieldProjectionSource for ListSource{
  fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{match path{[]=>Ok(V::Record(&[0,1])),[0]=>Ok(V::List(2)),[0,0]=>Ok(V::Int(7)),[0,1]=>Ok(V::Int(9)),[1]=>Ok(V::Text("nodes")),_=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"unexpected test path"))}}
 }
 fn list_integer_shape()->H{H::Int}
 #[test]
 fn scalar_list_cursor_matches_owned_and_sqlite(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/📚️list.json")).unwrap();
  let spec=RecordSpec::new(None,RecordLayout::Inline,vec![FieldSpec::new(0,"items",Shape::List(Box::new(Shape::Int))),FieldSpec::new(1,"label",Shape::Text)]);
  let mut record=RecordValue::default();record.fields.insert(0,FieldValue::List(fixture["items"].as_array().unwrap().iter().map(|value|FieldValue::Int(value.as_i64().unwrap())).collect()));record.fields.insert(1,FieldValue::Text(fixture["label"].as_str().unwrap().to_owned()));
  let actual=crate::print(&record,&spec,JoinMode::Document);assert_eq!(actual,fixture["document"].as_str().unwrap());
  let oracle=std::process::Command::new("bun").args(["-e",r#"import{Database}from"bun:sqlite";const db=new Database(":memory:");const result=db.query("SELECT printf('label=%s items=[ %d %d ]','nodes',7,9) AS document").get();process.stdout.write(result.document+"\n");db.close();"#]).output().unwrap();
  assert!(oracle.status.success(),"{}",String::from_utf8_lossy(&oracle.stderr));assert_eq!(oracle.stdout,actual.as_bytes());
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"items",H::List(list_integer_shape)),F::new(1,"label",H::Text)];
  let spec=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};let source=ListSource;let mut cursor=BorrowedScalarRecordCursor::default();
  let enabled=std::cell::Cell::new(true);let mut accept=|_|enabled.get();let mut control=NativeEncodeControl::new(0,&mut accept);let mut loan=Loan(10000);let mut output=Vec::new();let mut byte=[0u8;1];
  with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
   for _ in 0..10000{let demand=cursor.next_output_byte_demand();let turn=cursor.advance(&source,spec,&mut byte,control).map_err(|failure|failure.reason)?;assert_eq!(turn.written_bytes,demand);output.extend_from_slice(&byte[..turn.written_bytes]);if output.len()>=20{break}}
   assert_eq!(output.len(),20);let prefix=cursor.emitted_bytes();let work=control.actual_work();enabled.set(false);
   let failure=cursor.advance(&source,spec,&mut byte,control).unwrap_err();assert_eq!(failure.reason.kind,ValueRefusalKind::Canceled);assert_eq!(failure.written_bytes,0);assert_eq!(cursor.emitted_bytes(),prefix);assert_eq!(control.actual_work(),work);enabled.set(true);
   for _ in 0..10000{let demand=cursor.next_output_byte_demand();let turn=cursor.advance(&source,spec,&mut byte,control).map_err(|failure|failure.reason)?;assert_eq!(turn.written_bytes,demand);output.extend_from_slice(&byte[..turn.written_bytes]);if turn.complete{break}}
   assert!(cursor.is_complete());assert_eq!(output,actual.as_bytes());for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
  }).unwrap();
 }

 struct TextListSource;
 impl FieldProjectionSource for TextListSource{
  fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{match path{[]=>Ok(V::Record(&[0])),[0]=>Ok(V::List(2)),[0,0]=>Ok(V::Text("hello")),[0,1]=>Ok(V::Text("é😀")),_=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"unexpected test path"))}}
 }
 fn list_text_shape()->H{H::Text}
 #[test]
 fn scalar_list_borrows_and_resumes_text_tokens(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"names",H::List(list_text_shape))];
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🔤️list.json")).unwrap();
  let source=TextListSource;let spec=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};let mut cursor=BorrowedScalarRecordCursor::default();
  let mut accept=|_|true;let mut control=NativeEncodeControl::new(0,&mut accept);let mut loan=Loan(10000);let mut output=Vec::new();let mut byte=[0u8;1];
  with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
   for _ in 0..10000{let demand=cursor.next_output_byte_demand();let turn=cursor.advance(&source,spec,&mut byte,control).map_err(|failure|failure.reason)?;assert_eq!(turn.written_bytes,demand);output.extend_from_slice(&byte[..turn.written_bytes]);if turn.complete{break}}
   assert!(cursor.is_complete());assert_eq!(output,fixture["document"].as_str().unwrap().as_bytes());for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
  }).unwrap();
 }

 #[test]
 fn scalar_record_drains_pending_output_before_projection(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"name",H::Text)];
  let spec=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};let source=CountingSource(std::cell::Cell::new(0));
  let mut cursor=BorrowedScalarRecordCursor::default();let mut accept=|_|true;let mut control=NativeEncodeControl::new(0,&mut accept);let mut loan=Loan(10000);let mut byte=[0u8;1];
  with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
   for _ in 0..10000{if cursor.next_output_byte_demand()==1{break}cursor.advance(&source,spec,&mut byte,control).map_err(|failure|failure.reason)?;}
   assert_eq!(cursor.next_output_byte_demand(),1);let before=source.0.get();
   let turn=cursor.advance(&source,spec,&mut byte,control).map_err(|failure|failure.reason)?;
   assert_eq!(turn.written_bytes,1);assert_eq!(source.0.get(),before);assert_eq!(byte[0],b'n');for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
  }).unwrap();
 }

 struct CoordinateSource;
 impl FieldProjectionSource for CoordinateSource{
  fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{match path{
   []=>Ok(V::Record(&[0,1])),[0]=>Ok(V::Tuple(2)),[0,0]=>Ok(V::Float(1.5)),[0,1]=>Ok(V::Float(-2.0)),
   [1]=>Ok(V::Tuple(3)),[1,0]=>Ok(V::Float(0.0)),[1,1]=>Ok(V::Float(1.0)),[1,2]=>Ok(V::Float(0.0)),
   _=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"unexpected test path"))}}
 }
 #[test]
 fn scalar_coordinates_match_owned_and_sqlite(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"point",H::Coord(2)),F::new(1,"direction",H::Dir)];
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/↔️coordinates.json")).unwrap();
  let spec=RecordSpec::new(None,RecordLayout::Inline,vec![FieldSpec::new(0,"point",Shape::Coord(2)),FieldSpec::new(1,"direction",Shape::Dir)]);
  let mut owned=RecordValue::default();owned.fields.insert(0,FieldValue::Tuple(vec![FieldValue::Float(1.5),FieldValue::Float(-2.0)]));owned.fields.insert(1,FieldValue::Tuple(vec![FieldValue::Float(0.0),FieldValue::Float(1.0),FieldValue::Float(0.0)]));
  let expected=crate::print(&owned,&spec,JoinMode::Document);assert_eq!(expected,fixture["document"].as_str().unwrap());
  let oracle=std::process::Command::new("bun").args(["-e",r#"import{Database}from"bun:sqlite";const db=new Database(":memory:");const row=db.query("SELECT printf('point=@%.1f,%d direction=^%d,%d,%d',1.5,-2,0,1,0) AS document").get();process.stdout.write(row.document+"\n");db.close();"#]).output().unwrap();
  assert!(oracle.status.success(),"{}",String::from_utf8_lossy(&oracle.stderr));assert_eq!(oracle.stdout,expected.as_bytes());
  let source=CoordinateSource;let schema=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};let mut cursor=BorrowedScalarRecordCursor::default();
  let mut accept=|_|true;let mut control=NativeEncodeControl::new(0,&mut accept);let mut loan=Loan(10000);let mut output=Vec::new();let mut byte=[0u8;1];
  with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
   for _ in 0..10000{let demand=cursor.next_output_byte_demand();let turn=cursor.advance(&source,schema,&mut byte,control).map_err(|failure|failure.reason)?;assert_eq!(turn.written_bytes,demand);output.extend_from_slice(&byte[..turn.written_bytes]);if turn.complete{break}}
   assert!(cursor.is_complete());assert_eq!(output,expected.as_bytes());for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
  }).unwrap();
 }

 struct TupleSource;
 impl FieldProjectionSource for TupleSource{
  fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{match path{[]=>Ok(V::Record(&[0])),[0]=>Ok(V::Tuple(3)),[0,0]=>Ok(V::UInt(1)),[0,1]=>Ok(V::UInt(2)),[0,2]=>Ok(V::UInt(3)),_=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"unexpected test path"))}}
 }
 fn tuple_unsigned_shape()->H{H::UInt}
 #[test]
 fn scalar_tuple_matches_owned_and_sqlite(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"rgb",H::Tuple(tuple_unsigned_shape,Some(3)))];
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🔢️tuple.json")).unwrap();
  let spec=RecordSpec::new(None,RecordLayout::Inline,vec![FieldSpec::new(0,"rgb",Shape::Tuple(Box::new(Shape::UInt),Some(3)))]);
  let mut owned=RecordValue::default();owned.fields.insert(0,FieldValue::Tuple(vec![FieldValue::UInt(1),FieldValue::UInt(2),FieldValue::UInt(3)]));
  let expected=crate::print(&owned,&spec,JoinMode::Document);assert_eq!(expected,fixture["document"].as_str().unwrap());
  let oracle=std::process::Command::new("bun").args(["-e",r#"import{Database}from"bun:sqlite";const db=new Database(":memory:");const row=db.query("SELECT printf('rgb=%d,%d,%d',1,2,3) AS document").get();process.stdout.write(row.document+"\n");db.close();"#]).output().unwrap();
  assert!(oracle.status.success(),"{}",String::from_utf8_lossy(&oracle.stderr));assert_eq!(oracle.stdout,expected.as_bytes());
  let source=TupleSource;let schema=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};let mut cursor=BorrowedScalarRecordCursor::default();
  let mut accept=|_|true;let mut control=NativeEncodeControl::new(0,&mut accept);let mut loan=Loan(10000);let mut output=Vec::new();let mut byte=[0u8;1];
  with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
   for _ in 0..10000{let demand=cursor.next_output_byte_demand();let turn=cursor.advance(&source,schema,&mut byte,control).map_err(|failure|failure.reason)?;assert_eq!(turn.written_bytes,demand);output.extend_from_slice(&byte[..turn.written_bytes]);if turn.complete{break}}
   assert!(cursor.is_complete());assert_eq!(output,expected.as_bytes());for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
  }).unwrap();
 }

 struct BytesSource{bytes:Vec<u8>,paged:bool}
 impl FieldProjectionSource for BytesSource{
  fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{match path{[]=>Ok(V::Record(&[0])),[0] if self.paged=>Ok(V::BytesSource(&self.bytes)),[0]=>Ok(V::Bytes(&self.bytes)),_=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"unexpected test path"))}}
 }
 #[test]
 fn scalar_bytes_match_owned_and_independent_base64(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"data",H::Bytes64)];
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🔡️bytes.json")).unwrap();
  let bytes:Vec<u8>=fixture["bytes"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect();
  let spec=RecordSpec::new(None,RecordLayout::Inline,vec![FieldSpec::new(0,"data",Shape::Bytes64)]);
  let mut owned=RecordValue::default();owned.fields.insert(0,FieldValue::Bytes64(crate::RecordBytes::try_from_slice(&bytes).unwrap()));
  let expected=crate::print(&owned,&spec,JoinMode::Document);assert_eq!(expected,fixture["document"].as_str().unwrap());
  let oracle=std::process::Command::new("bun").args(["-e",r#"import{Database}from"bun:sqlite";const bytes=Uint8Array.from(JSON.parse(process.argv[1]));const db=new Database(":memory:");const row=db.query("SELECT hex(?) AS hex").get(bytes);if(row.hex!=="010203FF")throw Error("byte oracle");process.stdout.write('data="'+Buffer.from(bytes).toString("base64")+'"\n');db.close();"#]).arg(fixture["bytes"].to_string()).output().unwrap();
  assert!(oracle.status.success(),"{}",String::from_utf8_lossy(&oracle.stderr));assert_eq!(oracle.stdout,expected.as_bytes());
  for paged in [false,true]{
   let source=BytesSource{bytes:bytes.clone(),paged};let schema=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};let mut cursor=BorrowedScalarRecordCursor::default();
   let mut accept=|_|true;let mut control=NativeEncodeControl::new(0,&mut accept);let mut loan=Loan(10000);let mut output=Vec::new();let mut byte=[0u8;1];
   with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
    for _ in 0..10000{let demand=cursor.next_output_byte_demand();let turn=cursor.advance(&source,schema,&mut byte,control).map_err(|failure|failure.reason)?;assert_eq!(turn.written_bytes,demand);output.extend_from_slice(&byte[..turn.written_bytes]);if turn.complete{break}}
    assert!(cursor.is_complete());assert_eq!(output,expected.as_bytes());for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
   }).unwrap();
  }
 }

 #[test]
 fn scalar_bytes_preserve_empty_and_partial_groups(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"data",H::Bytes64)];
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🔡️bytes.json")).unwrap();
  let schema=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};
  for case in fixture["cases"].as_array().unwrap(){for paged in [false,true]{
   let source=BytesSource{bytes:case["bytes"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect(),paged};
   let mut cursor=BorrowedScalarRecordCursor::default();let mut accept=|_|true;let mut control=NativeEncodeControl::new(0,&mut accept);let mut loan=Loan(10000);let mut output=Vec::new();let mut byte=[0u8;1];
   with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
    for _ in 0..10000{let demand=cursor.next_output_byte_demand();let turn=cursor.advance(&source,schema,&mut byte,control).map_err(|failure|failure.reason)?;assert_eq!(turn.written_bytes,demand);output.extend_from_slice(&byte[..turn.written_bytes]);if turn.complete{break}}
    assert!(cursor.is_complete());assert_eq!(output,case["document"].as_str().unwrap().as_bytes());for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
   }).unwrap();
  }}
 }

 struct IntrinsicSource;
 impl FieldProjectionSource for IntrinsicSource{
  fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{match path{
   []=>Ok(V::Record(&[0,1,2,3])),[0]=>Ok(V::IntrinsicText("hello")),[1]=>Ok(V::IntrinsicNumber(Number::Int(7))),
   [2]=>Ok(V::IntrinsicNumber(Number::Float(1.0))),[3]=>Ok(V::IntrinsicNull),
   _=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"unexpected test path"))}}
 }
 #[test]
 fn scalar_intrinsics_match_owned_and_sqlite(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"text",H::Value),F::new(1,"positive",H::Value),F::new(2,"whole",H::Value),F::new(3,"missing",H::Value)];
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🔮️intrinsics.json")).unwrap();
  let spec=RecordSpec::new(None,RecordLayout::Inline,vec![FieldSpec::new(0,"text",Shape::Value),FieldSpec::new(1,"positive",Shape::Value),FieldSpec::new(2,"whole",Shape::Value),FieldSpec::new(3,"missing",Shape::Value)]);
  let mut owned=RecordValue::default();owned.fields.insert(0,FieldValue::Value(DslValue::String("hello".into())));owned.fields.insert(1,FieldValue::Value(DslValue::Number(Number::Int(7))));owned.fields.insert(2,FieldValue::Value(DslValue::Number(Number::Float(1.0))));owned.fields.insert(3,FieldValue::Value(DslValue::Null));
  let expected=crate::print(&owned,&spec,JoinMode::Document);assert_eq!(expected,fixture["document"].as_str().unwrap());
  let oracle=std::process::Command::new("bun").args(["-e",r#"import{Database}from"bun:sqlite";const db=new Database(":memory:");const row=db.query("SELECT printf('text=\"%s\" positive=int64(%d) whole=%.1f missing=null','hello',7,1.0) AS document").get();process.stdout.write(row.document+"\n");db.close();"#]).output().unwrap();
  assert!(oracle.status.success(),"{}",String::from_utf8_lossy(&oracle.stderr));assert_eq!(oracle.stdout,expected.as_bytes());
  let source=IntrinsicSource;let schema=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};let mut cursor=BorrowedScalarRecordCursor::default();
  let mut accept=|_|true;let mut control=NativeEncodeControl::new(0,&mut accept);let mut loan=Loan(10000);let mut output=Vec::new();let mut byte=[0u8;1];
  with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
   for _ in 0..10000{let demand=cursor.next_output_byte_demand();let turn=cursor.advance(&source,schema,&mut byte,control).map_err(|failure|failure.reason)?;assert_eq!(turn.written_bytes,demand);output.extend_from_slice(&byte[..turn.written_bytes]);if turn.complete{break}}
   assert!(cursor.is_complete());assert_eq!(output,expected.as_bytes());for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
  }).unwrap();
 }

 struct IntrinsicBytesSource{bytes:Vec<u8>,paged:bool}
 impl FieldProjectionSource for IntrinsicBytesSource{
  fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{match path{[]=>Ok(V::Record(&[0])),[0] if self.paged=>Ok(V::IntrinsicBytesSource(&self.bytes)),[0]=>Ok(V::IntrinsicBytes(&self.bytes)),_=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"unexpected test path"))}}
 }
 #[test]
 fn scalar_intrinsic_bytes_match_owned_and_base64(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"data",H::Value)];
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🔮️bytes.json")).unwrap();
  let bytes:Vec<u8>=fixture["bytes"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect();
  let spec=RecordSpec::new(None,RecordLayout::Inline,vec![FieldSpec::new(0,"data",Shape::Value)]);let mut owned=RecordValue::default();owned.fields.insert(0,FieldValue::Value(DslValue::Bytes(bytes.clone())));
  let expected=crate::print(&owned,&spec,JoinMode::Document);assert_eq!(expected,fixture["document"].as_str().unwrap());
  let oracle=std::process::Command::new("bun").args(["-e",r#"const bytes=Uint8Array.from(JSON.parse(process.argv[1]));process.stdout.write('data=bytes64("'+Buffer.from(bytes).toString("base64")+'")\n');"#]).arg(fixture["bytes"].to_string()).output().unwrap();
  assert!(oracle.status.success(),"{}",String::from_utf8_lossy(&oracle.stderr));assert_eq!(oracle.stdout,expected.as_bytes());
  for paged in [false,true]{
   let source=IntrinsicBytesSource{bytes:bytes.clone(),paged};let schema=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};let mut cursor=BorrowedScalarRecordCursor::default();
   let mut accept=|_|true;let mut control=NativeEncodeControl::new(0,&mut accept);let mut loan=Loan(10000);let mut output=Vec::new();let mut byte=[0u8;1];
   with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
    for _ in 0..10000{let demand=cursor.next_output_byte_demand();let turn=cursor.advance(&source,schema,&mut byte,control).map_err(|failure|failure.reason)?;assert_eq!(turn.written_bytes,demand);output.extend_from_slice(&byte[..turn.written_bytes]);if turn.complete{break}}
    assert!(cursor.is_complete());assert_eq!(output,expected.as_bytes());for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
   }).unwrap();
  }
 }

 #[test]
 fn scalar_bytes_cancel_inside_base64_and_resume(){let mut loan_issuer=OriginalWorkAuthority::new(LoanDriver);
  use crate::BorrowedFieldSpec as F;
  const FIELDS:&[F]=&[F::new(0,"data",H::Bytes64)];
  let source=BytesSource{bytes:vec![1,2,3,255],paged:true};let schema=R{keyword:None,layout:RecordLayout::Inline,fields:FIELDS};
  let enabled=std::cell::Cell::new(true);let mut accept=|_|enabled.get();let mut control=NativeEncodeControl::new(0,&mut accept);let mut loan=Loan(10000);let mut cursor=BorrowedScalarRecordCursor::default();let mut output=Vec::new();let mut byte=[0u8;1];
  with_work(&mut control,&mut loan_issuer,&mut loan,|control|{
   for _ in 0..10000{let turn=cursor.advance(&source,schema,&mut byte,control).map_err(|failure|failure.reason)?;output.extend_from_slice(&byte[..turn.written_bytes]);if output.len()>=8{break}}
   assert_eq!(output.as_slice(),b"data=\"AQ");let before=cursor.emitted_bytes();let work=control.actual_work();enabled.set(false);
   let failure=cursor.advance(&source,schema,&mut byte,control).unwrap_err();assert_eq!(failure.reason.kind,ValueRefusalKind::Canceled);assert_eq!(failure.written_bytes,0);assert_eq!(cursor.emitted_bytes(),before);assert_eq!(control.actual_work(),work);enabled.set(true);
   for _ in 0..10000{let turn=cursor.advance(&source,schema,&mut byte,control).map_err(|failure|failure.reason)?;output.extend_from_slice(&byte[..turn.written_bytes]);if turn.complete{break}}
   assert!(cursor.is_complete());assert_eq!(output.as_slice(),b"data=\"AQID/w==\"\n");for _ in 0..10000{if cursor.close(control)?{break}}assert!(cursor.terminal_is_empty());Ok::<_,ValueError>(())
  }).unwrap();
 }

 fn owned_node_schema()->RecordSpec{RecordSpec::new(None,RecordLayout::Inline,vec![FieldSpec::new(0,"id",Shape::Text),FieldSpec::new(1,"x",Shape::Float)])}
 fn controlled_node_schema<C:crate::NativeSchemaControl>(control:&mut C)->Result<RecordSpec,ValueError>{
  let mut fields=control.allocate_vec(2)?;fields.push(crate::producer::field(0,"id",Shape::Text,control)?);fields.push(crate::producer::field(1,"x",Shape::Float,control)?);crate::producer::record(None,RecordLayout::Inline,fields,control)
 }
 fn decode_node_schema(control:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>)->Result<RecordSpec,ValueError>{controlled_node_schema(control)}
 fn encode_node_schema(control:&mut NativeEncodeControl<'_>)->Result<RecordSpec,ValueError>{controlled_node_schema(control)}
 struct NodeListSource{nodes:Vec<(String,f64)>}
 impl FieldProjectionSource for NodeListSource{
  fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{match path{
   []=>Ok(V::Record(&[0])),[0]=>Ok(V::List(self.nodes.len())),[0,index] if *index<self.nodes.len()=>Ok(V::Record(&[0,1])),
   [0,index,0]=>self.nodes.get(*index).map(|node|V::Text(node.0.as_str())).ok_or_else(crate::native_encoding::projection_path_error),
   [0,index,1]=>self.nodes.get(*index).map(|node|V::Float(node.1)).ok_or_else(crate::native_encoding::projection_path_error),
   _=>Err(crate::native_encoding::projection_path_error())}}
 }
 #[test]
 fn compound_record_list_fixture_matches_owned_sqlite_and_source_views(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🪆️records.json")).unwrap();
  let nodes:Vec<(String,f64)>=fixture["nodes"].as_array().unwrap().iter().map(|node|(node["id"].as_str().unwrap().to_owned(),node["x"].as_f64().unwrap())).collect();
  let producer=crate::RecordSpecProducer{ordinary:owned_node_schema,encoding:encode_node_schema,decoding:decode_node_schema};
  let spec=RecordSpec::new(None,RecordLayout::Inline,vec![FieldSpec::new(0,"nodes",Shape::List(Box::new(Shape::Record(producer))))]);
  let mut owned=RecordValue::default();owned.fields.insert(0,FieldValue::List(nodes.iter().map(|(id,x)|{let mut row=RecordValue::default();row.fields.insert(0,FieldValue::Text(id.clone()));row.fields.insert(1,FieldValue::Float(*x));FieldValue::Record(row)}).collect()));
  let expected=crate::print(&owned,&spec,JoinMode::Document);assert_eq!(expected,fixture["document"].as_str().unwrap());
  let oracle=std::process::Command::new("bun").args(["-e",r#"import{Database}from"bun:sqlite";const db=new Database(":memory:");const row=db.query("SELECT printf('nodes=[ { id=%s x=%.1f } { id=%s x=%d } ]','A',1.5,'B',2) AS document").get();process.stdout.write(row.document+"\n");db.close();"#]).output().unwrap();
  assert!(oracle.status.success(),"{}",String::from_utf8_lossy(&oracle.stderr));assert_eq!(oracle.stdout,expected.as_bytes());
  let source=NodeListSource{nodes};assert!(matches!(source.projection_view(&[0]).unwrap(),V::List(2)));for index in 0..2{assert!(matches!(source.projection_view(&[0,index]).unwrap(),V::Record(ids)if ids==[0,1]));let V::Text(text)=source.projection_view(&[0,index,0]).unwrap()else{panic!("node text")};assert_eq!(text.as_ptr(),source.nodes[index].0.as_ptr());}
 }

struct IndexedScalarSource<'a>(semio_framework_dsl_record_emission::native_encoding::IndexedText<'a>);
impl FieldProjectionSource for IndexedScalarSource<'_> {
    fn projection_view(&self, path: &[usize]) -> Result<V<'_>, ValueError> {
        use semio_framework_dsl_record_emission::native_encoding::TextReadView;
        match path {
            [] => Ok(V::Record(&[0])),
            [0] => Ok(V::IntrinsicTextSource(TextReadView::from_indexed(self.0))),
            _ => Err(ValueError::literal(ValueRefusalKind::InvalidValue, "unexpected indexed test projection path")),
        }
    }
}

#[test]
fn indexed_scalar_text_uses_funded_reads_and_matches_canonical_wire() {
    use crate::BorrowedFieldSpec as F;
    use semio_framework_dsl_record_emission::native_encoding::IndexedText;
    const FIELDS: &[F] = &[F::new(0, "scalar", H::Value)];
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🫳️borrowed-text/🔮️indexed.json")).unwrap();
    let schema = R { keyword: None, layout: RecordLayout::Inline, fields: FIELDS };
    let mut issuer = OriginalWorkAuthority::new(LoanDriver);
    for case in fixture["cases"].as_array().unwrap() {
        let bytes: Vec<u8> = case["value"].as_array().into_iter().flatten().map(|value| value.as_u64().unwrap() as u8).collect();
        let text = case["value"].as_str().unwrap_or_default();
        let source = IndexedScalarSource(match case["kind"].as_str().unwrap() {
            "integer" => IndexedText::decimal("~semio.property/v1~i:", text, 1024),
            "reference" => IndexedText::prefixed("~semio.property/v1~r:", text, 1024),
            "bytes" => IndexedText::base64("~semio.property/v1~b:", &bytes, 1024),
            "string" => IndexedText::prefixed("~semio.property/v1~s:", text, 1024),
            _ => unreachable!(),
        }.unwrap());
        let mut cursor = BorrowedScalarRecordCursor::default();
        let mut output = Vec::new();
        let mut storage = [0; 1];
        let mut accept = |_| true;
        let mut control = NativeEncodeControl::new(0, &mut accept);
        let mut loan = Loan(10_000);
        with_work(&mut control, &mut issuer, &mut loan, |control| {
            for _ in 0..10_000 {
                let demand = cursor.next_output_byte_demand();
                let turn = cursor.advance(&source, schema, &mut storage[..demand], control).map_err(|failure| failure.reason)?;
                assert_eq!(turn.written_bytes, demand);
                output.extend_from_slice(&storage[..turn.written_bytes]);
                if turn.complete { break; }
            }
            assert!(cursor.is_complete());
            assert_eq!(output, case["document"].as_str().unwrap().as_bytes());
            for _ in 0..10_000 { if cursor.close(control)? { break; } }
            assert!(cursor.terminal_is_empty());
            Ok::<_, ValueError>(())
        }).unwrap();
    }
}
