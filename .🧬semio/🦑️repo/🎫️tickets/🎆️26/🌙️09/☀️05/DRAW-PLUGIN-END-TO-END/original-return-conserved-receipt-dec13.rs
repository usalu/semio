 /// 🧮 Posts one prequoted receipt without changing either ledger on refusal.
 pub fn post_conserved_retained_receipt(&mut self, progress:P)->Result<(),ValueError>{
  if !self.is_bound(){return Err(refused("original retained receipt has no bound Source ledger"))}
  if let Some(error)=self.refusal(){return Err(error)}
  let mut state=self.snapshot();
  if let Some(issue)=state.advance_retained(progress){
   let (kind,message)=issue.failure();
   return Err(ValueError::literal(kind,message));
  }
  self.spent=state.spent;
  Ok(())
 }
