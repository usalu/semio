//! 📦️ Record materialization borrows a Body or a staged, fallible verified Document driver.
use super::*;
use semio_framework_value::{RetainedAllocationEffect,RetainedWorkOutcome};
use std::mem::MaybeUninit;
#[path="🪟️window/🦀️.rs"] mod source_window;
pub(super) struct DocumentOwner{storage:Option<Box<MaybeUninit<RetainedDocumentDriver>>>,initialized:bool,limits:PackLimits,length:usize,maximum:usize,closed:bool}
impl DocumentOwner{
 pub(super) fn new(limits:PackLimits,length:usize,maximum:usize)->Self{Self{storage:None,initialized:false,limits,length,maximum,closed:false}}
 fn driver(&self)->Option<&RetainedDocumentDriver>{if self.initialized{self.storage.as_ref().map(|storage|unsafe{storage.assume_init_ref()})}else{None}}
 fn driver_mut(&mut self)->Option<&mut RetainedDocumentDriver>{if self.initialized{self.storage.as_mut().map(|storage|unsafe{storage.assume_init_mut()})}else{None}}
 fn advance<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,range:(usize,usize),maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<Token>,PackRefusal>{
  if self.closed{return RetainedWorkOutcome{result:Err(PackRefusal::from(invalid("closed Document driver cannot advance"))),work:0}}
  if self.storage.is_none(){
   if maximum<size_of::<RetainedDocumentDriver>(){return RetainedWorkOutcome{result:Ok(None),work:0}}
   let raw=unsafe{std::alloc::alloc(std::alloc::Layout::new::<RetainedDocumentDriver>())}.cast::<MaybeUninit<RetainedDocumentDriver>>();
   let result=if raw.is_null(){Err(PackRefusal::from(allocation()))}else{self.storage=Some(unsafe{Box::from_raw(raw)});Ok(None)};return RetainedWorkOutcome{result,work:1}
  }
  if !self.initialized{let result=RetainedDocumentDriver::record(self.limits.clone(),self.length,self.maximum,effect).and_then(|driver|{let Some(storage)=self.storage.as_mut()else{return Err(PackRefusal::from(invalid("Document driver storage is absent")))};storage.write(driver);self.initialized=true;Ok(None)});return RetainedWorkOutcome{result,work:1}}
  let Some(driver)=self.driver_mut()else{return RetainedWorkOutcome{result:Err(PackRefusal::from(invalid("Document driver is not initialized"))),work:0}};let result=driver.one(source,range,maximum,effect);RetainedWorkOutcome{result,work:u128::from(driver.last_turn_work())}
 }
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,PackRefusal>{
  let grant=effect.grant();
  if self.closed{return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}}
  if let Some(driver)=self.driver_mut(){if !driver.terminal_is_empty(){let result=driver.close_step(effect);return RetainedWorkOutcome{result,work:u128::from(driver.last_turn_work())}}}
  let demand=RetirementDemand{release_bytes:usize::from(self.storage.is_some())*size_of::<RetainedDocumentDriver>(),depth:1,..Default::default()};
  if !funded(grant,demand){return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}
  match effect.performed(1){Ok(true)=>{},Ok(false)=>return RetainedWorkOutcome{result:Err(PackRefusal::from(ValueError::literal(ValueRefusalKind::WorkLimit,"retained Document release exceeded its original work"))),work:0},Err(error)=>return RetainedWorkOutcome{result:Err(PackRefusal::from(error)),work:0}}
  self.initialized=false;drop(self.storage.take());self.closed=true;RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,released_bytes:demand.release_bytes,..Default::default()})),work:1}
 }
}
pub(super) enum RecordCursor{Body(RetainedRecordBodyCursor),Document(DocumentOwner)}
impl RecordCursor{
 pub(super) fn diagnostic_position(&self,body_position:usize)->usize{match self{Self::Body(_)=>body_position,Self::Document(owner)=>owner.driver().map_or(0,RetainedValueDriver::input_bytes)}}
 pub(super) fn source_step_demands(&self)->Result<RetirementDemand,PackRefusal>{match self{Self::Body(cursor)if cursor.ingress_ready()=>Ok(RetirementDemand{copy_bytes:1,depth:1,..Default::default()}),Self::Body(cursor)=>cursor.source_step_demands(),Self::Document(owner)=>if let Some(cursor)=owner.driver(){cursor.normal_demands()}else{Ok(RetirementDemand{capacity_bytes:usize::from(owner.storage.is_none())*size_of::<RetainedDocumentDriver>(),depth:1,..Default::default()})}}}
 pub(super) fn allocated_bytes(&self)->usize{match self{Self::Body(cursor)=>cursor.allocated_bytes(),Self::Document(owner)=>usize::from(owner.storage.is_some())*size_of::<RetainedDocumentDriver>()+owner.driver().map_or(0,RetainedDocumentDriver::allocated_bytes)}}
 pub(super) fn symbol_chars(&self,symbol:u64)->Result<usize,PackRefusal>{match self{Self::Body(cursor)=>cursor.symbol_chars(symbol),Self::Document(owner)=>owner.driver().ok_or_else(||PackRefusal::from(invalid("uninitialized Document driver has no symbols")))?.symbol_chars(symbol)}}
 pub(super) fn symbol_utf8_bytes(&self,symbol:u64)->Result<usize,PackRefusal>{match self{Self::Body(cursor)=>cursor.symbol_utf8_bytes(symbol),Self::Document(owner)=>owner.driver().ok_or_else(||PackRefusal::from(invalid("uninitialized Document driver has no symbols")))?.symbol_utf8_bytes(symbol)}}
 pub(super) fn symbol_char(&self,symbol:u64,index:usize)->Result<Option<char>,PackRefusal>{match self{Self::Body(cursor)=>cursor.symbol_char(symbol,index),Self::Document(owner)=>owner.driver().ok_or_else(||PackRefusal::from(invalid("uninitialized Document driver has no symbols")))?.symbol_char(symbol,index)}}
 pub(super) fn advance<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,range:(usize,usize),position:&mut usize,sealed:&mut bool,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<Token>,PackRefusal>{match self{
  Self::Document(owner)=>owner.advance(source,range,maximum,effect),
  Self::Body(cursor)=>{
   let mut work=0;let result=(||{
    if cursor.ingress_ready(){if *position<range.1-range.0{work=1;let byte=source.byte_at(range.0+*position).ok_or_else(||PackRefusal::from(invalid("original record source byte is absent")))?;cursor.admit_byte(*position as u64,byte).map_err(|_|PackRefusal::from(invalid("original Record ingress handback refused")))?;*position+=1;}else if !*sealed{work=1;cursor.seal(*position as u64)?;*sealed=true;}else{return Err(PackRefusal::from(invalid("original Record lexer did not complete")))}}
    else if maximum>0{work=1;cursor.reserve_allocation(maximum,effect).map_err(|error|error.fault)?;}
    else{if cursor.fault.is_some(){return cursor.grant().map(|_|None)}work=1;if let Some(RetainedRecordBodyToken::Value(token))=cursor.grant()?{return Ok(Some(token))}}
    Ok(None)
   })();RetainedWorkOutcome{result,work}
  },
 }}
 /// 🧵️ Replays up to `maximum` payload bytes of a verified Document into `sink`, one driver action after
 /// another within one call; stops before an action that has to allocate and hands back a token that is
 /// no byte. A Body moves its runs with [`Self::take_byte_run`].
 pub(super) fn replay_bytes<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,range:(usize,usize),maximum:usize,effect:&mut RetainedAllocationEffect<'_>,sink:&mut dyn FnMut(u8)->Result<(),ValueError>)->Result<(usize,Option<Token>),PackRefusal>{
  let Self::Document(owner)=self else{return Ok((0,None))};let Some(driver)=owner.driver_mut()else{return Ok((0,None))};
  let source=source_window::SourceWindow::new(source,range);let mut count=0;
  for _ in 0..maximum.saturating_mul(8).max(1024){
   if count==maximum||driver.normal_demands()?.capacity_bytes!=0{break}
   match driver.one(&source,range,0,effect)?{Some(Token::Byte(byte))=>{sink(byte).map_err(PackRefusal::from)?;count+=1},None=>{},Some(token)=>return Ok((count,Some(token)))}
  }
  Ok((count,None))
 }
 /// 🧵️ Consumes a byte payload run of a borrowed Body; a verified Document replays through [`Self::replay_bytes`].
 pub(super) fn take_byte_run(&mut self,maximum:usize)->usize{match self{Self::Body(cursor)=>cursor.take_byte_run(maximum as u64) as usize,Self::Document(_)=>0}}
 pub(super) fn source_close_demands(&self)->Result<RetirementDemand,PackRefusal>{match self{Self::Body(cursor)=>cursor.source_close_demands(),Self::Document(owner)=>if let Some(cursor)=owner.driver(){if !cursor.terminal_is_empty(){return cursor.close_demands(usize::MAX)}Ok(RetirementDemand{release_bytes:size_of::<RetainedDocumentDriver>(),depth:1,..Default::default()})}else{Ok(RetirementDemand{release_bytes:usize::from(owner.storage.is_some())*size_of::<RetainedDocumentDriver>(),depth:1,..Default::default()})}}}
 pub(super) fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,PackRefusal>{let grant=effect.grant();match self{
  Self::Document(owner)=>owner.close_step(effect),
  Self::Body(cursor)=>{
   if cursor.terminal_is_empty(){return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}}
   let demand=match cursor.source_close_demands(){Ok(demand)=>demand,Err(error)=>return RetainedWorkOutcome{result:Err(error),work:0}};
   if !funded(grant,demand){return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}
   let before = effect.performed_work();
   let mut result = cursor.close_step(grant.maximum_items, grant.maximum_release_bytes, effect).map(|step| match step {
    semio_framework_pack_format_retained::RetainedPackCloseStep::Complete => RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,..Default::default()}),
    semio_framework_pack_format_retained::RetainedPackCloseStep::Pending{released_items,released_bytes} => RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:released_items,released_bytes,..Default::default()}),
   });
   if effect.performed_work() == before {
    let charge = effect.performed(1).and_then(|paid| if paid { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::WorkLimit,"retained record close exceeded its original work")) });
    if let Err(error) = charge { result = result.and(Err(PackRefusal::from(error))); }
   }
   RetainedWorkOutcome { result, work: effect.performed_work() - before }
  }
 }}
 pub(super) fn terminal_is_empty(&self)->bool{match self{Self::Body(cursor)=>cursor.terminal_is_empty(),Self::Document(owner)=>owner.closed&&owner.storage.is_none()}}
}
