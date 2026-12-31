//! 🎁️ Optional ownership and real Box backing use defining full-outcome operations, never an opaque wrap callback.
use super::*;
use semio_framework_value_native_storage::NativeOwnedStorage;
mod wrapping_sealed{pub trait Sealed{}}
pub trait OwnedWrapping<T:RetireOwned>:wrapping_sealed::Sealed+Send+'static{type Output:RetireOwned;const OPTIONAL:bool;fn wrap_demand(backing:&NativeOwnedStorage<T>)->RetirementDemand;fn wrap_work_demand(backing:&NativeOwnedStorage<T>)->u64;fn wrap_into(input:&mut Option<T>,output:&mut Option<Self::Output>,backing:&mut NativeOwnedStorage<T>,effect:&mut RetainedAllocationEffect<'_>)->OwnedPoll;fn empty_into(output:&mut Option<Self::Output>,effect:&mut RetainedAllocationEffect<'_>)->OwnedTake;}
pub enum OptionalWrapping{}
impl wrapping_sealed::Sealed for OptionalWrapping{}
impl<T:RetireOwned>OwnedWrapping<T>for OptionalWrapping{type Output=Option<T>;const OPTIONAL:bool=true;fn wrap_demand(_: &NativeOwnedStorage<T>)->RetirementDemand{metadata::<()>()}fn wrap_work_demand(_: &NativeOwnedStorage<T>)->u64{1}
 fn wrap_into(input:&mut Option<T>,output:&mut Option<Self::Output>,_:&mut NativeOwnedStorage<T>,effect:&mut RetainedAllocationEffect<'_>)->OwnedPoll{if output.is_some()||input.is_none(){return done(effect,Err(invariant().into()))}let d=metadata::<()>();if !admits(effect,d){return idle(effect)}let result=perform(effect).map(|()|{*output=Some(input.take());receipt(d)}).map_err(Into::into);done(effect,result)}
 fn empty_into(output:&mut Option<Self::Output>,effect:&mut RetainedAllocationEffect<'_>)->OwnedTake{if output.is_some(){return done(effect,Err(invariant()))}let d=metadata::<()>();if !admits(effect,d){return idle(effect)}let result=perform(effect).map(|()|{*output=Some(None);receipt(d)});done(effect,result)}}
pub enum BoxWrapping{}
impl wrapping_sealed::Sealed for BoxWrapping{}
impl<T:RetireOwned>OwnedWrapping<T>for BoxWrapping{type Output=Box<T>;const OPTIONAL:bool=false;fn wrap_demand(backing:&NativeOwnedStorage<T>)->RetirementDemand{if !backing.reserved(){NativeOwnedStorage::<T>::reserve_demand()}else if !backing.initialized(){NativeOwnedStorage::<T>::move_demand()}else{NativeOwnedStorage::<T>::box_demand()}}fn wrap_work_demand(backing:&NativeOwnedStorage<T>)->u64{if !backing.reserved(){backing.reserve_work_demand()}else if !backing.initialized(){1}else{backing.box_work_demand()}}
 fn wrap_into(input:&mut Option<T>,output:&mut Option<Self::Output>,backing:&mut NativeOwnedStorage<T>,effect:&mut RetainedAllocationEffect<'_>)->OwnedPoll{
  if output.is_some(){return done(effect,Err(invariant().into()))}let d=Self::wrap_demand(backing);if !admits(effect,d){return idle(effect)}
  if !backing.reserved(){let poll=normal(physical(backing.reserve_empty(effect)));return settle(effect,poll)}
  if !backing.initialized(){let poll=RetainedWorkPoll::Complete(backing.put_from(input,effect));return settle(effect,normal(physical(poll)))}
  let poll=backing.take_box_into(output,effect);settle(effect,normal(physical(poll)))
 }
 fn empty_into(_:&mut Option<Self::Output>,effect:&mut RetainedAllocationEffect<'_>)->OwnedTake{done(effect,Err(invariant()))}}
pub struct WrappedReceiving<T:DslOwnedReceivingField,W:OwnedWrapping<T>>{source:OwnedSlot<FieldValue>,current:OwnedSlot<FieldValue>,child_output:OwnedSlot<T>,output:OwnedSlot<W::Output>,child:OwnedReceivingSlot<T>,backing:NativeOwnedStorage<T>,boxed:OwnedSlot<Box<T>>,phase:u8,closing:bool,failed:bool,kind:std::marker::PhantomData<W>}
impl<T:DslOwnedReceivingField,W:OwnedWrapping<T>>Default for WrappedReceiving<T,W>{fn default()->Self{Self{source:Default::default(),current:Default::default(),child_output:Default::default(),output:Default::default(),child:OwnedReceivingSlot::new(),backing:NativeOwnedStorage::empty(),boxed:Default::default(),phase:0,closing:false,failed:false,kind:Default::default()}}}
impl<T:DslOwnedReceivingField>DslOwnedReceivingField for Option<T>{type Cursor=WrappedReceiving<T,OptionalWrapping>;fn receiving_cursor()->Self::Cursor{Self::Cursor::default()}}
impl<T:DslOwnedReceivingField>DslOwnedReceivingField for Box<T>{type Cursor=WrappedReceiving<T,BoxWrapping>;fn receiving_cursor()->Self::Cursor{Self::Cursor::default()}}
impl<T:DslOwnedReceivingField,W:OwnedWrapping<T>>WrappedReceiving<T,W>{
 fn optional_record(&self)->Result<&RecordValue,ValueError>{let Some(FieldValue::Block(inner))=self.source.value.as_ref()else{return Err(invariant())};let FieldValue::Record(record)=inner.as_ref()else{return Err(invalid())};if record.fields.len()>1||record.fields.keys().any(|id|*id!=0){return Err(invalid())}Ok(record)}
 fn selected(&mut self,source:&mut Option<FieldValue>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OwnedPoll{
  if self.closing||self.failed{return done(effect,Err(invariant().into()))}if self.phase==8{return idle(effect)}
  let d=match self.demands(source,body){Ok(d)=>d,Err(error)=>return done(effect,Err(error.into()))};if !admits(effect,d){return idle(effect)}
  let g=effect.grant();
  match self.phase{
   2 if !self.child.is_ready()=>{let poll=self.child.advance_local(&mut self.current.value,body,&mut effect.nested(child_grant(g)));return settle(effect,poll)},
   3 if self.child_output.value.is_none()=>{let poll=self.child.take_into(&mut self.child_output.value,&mut effect.nested(child_grant(g)));return settle(effect,normal(poll))},
   4 if !self.child.terminal_is_empty()=>{let poll=self.child.close_step(&mut effect.nested(child_grant(g)));return settle(effect,receiving(poll))},
   5 if self.output.value.is_none()=>{let poll=W::wrap_into(&mut self.child_output.value,&mut self.output.value,&mut self.backing,effect);return settle(effect,poll)},
   6 if self.output.value.is_none()=>{let poll=W::empty_into(&mut self.output.value,effect);return settle(effect,normal(poll))},
   7 if !self.source.terminal_is_empty()=>{let poll=self.source.close_step(effect);return settle(effect,receiving(poll))},
   _=>{}
  }
  local(effect,d,||{match self.phase{0=>{if W::OPTIONAL && T::RECEIVES_STATEMENT && matches!(source, Some(FieldValue::Statements(rows)) if rows.is_empty()) {
    *self.source.value = source.take();
    self.phase = 6;
  } else if W::OPTIONAL&&matches!(source,Some(FieldValue::Absent)){source.take();self.phase=6;}else if W::OPTIONAL&&matches!(source,Some(FieldValue::Block(_))){*self.source.value=source.take();self.optional_record()?;self.phase=1;}else{if source.is_none(){return Err(invalid())}*self.current.value=source.take();self.phase=2;}},1=>{if self.optional_record()?.get(0).is_none_or(|v|matches!(v,FieldValue::Absent)){self.phase=6;}else{let Some(FieldValue::Block(inner))=self.source.value.as_mut()else{return Err(invariant())};let FieldValue::Record(record)=inner.as_mut()else{return Err(invariant())};*self.current.value=Some(std::mem::replace(record.fields.get_mut(&0).ok_or_else(invariant)?,FieldValue::Absent));self.phase=2;}},2=>self.phase=3,3=>self.phase=4,4=>self.phase=5,5|6=>self.phase=7,7=>self.phase=8,_=>return Err(invariant())}Ok(())})
 }
}
impl<T:DslOwnedReceivingField,W:OwnedWrapping<T>>OwnedFieldReceiving<W::Output>for WrappedReceiving<T,W>{
 fn demands(&self,_:&Option<FieldValue>,body:usize)->Result<RetirementDemand,ValueError>{if self.closing||self.failed{return Err(invariant())}match self.phase{2 if !self.child.is_ready()=>self.child.demands(&self.current.value,body).and_then(nested),3 if self.child_output.value.is_none()=>nested(nested(metadata::<T>())?),4 if !self.child.terminal_is_empty()=>self.child.close_demands(body).and_then(nested),5 if self.output.value.is_none()=>Ok(W::wrap_demand(&self.backing)),7 if !self.source.terminal_is_empty()=>self.source.close_demands(body),8=>Ok(Default::default()),_=>Ok(metadata::<()>())}}
 fn select_advance(&self,_:&Option<FieldValue>,body:usize,maximum_work_units:u64)->Result<OwnedAdvanceSelection,ValueError>{if self.closing||self.failed{return Err(invariant())}let local=|work:u64|Ok(OwnedAdvanceSelection::Local{work});match self.phase{2 if !self.child.is_ready()=>self.child.select_advance(&self.current.value,body,maximum_work_units),3 if self.child_output.value.is_none()=>local(self.child.take_work_demand()?),4 if !self.child.terminal_is_empty()=>local(self.child.close_work_demand(body)?),5 if self.output.value.is_none()=>local(W::wrap_work_demand(&self.backing)),7 if !self.source.terminal_is_empty()=>local(self.source.close_work_demand(body)?),8=>local(0),_=>local(1)}}
 fn advance_nested(&mut self,_:&mut Option<FieldValue>,native:&mut NativeDecodeControl<'_>,witness:OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,g:RetainedCloneGrant)->OwnedPoll{if self.failed||self.closing||self.phase!=2||self.child.is_ready(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invariant().into()),work:0})}let poll=self.child.advance_nested(&mut self.current.value,native,witness,body,maximum_work_units,child_grant(g));poison(&mut self.failed,&poll);poll}
 fn recovery_pending(&self)->bool{self.child.recovery_pending()}
 fn recover_pending(&mut self,control:&mut crate::NativeRetirementDecodeControl<'_, '_>)->OwnedPoll{self.child.recover_pending(control)}
 fn advance_local(&mut self,source:&mut Option<FieldValue>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OwnedPoll{let poll=self.selected(source,body,effect);poison(&mut self.failed,&poll);poll}
 fn is_ready(&self)->bool{!self.closing&&!self.failed&&self.phase==8&&self.output.value.is_some()}
 fn take_into(&mut self,output:&mut Option<W::Output>,effect:&mut RetainedAllocationEffect<'_>)->OwnedTake{if !self.is_ready(){return done(effect,Err(invariant()))}move_into(&mut self.output.value,output,effect)}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.terminal_is_empty(){return Ok(Default::default())}if !self.closing{return Ok(metadata::<()>())}if !self.child.terminal_is_empty(){return self.child.close_demands(body).and_then(nested)}if !self.current.terminal_is_empty(){return self.current.close_demands(body)}if !self.child_output.terminal_is_empty(){return self.child_output.close_demands(body)}if self.backing.initialized(){return Ok(NativeOwnedStorage::<T>::box_demand())}if !self.boxed.terminal_is_empty(){return self.boxed.close_demands(body)}if self.backing.reserved(){return Ok(self.backing.release_demand())}if !self.output.terminal_is_empty(){return self.output.close_demands(body)}self.source.close_demands(body)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if self.terminal_is_empty(){return Ok(0)}if !self.closing{return Ok(1)}if !self.child.terminal_is_empty(){return self.child.close_work_demand(body)}if !self.current.terminal_is_empty(){return self.current.close_work_demand(body)}if !self.child_output.terminal_is_empty(){return self.child_output.close_work_demand(body)}if self.backing.initialized(){return Ok(self.backing.box_work_demand())}if !self.boxed.terminal_is_empty(){return self.boxed.close_work_demand(body)}if self.backing.reserved(){return Ok(self.backing.release_work_demand())}if !self.output.terminal_is_empty(){return self.output.close_work_demand(body)}self.source.close_work_demand(body)}
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OwnedClose{if self.terminal_is_empty(){return idle(effect)}let g=effect.grant();let d=match self.close_demands(g.maximum_copy_bytes){Ok(d)=>d,Err(error)=>return done(effect,Err(error.into()))};if !admits(effect,d){return idle(effect)}if !self.closing{return local_close(effect,d,||{self.closing=true;Ok(())})}if !self.child.terminal_is_empty(){let poll=self.child.close_step(&mut effect.nested(child_grant(g)));return settle(effect,poll)}if !self.current.terminal_is_empty(){return self.current.close_step(effect)}if !self.child_output.terminal_is_empty(){return self.child_output.close_step(effect)}if self.backing.initialized(){let poll=closing(physical(self.backing.take_box_into(&mut self.boxed.value,effect)));return settle(effect,poll)}if !self.boxed.terminal_is_empty(){return self.boxed.close_step(effect)}if self.backing.reserved(){let poll=closing(physical(RetainedWorkPoll::Complete(self.backing.release(effect))));return settle(effect,poll)}if !self.output.terminal_is_empty(){return self.output.close_step(effect)}self.source.close_step(effect)}
 fn terminal_is_empty(&self)->bool{self.child.terminal_is_empty()&&self.current.terminal_is_empty()&&self.child_output.terminal_is_empty()&&self.backing.terminal_is_empty()&&self.boxed.terminal_is_empty()&&self.output.terminal_is_empty()&&self.source.terminal_is_empty()}
}
/// 🧾️ A tagged-variants enum carried as one single-statement field selects its variant cursor by keyword and binds exactly that statement's record.
pub struct StatementReceiving<T:DslOwnedReceivingVariants>{source:OwnedSlot<FieldValue>,record:OwnedSlot<FieldValue>,child:Option<T::Cursor>,output:OwnedSlot<T>,phase:u8,closing:bool,failed:bool}

/// 🧱️ Receives one tagged statement inside its original paid Block allocation.
pub struct BlockStatementReceiving<T:DslOwnedReceivingVariants>{inner:OwnedSlot<FieldValue>,child:StatementReceiving<T>,output:OwnedSlot<T>,phase:u8,closing:bool,failed:bool}
impl<T:DslOwnedReceivingVariants>Default for BlockStatementReceiving<T>{fn default()->Self{Self{inner:Default::default(),child:Default::default(),output:Default::default(),phase:0,closing:false,failed:false}}}
impl<T:DslOwnedReceivingVariants>OwnedFieldReceiving<T> for BlockStatementReceiving<T>{
 fn demands(&self,source:&Option<FieldValue>,body:usize)->Result<RetirementDemand,ValueError>{if self.closing||self.failed{return Err(invariant())}match self.phase{
  0=>Ok(RetirementDemand{release_bytes:if matches!(source,Some(FieldValue::Block(_))){std::mem::size_of::<FieldValue>()}else{0},depth:1,..Default::default()}),
  1 if !self.child.is_ready()=>self.child.demands(&self.inner.value,body).and_then(nested),
  2 if self.output.value.is_none()=>nested(metadata::<T>()),
  3 if !self.child.terminal_is_empty()=>self.child.close_demands(body).and_then(nested),
  4=>Ok(Default::default()),_=>Ok(metadata::<()>())
 }}
 fn select_advance(&self,_:&Option<FieldValue>,body:usize,maximum_work_units:u64)->Result<OwnedAdvanceSelection,ValueError>{if self.closing||self.failed{return Err(invariant())}match self.phase{
  1 if !self.child.is_ready()=>self.child.select_advance(&self.inner.value,body,maximum_work_units),
  2 if self.output.value.is_none()=>Ok(OwnedAdvanceSelection::Local{work:self.child.take_work_demand()?}),
  3 if !self.child.terminal_is_empty()=>Ok(OwnedAdvanceSelection::Local{work:self.child.close_work_demand(body)?}),
  4=>Ok(OwnedAdvanceSelection::Local{work:0}),_=>Ok(OwnedAdvanceSelection::Local{work:1})
 }}
 fn advance_nested(&mut self,_:&mut Option<FieldValue>,native:&mut NativeDecodeControl<'_>,witness:OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,grant:RetainedCloneGrant)->OwnedPoll{if self.closing||self.failed||self.phase!=1||self.child.is_ready(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invariant().into()),work:0})}let poll=self.child.advance_nested(&mut self.inner.value,native,witness,body,maximum_work_units,child_grant(grant));poison(&mut self.failed,&poll);poll}
 fn recovery_pending(&self)->bool{self.child.recovery_pending()}
 fn recover_pending(&mut self,control:&mut NativeRetirementDecodeControl<'_, '_>)->OwnedPoll{self.child.recover_pending(control)}
 fn advance_local(&mut self,source:&mut Option<FieldValue>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OwnedPoll{
  if self.closing||self.failed{return done(effect,Err(invariant().into()))}if self.phase==4{return idle(effect)}
  let d=match self.demands(source,body){Ok(d)=>d,Err(error)=>return done(effect,Err(error.into()))};if !admits(effect,d){return idle(effect)}let grant=effect.grant();
  let poll=match self.phase{
   0=>{if !matches!(source,Some(FieldValue::Block(_))){return done(effect,Err(invalid().into()))}local(effect,d,||{let Some(FieldValue::Block(inner))=source.take()else{return Err(invariant())};let pointer=Box::into_raw(inner);let value=unsafe{pointer.read()};unsafe{std::alloc::dealloc(pointer.cast(),std::alloc::Layout::new::<FieldValue>())}*self.inner.value=Some(value);self.phase=1;Ok(())})},
   1 if !self.child.is_ready()=>{let poll=self.child.advance_local(&mut self.inner.value,body,&mut effect.nested(child_grant(grant)));settle(effect,poll)},
   1=>local(effect,d,||{self.phase=2;Ok(())}),
   2=>{let poll=self.child.take_into(&mut self.output.value,&mut effect.nested(child_grant(grant)));if self.output.value.is_some(){self.phase=3}settle(effect,normal(poll))},
   3 if !self.child.terminal_is_empty()=>{let poll=self.child.close_step(&mut effect.nested(child_grant(grant)));settle(effect,receiving(poll))},
   3=>local(effect,d,||{self.phase=4;Ok(())}),
   _=>done(effect,Err(invariant().into()))
  };poison(&mut self.failed,&poll);poll
 }
 fn is_ready(&self)->bool{!self.closing&&!self.failed&&self.phase==4&&self.output.value.is_some()}
 fn take_into(&mut self,output:&mut Option<T>,effect:&mut RetainedAllocationEffect<'_>)->OwnedTake{if !self.is_ready(){return done(effect,Err(invariant()))}move_into(&mut self.output.value,output,effect)}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.terminal_is_empty(){return Ok(Default::default())}if !self.closing{return Ok(metadata::<()>())}if !self.child.terminal_is_empty(){return self.child.close_demands(body).and_then(nested)}if !self.inner.terminal_is_empty(){return self.inner.close_demands(body)}self.output.close_demands(body)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if self.terminal_is_empty(){return Ok(0)}if !self.closing{return Ok(1)}if !self.child.terminal_is_empty(){return self.child.close_work_demand(body)}if !self.inner.terminal_is_empty(){return self.inner.close_work_demand(body)}self.output.close_work_demand(body)}
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OwnedClose{if self.terminal_is_empty(){return idle(effect)}let grant=effect.grant();let d=match self.close_demands(grant.maximum_copy_bytes){Ok(d)=>d,Err(error)=>return done(effect,Err(error.into()))};if !admits(effect,d){return idle(effect)}if !self.closing{return local_close(effect,d,||{self.closing=true;Ok(())})}if !self.child.terminal_is_empty(){let poll=self.child.close_step(&mut effect.nested(child_grant(grant)));return settle(effect,poll)}if !self.inner.terminal_is_empty(){return self.inner.close_step(effect)}self.output.close_step(effect)}
 fn terminal_is_empty(&self)->bool{self.child.terminal_is_empty()&&self.inner.terminal_is_empty()&&self.output.terminal_is_empty()}
}
impl<T:DslOwnedReceivingVariants>Default for StatementReceiving<T>{fn default()->Self{Self{source:Default::default(),record:Default::default(),child:None,output:Default::default(),phase:0,closing:false,failed:false}}}
impl<T:DslOwnedReceivingVariants>StatementReceiving<T>{
 fn selected(&mut self,source:&mut Option<FieldValue>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OwnedPoll{
  if self.closing||self.failed{return done(effect,Err(invariant().into()))}if self.phase==4{return idle(effect)}
  let d=match self.demands(source,body){Ok(d)=>d,Err(error)=>return done(effect,Err(error.into()))};if !admits(effect,d){return idle(effect)}
  let g=effect.grant();
  if self.phase==2{if let Some(child)=self.child.as_mut(){if !child.is_ready(){let poll=child.advance_local(&mut self.record.value,body,&mut effect.nested(child_grant(g)));return settle(effect,poll)}}}
  if self.phase==3{if let Some(child)=self.child.as_mut(){let poll=child.take_into(&mut self.output.value,&mut effect.nested(child_grant(g)));if self.output.value.is_some(){self.phase=4}return settle(effect,normal(poll))}}
  local(effect,d,||{match self.phase{
   0=>{let Some(FieldValue::Statements(list))=source.as_ref()else{return Err(invalid())};let[(keyword,_)]=list.as_slice()else{return Err(invalid())};self.child=Some(T::receiving_cursor(keyword)?);*self.source.value=source.take();self.phase=1;},
   1=>{let Some(FieldValue::Statements(list))=self.source.value.as_mut()else{return Err(invariant())};let [(_, record)] = list.as_mut_slice() else { return Err(invariant()); };*self.record.value=Some(FieldValue::Record(std::mem::take(record)));self.phase=2;},
   2=>self.phase=3,
   _=>return Err(invariant())}Ok(())})
 }
}
impl<T:DslOwnedReceivingVariants>OwnedFieldReceiving<T>for StatementReceiving<T>{
 fn demands(&self,_:&Option<FieldValue>,body:usize)->Result<RetirementDemand,ValueError>{if self.closing||self.failed{return Err(invariant())}match self.phase{2 if self.child.as_ref().is_some_and(|child|!child.is_ready())=>match self.child.as_ref(){Some(child)=>child.demands(&self.record.value,body).and_then(nested),None=>Err(invariant())},3=>nested(nested(metadata::<T>())?),4=>Ok(Default::default()),_=>Ok(metadata::<()>())}}
 fn select_advance(&self,_:&Option<FieldValue>,body:usize,maximum_work_units:u64)->Result<OwnedAdvanceSelection,ValueError>{if self.closing||self.failed{return Err(invariant())}let local=|work:u64|Ok(OwnedAdvanceSelection::Local{work});match(self.phase,self.child.as_ref()){(2,Some(child))if !child.is_ready()=>child.select_advance(&self.record.value,body,maximum_work_units),(3,Some(child))=>local(child.take_work_demand()?),(4,_)=>local(0),_=>local(1)}}
 fn advance_nested(&mut self,_:&mut Option<FieldValue>,native:&mut NativeDecodeControl<'_>,witness:OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,g:RetainedCloneGrant)->OwnedPoll{if self.failed||self.closing||self.phase!=2{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invariant().into()),work:0})}let Some(child)=self.child.as_mut()else{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invariant().into()),work:0})};if child.is_ready(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invariant().into()),work:0})}let poll=child.advance_nested(&mut self.record.value,native,witness,body,maximum_work_units,child_grant(g));poison(&mut self.failed,&poll);poll}
 fn recovery_pending(&self)->bool{self.child.as_ref().is_some_and(|child|child.recovery_pending())}
 fn recover_pending(&mut self,control:&mut crate::NativeRetirementDecodeControl<'_, '_>)->OwnedPoll{match self.child.as_mut(){Some(child)=>child.recover_pending(control),None=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invariant().into()),work:0})}}
 fn advance_local(&mut self,source:&mut Option<FieldValue>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OwnedPoll{
  batch(effect,|effect,first|{
   let body=if first{body}else{body.min(effect.grant().maximum_copy_bytes)};
   if !first{let units=effect.remaining_work_units().ok().filter(|units|*units!=0)?;if !matches!(self.select_advance(source,body,units),Ok(OwnedAdvanceSelection::Local{work})if work<=units){return None}}
   let poll=self.selected(source,body,effect);poison(&mut self.failed,&poll);Some(poll)
  })
 }
 fn is_ready(&self)->bool{!self.closing&&!self.failed&&self.phase==4&&self.output.value.is_some()}
 fn take_into(&mut self,output:&mut Option<T>,effect:&mut RetainedAllocationEffect<'_>)->OwnedTake{if !self.is_ready(){return done(effect,Err(invariant()))}move_into(&mut self.output.value,output,effect)}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.terminal_is_empty(){return Ok(Default::default())}if !self.closing{return Ok(metadata::<()>())}if !self.output.terminal_is_empty(){return self.output.close_demands(body)}if let Some(child)=&self.child{if !child.terminal_is_empty(){return child.close_demands(body).and_then(nested)}return Ok(metadata::<()>())}if !self.record.terminal_is_empty(){return self.record.close_demands(body)}self.source.close_demands(body)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if self.terminal_is_empty(){return Ok(0)}if !self.closing{return Ok(1)}if !self.output.terminal_is_empty(){return self.output.close_work_demand(body)}if let Some(child)=&self.child{if !child.terminal_is_empty(){return child.close_work_demand(body)}return Ok(1)}if !self.record.terminal_is_empty(){return self.record.close_work_demand(body)}self.source.close_work_demand(body)}
 fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OwnedClose{if self.terminal_is_empty(){return idle(effect)}let g=effect.grant();let d=match self.close_demands(g.maximum_copy_bytes){Ok(d)=>d,Err(error)=>return done(effect,Err(error.into()))};if !admits(effect,d){return idle(effect)}if !self.closing{return local_close(effect,d,||{self.closing=true;Ok(())})}if !self.output.terminal_is_empty(){return self.output.close_step(effect)}if let Some(child)=self.child.as_mut(){if !child.terminal_is_empty(){let poll=child.close_step(&mut effect.nested(child_grant(g)));return settle(effect,poll)}return local_close(effect,d,||{std::mem::forget(self.child.take());Ok(())})}if !self.record.terminal_is_empty(){return self.record.close_step(effect)}self.source.close_step(effect)}
 fn terminal_is_empty(&self)->bool{self.child.is_none()&&self.output.terminal_is_empty()&&self.record.terminal_is_empty()&&self.source.terminal_is_empty()}
}
