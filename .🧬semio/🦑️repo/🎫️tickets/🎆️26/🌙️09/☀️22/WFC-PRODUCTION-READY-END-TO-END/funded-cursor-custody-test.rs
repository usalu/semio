#[test]
fn work_loan_alone_never_reads_a_source_requiring_physical_funding(){
 struct OwnedSource(std::cell::Cell<usize>);
 impl FieldProjectionSource for OwnedSource{
  fn projection_requires_funding(&self)->bool{true}
  fn projection_work_demand(&self,_:&[usize])->Result<u64,ValueError>{Ok(16)}
  fn projection_view(&self,_:&[usize])->Result<V<'_>,ValueError>{self.0.set(self.0.get()+1);Ok(V::Record(&[]))}
 }
 let source=OwnedSource(std::cell::Cell::new(0));
 let spec=R{keyword:None,layout:RecordLayout::Inline,fields:&[]};
 let mut issuer=OriginalWorkAuthority::new(LoanDriver);let mut loan=Loan(100);
 let mut observer=|_|true;let mut control=NativeEncodeControl::new(0,&mut observer);
 let mut cursor=BorrowedScalarRecordCursor::default();let mut byte=[0xaau8;1];
 with_work(&mut control,&mut issuer,&mut loan,|control|{
  let _result=cursor.advance(&source,spec,&mut byte,control);
  assert_eq!(source.0.get(),0,"a work loan is not physical allocation custody");
  assert_eq!(cursor.emitted_bytes(),0);assert_eq!(byte,[0xaa]);
  Ok::<_,ValueError>(())
 }).unwrap();
}
