//! ⚠️ Semantic refusal rows are constructed from fixed diagnostic declarations and genuine target sources.
use semio_framework_replication_retained_field::{field::{Done,Flight,Reply},RetainedFieldPreparation,conclude,native_child,retained_mutation_demand_fits,retained_routed};
use semio_framework_replication_mutation::{MutationMessage,MUTATION_MESSAGE_ENTRY_BYTES};
use semio_framework_replication_mutation_messages::MutationMessageLedgerRetirement;
use semio_framework_diagnostic::{Severity,FaultCode};
use semio_framework_value::{OriginalRetirementFailure,OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneClose,RetainedCloneBinding,RetainedCloneRef,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
use std::mem::{size_of,ManuallyDrop};
use std::task::Poll;
use semio_framework_value_paged_text::paged_text::TextReadCursor;
pub use semio_framework_value_paged_text::paged_text::TextReadView;

/// 🧾️ Fixed diagnostic identity precedes inverse creation and any unpublished projection write.
#[derive(Clone,Copy)]
pub struct RetainedDiagnosticSpec{pub level:Severity,pub code:&'static str,pub message:RetainedDiagnosticMessage}

impl RetainedDiagnosticSpec{
 /// 🧾️ A fixed message is one static text part.
 pub const fn fixed(level:Severity,code:&'static str,message:&'static str)->Self{Self{level,code,message:RetainedDiagnosticMessage::text(message)}}
 /// 🧩️ A message built from up to `RETAINED_DIAGNOSTIC_PARTS` static texts and target references.
 pub const fn with_parts(level:Severity,code:&'static str,parts:&[RetainedDiagnosticPart])->Self{Self{level,code,message:RetainedDiagnosticMessage::parts(parts)}}
}

/// 📏️ The most parts one diagnostic message may have.
pub const RETAINED_DIAGNOSTIC_PARTS:usize=9;

/// 🧩️ A short fixed sequence of message parts; unused slots are empty texts that every write skips.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RetainedDiagnosticMessage{slots:[RetainedDiagnosticPart;RETAINED_DIAGNOSTIC_PARTS],length:usize}

impl RetainedDiagnosticMessage{
 /// 📝️ One static text part.
 pub const fn text(text:&'static str)->Self{let mut slots=[RetainedDiagnosticPart::Text("");RETAINED_DIAGNOSTIC_PARTS];slots[0]=RetainedDiagnosticPart::Text(text);Self{slots,length:1}}
 /// 🧩️ Copies the parts of one declaration; more than `RETAINED_DIAGNOSTIC_PARTS` is a declaration error caught at compile time of constants.
 pub const fn parts(parts:&[RetainedDiagnosticPart])->Self{assert!(parts.len()<=RETAINED_DIAGNOSTIC_PARTS,"diagnostic message has too many parts");let mut slots=[RetainedDiagnosticPart::Text("");RETAINED_DIAGNOSTIC_PARTS];let mut index=0;while index<parts.len(){slots[index]=parts[index];index+=1}Self{slots,length:parts.len()}}
 /// 🔎️ The parts in order.
 pub fn as_slice(&self)->&[RetainedDiagnosticPart]{&self.slots[..self.length]}
}

/// 🧩️ One message part is a static text, the text of one diagnostic target by index, the text of one detail by index (a target slot that is printed exactly as it is but is not part of the row's target list; a `Number` slot is a detail too), the decimal length of the target list, the decimal caller-given total, or the target list joined by `, `; the message is the concatenation of its parts.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RetainedDiagnosticPart{Text(&'static str),Target(usize),Detail(usize),ListCount,TotalCount,ListJoined}

/// 🏷️ Diagnostic addresses borrow original fields, finite declared literal targets, any text source, or one number printed exactly as Rust's `{}` prints an f64.
#[derive(Clone,Copy)]
pub enum RetainedDiagnosticTarget<'a>{Original(RetainedCloneRef<'a,String>),Literal(&'static str),Unsigned(RetainedCloneRef<'a,u32>),Text(TextReadView<'a>),Number(f64)}

/// 🧳️ Every original target, literal allocation and final row keeps typed closeable custody.
pub struct RetainedDiagnosticPreparation<const N:usize>{
 targets:[RetainedFieldPreparation<String>;N],target_kinds:[u8;N],integer_bindings:[Option<RetainedCloneBinding>;N],
 address:ManuallyDrop<Option<Vec<String>>>,
 list:ManuallyDrop<Option<Vec<String>>>,list_bytes:usize,counts:[Decimal;2],segment:usize,copy:TextCopy,
 code:ManuallyDrop<Option<String>>,
 text:ManuallyDrop<Option<String>>,
 rows:ManuallyDrop<Option<Vec<MutationMessage>>>,
 ledger:ManuallyDrop<Option<MutationMessageLedgerRetirement>>,
 retirement:RetainedCloneClose,
 literal:ManuallyDrop<Option<String>>,literal_offset:usize,part:usize,literal_source:Option<&'static str>,
 spec:Option<RetainedDiagnosticSpec>,
 phase:usize,close_target:usize,close_binding:usize,target_close_started:bool,
 closing:bool,
 transferred:bool,
 flight:Flight,
}

impl<const N:usize> Default for RetainedDiagnosticPreparation<N>{fn default()->Self{Self{targets:std::array::from_fn(|_|Default::default()),target_kinds:[0;N],integer_bindings:std::array::from_fn(|_|None),address:ManuallyDrop::new(None),list:ManuallyDrop::new(None),list_bytes:0,counts:Default::default(),segment:0,copy:Default::default(),code:ManuallyDrop::new(None),text:ManuallyDrop::new(None),rows:ManuallyDrop::new(None),ledger:ManuallyDrop::new(None),retirement:Default::default(),literal:ManuallyDrop::new(None),literal_offset:0,part:0,literal_source:None,spec:None,phase:0,close_target:0,close_binding:0,target_close_started:false,closing:false,transferred:false,flight:Default::default()}}}

impl<const N:usize> RetainedDiagnosticPreparation<N>{
 /// 📐️ Quotes one fixed diagnostic declaration capture before its text or target is inspected.
 pub fn start_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<RetainedDiagnosticSpec>()+size_of::<usize>(),depth:1,..Default::default()}}
 /// 🎟️ Captures only a bounded immutable diagnostic declaration under the original grant.
 pub fn start(&mut self,spec:RetainedDiagnosticSpec,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{
  if self.spec.is_some()||self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic already started or closing"));}
  let demand=Self::start_demand();if !retained_mutation_demand_fits(demand,grant){return Ok(Default::default());}
  Self::admit(spec,false)?;
  self.spec=Some(spec);Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
 }
 /// 🧮️ Quotes one declaration capture that also takes over a finished target list and its caller-given total.
 pub fn start_list_demand()->RetirementDemand{let mut demand=Self::start_demand();demand.copy_bytes+=size_of::<Vec<String>>()+2*size_of::<usize>();demand}
 /// 📥️ Captures the declaration and moves the finished target list in without allocation; a denied grant or a refused declaration leaves the list where it is.
 pub fn start_list(&mut self,spec:RetainedDiagnosticSpec,total:usize,targets:&mut RetainedDiagnosticList,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{
  if self.spec.is_some()||self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic already started or closing"));}
  let demand=Self::start_list_demand();if !retained_mutation_demand_fits(demand,grant){return Ok(Default::default());}
  if !targets.is_done(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic target list is not finished"));}
  Self::admit(spec,true)?;
  let(rows,bytes)=targets.hand_over().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic target list is not finished"))?;
  self.counts=[decimal(rows.len()),decimal(total)];self.list_bytes=bytes;*self.list=Some(rows);self.spec=Some(spec);Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
 }
 fn admit(spec:RetainedDiagnosticSpec,listed:bool)->Result<(),ValueError>{
  if spec.code.len()>MUTATION_MESSAGE_ENTRY_BYTES{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"semantic diagnostic declaration exceeds its owned row bound"));}
  let mut fixed=0usize;for part in spec.message.as_slice(){match *part{RetainedDiagnosticPart::Text(text)=>fixed=fixed.saturating_add(text.len()),RetainedDiagnosticPart::Target(_) if listed=>return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic with a target list prints its slots as details")),RetainedDiagnosticPart::Target(index)|RetainedDiagnosticPart::Detail(index)=>if index>=N{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic message part names a missing target"));},RetainedDiagnosticPart::ListCount|RetainedDiagnosticPart::TotalCount|RetainedDiagnosticPart::ListJoined=>if !listed{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic message part names a missing target list"));}}}
  if fixed>MUTATION_MESSAGE_ENTRY_BYTES{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"semantic diagnostic declaration exceeds its owned row bound"));}
  if listed&&(0..N).any(|index|!Self::is_detail(spec,index)){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic with a target list has a slot that is no detail"));}
  Ok(())
 }
 /// 📏️ Quotes one target field, literal, backing allocation or original ledger transfer.
 pub fn demand(&self,target:[RetainedCloneRef<'_,String>;N],body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{self.target_demand(target.map(RetainedDiagnosticTarget::Original),body,maximum_work_units)}
 /// 🎯️ Declared literal targets use the same original address and diagnostic row custody.
 pub fn target_demand(&self,target:[RetainedDiagnosticTarget<'_>;N],body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{
  let numbers=NumberTexts::<N>::new(&target);let target=numbers.resolve(target)?;
  if self.closing||self.transferred{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic not available for preparation"));}
  let spec=self.spec.ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic declaration missing"))?;
  if self.address.is_none()&&self.phase==0{return Ok(RetirementDemand{copy_bytes:size_of::<Vec<String>>(),capacity_bytes:N.checked_mul(size_of::<String>()).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"semantic target layout overflow"))?,depth:1,..Default::default()});}
  if self.phase<N{
   let kind=match target[self.phase]{RetainedDiagnosticTarget::Original(_)=>1,RetainedDiagnosticTarget::Literal(_)=>2,RetainedDiagnosticTarget::Unsigned(_)=>3,RetainedDiagnosticTarget::Text(_)|RetainedDiagnosticTarget::Number(_)=>4};if self.target_kinds[self.phase]!=0&&self.target_kinds[self.phase]!=kind{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic target authority kind changed"));}
   if let RetainedDiagnosticTarget::Unsigned(source)=target[self.phase]{
    source.check_binding(&self.integer_bindings[self.phase])?;
    if self.integer_bindings[self.phase].is_none(){return Ok(RetirementDemand{copy_bytes:source.binding_copy_bytes()+1,depth:1,..Default::default()});}
    return Ok(unsigned_demand(*source.get(),self.literal.is_some()));
   }
   if let RetainedDiagnosticTarget::Literal(literal)=target[self.phase]{
    if self.literal_source.is_some_and(|source|!std::ptr::eq(source,literal)){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic literal target authority changed"));}
    if literal.len()>MUTATION_MESSAGE_ENTRY_BYTES{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"semantic literal target exceeds row bound"));}
    let fixed=size_of::<String>()*2+size_of::<usize>()+size_of::<Option<&'static str>>()+size_of::<u8>();return Ok(if self.literal.is_none(){RetirementDemand{copy_bytes:fixed,capacity_bytes:literal.len(),depth:1,..Default::default()}}else{let work=usize::try_from(maximum_work_units.saturating_sub(1)).unwrap_or(usize::MAX);let count=literal.len().saturating_sub(self.literal_offset).min(body).min(2048).min(work);let mut end=self.literal_offset+count;while end>self.literal_offset&&!literal.is_char_boundary(end){end-=1;}RetirementDemand{copy_bytes:fixed+end-self.literal_offset,depth:1,..Default::default()}});
   }
   if let RetainedDiagnosticTarget::Text(view)=target[self.phase]{
    if self.literal.is_none(){return Ok(RetirementDemand{copy_bytes:TARGET_FIXED,capacity_bytes:view.len(),depth:1,..Default::default()});}
    self.copy.check(view)?;return Ok(RetirementDemand{copy_bytes:TARGET_FIXED+self.copy.window(view,body,maximum_work_units),depth:1,..Default::default()});
   }
   if self.literal_source.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic literal target cannot switch to an original"));}
   let RetainedDiagnosticTarget::Original(source)=target[self.phase]else{unreachable!()};let field=&self.targets[self.phase];
   if field.value().is_some(){let mut demand=field.exchange_demand()?;demand.copy_bytes+=size_of::<String>()+size_of::<u8>();return Ok(demand);}
   let mut d=field.demand(source,body,maximum_work_units.saturating_sub(1))?;d.copy_bytes+=1;return Ok(d);
  }
  if self.phase==N{return Ok(diagnostic_text_demand(spec.code,self.literal_offset,self.code.is_some(),body,maximum_work_units));}
  if self.phase==N+1{return self.message_demand(spec,body,maximum_work_units);}
  if self.phase==N+2{return Ok(RetirementDemand{copy_bytes:size_of::<Vec<MutationMessage>>(),capacity_bytes:size_of::<MutationMessage>(),depth:1,..Default::default()});}
  if self.phase==N+3{return Ok(RetirementDemand{copy_bytes:size_of::<MutationMessage>()+size_of::<MutationMessageLedgerRetirement>(),release_bytes:self.listed_address_release(),depth:1,..Default::default()});}
  Ok(RetirementDemand{copy_bytes:size_of::<Vec<MutationMessage>>(),depth:1,..Default::default()})
 }
 /// ▶️ Builds only the admitted next original child and retains custody before validating actual receipts.
 pub fn advance_work_demand(&self,target:[RetainedCloneRef<'_,String>;N],body:usize,maximum_work_units:u64)->Result<u64,ValueError>{self.advance_targets_work_demand(target.map(RetainedDiagnosticTarget::Original),body,maximum_work_units)}
 /// ⛽️ Quotes the selected original target, bounded text segment or owned row handoff.
 pub fn advance_targets_work_demand(&self,target:[RetainedDiagnosticTarget<'_>;N],body:usize,maximum_work_units:u64)->Result<u64,ValueError>{let numbers=NumberTexts::<N>::new(&target);let target=numbers.resolve(target)?;let demand=self.target_demand(target,body,maximum_work_units)?;if maximum_work_units==0{return Ok(0)}let work=if self.address.is_none()&&self.phase==0{1}else if self.phase<N{match target[self.phase]{RetainedDiagnosticTarget::Original(source)=>{let field=&self.targets[self.phase];if field.value().is_some(){2}else{let child=field.advance_work_demand(source,body,maximum_work_units.saturating_sub(1))?;if child==0{return Ok(0)}child.checked_add(1).ok_or_else(||ValueError::invariant("diagnostic target work overflow"))?}},RetainedDiagnosticTarget::Literal(literal)=>{if self.literal.is_none()||self.literal_offset==literal.len(){2}else{let bytes=demand.copy_bytes-(size_of::<String>()*2+size_of::<usize>()+size_of::<Option<&'static str>>()+size_of::<u8>());if bytes==0{return Ok(0)}1+bytes as u64}},RetainedDiagnosticTarget::Text(view)=>{if self.literal.is_none()||self.copy.offset==view.len(){2}else{let bytes=demand.copy_bytes-TARGET_FIXED;if bytes==0{return Ok(0)}1+bytes as u64}},RetainedDiagnosticTarget::Number(_)=>return Err(ValueError::invariant("diagnostic number target was not resolved")),RetainedDiagnosticTarget::Unsigned(source)=>{if self.integer_bindings[self.phase].is_none()||self.literal.is_some(){2}else{let digits=if *source.get()==0{1}else{source.get().ilog10() as u64+1};2+2*digits}}}}else if self.phase==N{if self.code.is_some(){let bytes=demand.copy_bytes-size_of::<String>();if bytes==0&&self.literal_offset<self.spec.expect("started diagnostic").code.len(){return Ok(0)}1+bytes as u64}else{1}}else if self.phase==N+1{if self.text.is_some(){let bytes=demand.copy_bytes-size_of::<String>();if bytes==0&&self.spec.expect("started diagnostic").message.as_slice().get(self.part).is_some(){return Ok(0)}1+bytes as u64}else{1}}else{u64::from(self.phase<=N+3)};Ok(if work<=maximum_work_units{work}else{0})}
 pub fn advance_into<'r>(&mut self,target:[RetainedCloneRef<'_,String>;N],body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.advance_targets_reply(target.map(RetainedDiagnosticTarget::Original),body,maximum_work_units,effect,reply,false)}
 /// 🔁️ Recovers the same pending target field action.
 pub fn recover_advance_into<'r>(&mut self,target:[RetainedCloneRef<'_,String>;N],body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.advance_targets_reply(target.map(RetainedDiagnosticTarget::Original),body,maximum_work_units,effect,reply,true)}
 pub fn advance_targets_into<'r>(&mut self,target:[RetainedDiagnosticTarget<'_>;N],body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.advance_targets_reply(target,body,maximum_work_units,effect,reply,false)}
 pub fn recover_advance_targets_into<'r>(&mut self,target:[RetainedDiagnosticTarget<'_>;N],body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.advance_targets_reply(target,body,maximum_work_units,effect,reply,true)}
 fn target_advance(&mut self,source:RetainedCloneRef<'_,String>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,work:&mut u128,recover:bool)->Result<RetainedCloneStep,RetirementPollExit>{
  let grant=effect.grant();let phase=self.phase;let mut spent:u128=0;let field=&mut self.targets[phase];
  let result=retained_routed!(self.flight,effect,recover,1,body,maximum_work_units,None,spent,|r| field.advance_into(source,body,maximum_work_units-1,&mut effect.nested(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-1,..grant}),r),field.recover_advance_into(source,body,maximum_work_units-1,&mut effect.nested(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-1,..grant}),r));
  *work+=spent;let step=result.map_err(|error|{let mut p=error.retained_progress();p.copied_bytes=p.copied_bytes.saturating_add(1);error.with_retained_progress(p)})?;let mut p=step.progress();p.copied_bytes+=1;p.copied_items=p.copied_items.max(1);Ok(RetainedCloneStep::Progress(p))
 }
 /// 🏹️ Literal and original address fragments share one bounded publication owner.
 fn advance_targets_reply<'r>(&mut self,target:[RetainedDiagnosticTarget<'_>;N],body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;let numbers=NumberTexts::<N>::new(&target);let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
  let target=numbers.resolve(target)?;
  if recover{let RetainedDiagnosticTarget::Original(source)=*target.get(self.phase).ok_or_else(||ValueError::invariant("diagnostic recovery lost its target"))?else{return Err(ValueError::invariant("diagnostic recovery lost its original target").into())};return self.target_advance(source,body,maximum_work_units,effect,&mut work,true)}
  if !self.flight.idle(){return Err(ValueError::invariant("semantic diagnostic requires recovery").into())}
  let selected=self.advance_targets_work_demand(target,body,maximum_work_units)?;if selected==0{return Ok(if self.phase>=N+4{RetainedCloneStep::Complete(Default::default())}else{RetainedCloneStep::Progress(Default::default())})}let demand=self.target_demand(target,body,maximum_work_units)?;if !retained_mutation_demand_fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()));}
  let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};work=1;
  if self.address.is_none()&&self.phase==0{let mut address=Vec::new();address.try_reserve_exact(N).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic target allocation refused"))?;progress.retained_capacity_bytes=address.capacity()*size_of::<String>();*self.address=Some(address);return self.receipt(progress,grant,false).map_err(Into::into);}
  if self.phase<N{
   self.target_kinds[self.phase]=match target[self.phase]{RetainedDiagnosticTarget::Original(_)=>1,RetainedDiagnosticTarget::Literal(_)=>2,RetainedDiagnosticTarget::Unsigned(_)=>3,RetainedDiagnosticTarget::Text(_)|RetainedDiagnosticTarget::Number(_)=>4};
   if let RetainedDiagnosticTarget::Unsigned(source)=target[self.phase]{
    if self.integer_bindings[self.phase].is_none(){let turn=source.bind(&mut self.integer_bindings[self.phase],&mut effect.nested(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-1,..grant}));work+=turn.work;let mut p=turn.result.map_err(|error|{let mut p=error.retained_progress();p.copied_items=p.copied_items.max(1);p.copied_bytes=p.copied_bytes.saturating_add(1);semio_framework_value::OriginalRetirementFailure::from(error.with_retained_progress(p))})?.ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original unsigned target binding omitted its capture").with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()}))?;p.copied_bytes+=1;return self.receipt(p,grant,false).map_err(Into::into);}
    if self.literal.is_none(){let(digits,start)=unsigned_digits(*source.get());work+=(10-start) as u128;let text=std::str::from_utf8(&digits[start..]).map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"native unsigned decimal digits are invalid"))?;let mut value=String::new();work+=1;value.try_reserve_exact(text.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic numeric target allocation refused").with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()}))?;value.push_str(text);work+=text.len() as u128;progress.retained_capacity_bytes=value.capacity();*self.literal=Some(value);return self.receipt(progress,grant,false).map_err(Into::into);}
    work+=1;self.address.as_mut().expect("admitted numeric target backing").push(self.literal.take().expect("original paid decimal target"));self.phase+=1;return self.receipt(progress,grant,false).map_err(Into::into);
   }
   if let RetainedDiagnosticTarget::Literal(literal)=target[self.phase]{
    if self.literal.is_none(){let mut value=String::new();work+=1;value.try_reserve_exact(literal.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"semantic literal target reservation failed").with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()}))?;progress.retained_capacity_bytes=value.capacity();*self.literal=Some(value);self.literal_source=Some(literal);return self.receipt(progress,grant,false).map_err(Into::into);}
    let fixed=size_of::<String>()*2+size_of::<usize>()+size_of::<Option<&'static str>>()+size_of::<u8>();let count=demand.copy_bytes-fixed;
    if self.literal_offset<literal.len(){if count==0{return Ok(RetainedCloneStep::Progress(Default::default()));}let end=self.literal_offset+count;self.literal.as_mut().unwrap().push_str(&literal[self.literal_offset..end]);work+=count as u128;self.literal_offset=end;}else{work+=1;self.address.as_mut().unwrap().push(self.literal.take().unwrap());self.literal_offset=0;self.literal_source=None;self.phase+=1;}return self.receipt(progress,grant,false).map_err(Into::into);
   }
   if let RetainedDiagnosticTarget::Text(view)=target[self.phase]{
    if self.literal.is_none(){let mut value=String::new();work+=1;value.try_reserve_exact(view.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"semantic text target reservation failed").with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()}))?;progress.retained_capacity_bytes=value.capacity();*self.literal=Some(value);self.copy=TextCopy{length:view.len(),..Default::default()};return self.receipt(progress,grant,false).map_err(Into::into);}
    if self.copy.offset<view.len(){let count=demand.copy_bytes-TARGET_FIXED;if count==0{return Ok(RetainedCloneStep::Progress(Default::default()));}work+=self.copy.step(view,count,self.literal.as_mut().unwrap())? as u128;}else{self.copy.finish()?;work+=1;self.address.as_mut().unwrap().push(self.literal.take().unwrap());self.copy=Default::default();self.phase+=1;}
    return self.receipt(progress,grant,false).map_err(Into::into);
   }
   let RetainedDiagnosticTarget::Original(source)=target[self.phase]else{unreachable!()};let field=&mut self.targets[self.phase];
   if field.value().is_some(){let mut value=None;let step=native_child(effect,&mut work,|e,r|field.take_into(&mut value,&mut e.nested(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<String>()-1,..grant}),r))??;let mut receipt=step.progress();let Some(value)=value else{return Ok(RetainedCloneStep::Progress(receipt))};self.address.as_mut().expect("admitted semantic target backing").push(value);receipt.copied_bytes+=size_of::<String>()+1;self.phase+=1;return self.receipt(receipt,grant,false).map_err(Into::into);}
   return self.target_advance(source,body,maximum_work_units,effect,&mut work,false);
  }
  let spec=self.spec.expect("started diagnostic");
  if self.phase==N{if self.code.is_none(){let mut code=String::new();code.try_reserve_exact(spec.code.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic code allocation refused"))?;progress.retained_capacity_bytes=code.capacity();*self.code=Some(code);}else if self.literal_offset<spec.code.len(){let count=demand.copy_bytes-size_of::<String>();if count==0{work=0;return Ok(RetainedCloneStep::Progress(Default::default()))}let end=self.literal_offset+count;self.code.as_mut().unwrap().push_str(&spec.code[self.literal_offset..end]);work+=count as u128;self.literal_offset=end;}else{self.literal_offset=0;self.phase+=1;}return self.receipt(progress,grant,false).map_err(Into::into);}
  if self.phase==N+1{if self.text.is_none(){let mut text=String::new();text.try_reserve_exact(self.message_length(spec)?).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic message allocation refused"))?;progress.retained_capacity_bytes=text.capacity();*self.text=Some(text);self.part=0;self.segment=0;self.literal_offset=0;self.settle_message(spec);}else if let Some(part)=spec.message.as_slice().get(self.part).copied(){let count=demand.copy_bytes-size_of::<String>();if count==0{work=0;return Ok(RetainedCloneStep::Progress(Default::default()))}let end=self.literal_offset+count;let piece=&segment_text(part,self.segment,&self.address,&self.list,&self.counts)[self.literal_offset..end];self.text.as_mut().unwrap().push_str(piece);work+=count as u128;self.literal_offset=end;self.settle_message(spec);}else{self.literal_offset=0;self.part=0;self.segment=0;progress.released_bytes=self.drop_details(spec);self.phase+=1;}return self.receipt(progress,grant,false).map_err(Into::into);}
  if self.phase==N+2{let mut rows=Vec::new();rows.try_reserve_exact(1).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic row allocation refused"))?;progress.retained_capacity_bytes=rows.capacity()*size_of::<MutationMessage>();*self.rows=Some(rows);self.phase+=1;return self.receipt(progress,grant,false).map_err(Into::into);}
  if self.phase==N+3{
   progress.released_bytes=self.listed_address_release();
   self.rows.as_mut().expect("admitted diagnostic row slot").push(MutationMessage{level:spec.level,code:FaultCode(self.code.take().expect("owned diagnostic code")),message:self.text.take().expect("owned diagnostic text"),target:match self.list.take(){Some(list)=>{self.address.take();list},None=>self.address.take().expect("owned original target")},op_index:None});
   *self.ledger=Some(MutationMessageLedgerRetirement::new(String::new(),self.rows.take().expect("original message rows")));self.phase+=1;return self.receipt(progress,grant,true).map_err(Into::into);
  }
  work=0;Ok(RetainedCloneStep::Complete(Default::default()))
 })();if let Ok(step)=&result{let allocated=step.progress().retained_capacity_bytes;if allocated!=0&&effect.actual().is_none(){*effect.actual()=Some(allocated)}}conclude(effect,base,result,work,|step|step.progress(),reply)}
 /// 📤️ Transfers original semantic diagnostics once after the whole constructor receipt is admitted.
 pub fn take_work_demand(&self)->Result<u64,ValueError>{if self.phase!=N+4||self.closing||self.transferred{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostics not ready for original transfer"))}Ok(1)}
 /// 📐️ Quotes moving the finished message into a caller list: the caller's slot copy, the row vector's capacity back to the allocator.
 pub fn take_into_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Vec<MutationMessage>>()+size_of::<MutationMessage>(),release_bytes:size_of::<MutationMessage>(),depth:1,..Default::default()}}
 /// 📥️ Moves the one finished message into spare capacity of the caller's list with the freed row vector accounted in the receipt; a denied grant changes nothing and a list without a spare slot is refused without any effect.
 pub fn take_into(&mut self,into:&mut Vec<MutationMessage>,grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<Option<RetainedCloneProgress>,semio_framework_value::OriginalRetirementFailure>{
  let demand=Self::take_into_demand();
  if !retained_mutation_demand_fits(demand,grant){return semio_framework_value::RetainedWorkOutcome{result:Ok(None),work:0}}
  if into.len()==into.capacity(){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"caller message list has no spare slot").into()),work:0}}
  let taken=self.take(RetainedCloneGrant{maximum_release_bytes:0,maximum_copy_bytes:size_of::<Vec<MutationMessage>>(),..grant});
  let result=taken.result.map(|rows|rows.map(|(mut rows,mut progress)|{let released=rows.capacity()*size_of::<MutationMessage>();if let Some(message)=rows.pop(){into.push(message)}drop(rows);progress.copied_bytes+=size_of::<MutationMessage>();progress.released_bytes+=released;progress}));
  semio_framework_value::RetainedWorkOutcome{result,work:taken.work}
 }
 pub fn take(&mut self,grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<Option<(Vec<MutationMessage>,RetainedCloneProgress)>,semio_framework_value::OriginalRetirementFailure>{let mut work=0;let result:Result<_,semio_framework_value::OriginalRetirementFailure>=(||{
  self.take_work_demand()?;let result=self.ledger.as_mut().expect("original diagnostic ledger").take_messages_controlled(grant)?;if result.is_some(){work=1;self.transferred=true;}Ok(result)
 })();semio_framework_value::RetainedWorkOutcome{result,work}}
 /// 🛑️ Starts irreversible cleanup of every prepared literal and original target alias.
 pub fn begin_close(&mut self){self.closing=true;}
 /// ♻️ Quotes one typed target, partial text or original ledger child without an ordinary drop.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.close_target<N{let target=&self.targets[self.close_target];if target.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<usize>()+size_of::<bool>(),depth:1,..Default::default()})}if !self.target_close_started{return Ok(RetirementDemand{copy_bytes:3*size_of::<bool>(),depth:1,..Default::default()})}return target.close_demand(body);}
  if self.close_binding<N{let binding=&self.integer_bindings[self.close_binding];if binding.is_none(){return Ok(RetirementDemand{copy_bytes:size_of::<usize>(),depth:1,..Default::default()})}return RetainedCloneBinding::close_demand(binding,body);}
  if !self.retirement.is_empty(){return self.retirement.demands(body);}
  if self.literal.is_some(){return self.retirement.next_owner_demands::<String>(true,&None,body);}
  if self.address.is_some()||self.list.is_some(){return Ok(self.retirement.next_owner_demands::<Vec<String>>(true,&None,body)?);}
  if self.code.is_some()||self.text.is_some(){return Ok(self.retirement.next_owner_demands::<String>(true,&None,body)?);}
  if self.rows.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<MutationMessageLedgerRetirement>()+size_of::<Vec<MutationMessage>>(),depth:1,..Default::default()});}
  if let Some(ledger)=self.ledger.as_ref(){return Ok(RetirementDemand{copy_bytes:ledger.next_copy_byte_demand(),capacity_bytes:ledger.next_capacity_byte_demand(body)?,release_bytes:ledger.next_release_byte_demand()?,depth:ledger.next_depth_demand()?});}
  Ok(Default::default())
 }
 /// 🪜️ Closes partial construction and original diagnostic custody on their exact admitted frontier.
 /// ⛽️ Quotes each inspected fixed target slot and the selected original child.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic closure not started"))}self.close_demand(body)?;if self.close_target<N{let target=&self.targets[self.close_target];return if target.terminal_is_empty()||!self.target_close_started{Ok(1)}else{target.close_work_demand(body)}}if self.close_binding<N{let binding=&self.integer_bindings[self.close_binding];return if binding.is_none(){Ok(1)}else{RetainedCloneBinding::close_work_demand(binding,body)}}if !self.retirement.is_empty(){return self.retirement.next_owner_work::<Vec<String>>(false,&None,body)}if self.literal.is_some(){return self.retirement.next_owner_work::<String>(true,&None,body)}if self.address.is_some()||self.list.is_some(){return self.retirement.next_owner_work::<Vec<String>>(true,&None,body)}if self.code.is_some()||self.text.is_some(){return self.retirement.next_owner_work::<String>(true,&None,body)}Ok(u64::from(self.rows.is_some()||self.ledger.is_some()))}
 /// 👶️ Reports that the selected child Birth must run on the original controller first.
 pub fn requires_original_birth(&self)->bool{if !self.closing||!self.flight.idle(){return false}if self.close_target<N{let t=&self.targets[self.close_target];return !t.terminal_is_empty()&&self.target_close_started&&t.requires_original_birth()}self.close_binding>=N&&!self.retirement.is_empty()&&self.retirement.requires_original_birth()}
 /// 🪪️ Reports that the selected child close needs the original controller loan.
 pub fn requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}if self.close_target<N{let t=&self.targets[self.close_target];return !t.terminal_is_empty()&&self.target_close_started&&t.requires_original_control()}self.close_binding>=N&&!self.retirement.is_empty()&&self.retirement.requires_original_control()}
 /// 👶️ Continues the selected child Birth on the original controller.
 pub fn close_original_birth_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->semio_framework_value::OriginalRetirementPoll{
  if !self.requires_original_birth(){return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("diagnostic Birth is not selected").into()),work:0})}
  if self.close_target<N{return self.targets[self.close_target].close_original_birth_step(original,grant)}
  self.retirement.step_original_birth(original,grant)
 }
 pub fn close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close_reply(None,body,effect,reply,false)}
 pub fn recover_close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close_reply(None,body,effect,reply,true)}
 pub fn close_original_into<'r>(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close_reply(Some(original),body,effect,reply,false)}
 pub fn recover_close_original_into<'r>(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close_reply(Some(original),body,effect,reply,true)}
 fn close_reply<'r>(&mut self,mut original:Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
  if !self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic closure not started").into());}
  let mut route:u8=0;
  if recover{route=self.flight.route().ok_or_else(||ValueError::invariant("diagnostic close has no original action"))?;}else{
   if !self.flight.idle(){return Err(ValueError::invariant("diagnostic close requires recovery").into())}
   let demand=self.close_demand(body)?;if !retained_mutation_demand_fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()));}
   if self.requires_original_birth(){return Err(ValueError::invariant("diagnostic Birth must settle before effect").into())}
   if self.requires_original_control()&&original.is_none(){return Err(ValueError::invariant("diagnostic close requires original controller").into())}
   if self.close_target<N{let target=&mut self.targets[self.close_target];if target.terminal_is_empty(){work=1;self.close_target+=1;self.target_close_started=false;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}if !self.target_close_started{let turn=target.begin_close_folded_paid(effect);work+=turn.work;turn.result?;if turn.work==0{return Ok(RetainedCloneStep::Progress(Default::default()))}self.target_close_started=true;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}route=if target.requires_original_control(){2}else{1};}
   else if self.close_binding<N{let binding=&mut self.integer_bindings[self.close_binding];if binding.is_none(){work=1;self.close_binding+=1;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}let turn=RetirementPollExit::settled(RetainedCloneBinding::close_one(binding,body,effect))?;work=turn.work;return Ok(RetainedCloneStep::Progress(turn.result?.progress()));}
   else if !self.retirement.is_empty(){route=if self.retirement.requires_original_control(){5}else{4};}
   else{
    macro_rules! begin{($slot:ident)=>{{let turn=self.retirement.begin_granted(&mut self.$slot,effect);work+=turn.work;if let Some(step)=turn.result?{return Ok(RetainedCloneStep::Progress(step.progress()));}}};}
    begin!(literal);begin!(address);begin!(list);begin!(code);begin!(text);
    if let Some(rows)=self.rows.take(){work+=1;*self.ledger=Some(MutationMessageLedgerRetirement::new(String::new(),rows));return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
    if let Some(ledger)=self.ledger.as_mut(){let turn=ledger.close_step(grant);work+=u128::from(ledger.last_turn_work());let step=turn?;if ledger.terminal_is_empty(){*self.ledger=None;}return Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())});}
    return Ok(RetainedCloneStep::Complete(Default::default()));
   }
  }
  let target=self.close_target;let loan=if matches!(route,2|5){original.as_deref_mut()}else{None};
  let step=retained_routed!(self.flight,effect,recover,route,body,0,loan,work,|r| match route{
   1=>self.targets[target].close_into(body,effect,r),
   2=>self.targets[target].close_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("diagnostic original controller missing"))?,body,effect,r),
   4=>self.retirement.step_into(body,effect,r),
   5=>self.retirement.step_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("diagnostic original controller missing"))?,body,effect,r),
   _=>Err(ValueError::invariant("diagnostic close route changed"))},
   match route{
   1=>self.targets[target].recover_close_into(body,effect,r),
   2=>self.targets[target].recover_close_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("diagnostic original controller missing"))?,body,effect,r),
   4=>self.retirement.recover_step_into(body,effect,r),
   5=>self.retirement.recover_step_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("diagnostic original controller missing"))?,body,effect,r),
   _=>Err(ValueError::invariant("diagnostic close route changed"))})?;
  Ok(RetainedCloneStep::Progress(step.progress()))
 })();conclude(effect,base,result,work,|step|step.progress(),reply)}
 /// 🫙️ No diagnostic row, partial allocation or original target alias remains.
 pub fn terminal_is_empty(&self)->bool{(if self.closing{self.close_target==N&&self.close_binding==N}else{self.targets.iter().all(RetainedFieldPreparation::terminal_is_empty)&&self.integer_bindings.iter().all(Option::is_none)})&&self.owns_nothing_else()}
 /// 🌱️ Reports a preparation that never took anything on: it is not closing and its fields and bindings are untouched, so it drops without any close turn.
 pub fn is_unstarted(&self)->bool{!self.closing&&self.targets.iter().all(RetainedFieldPreparation::is_pristine)&&self.integer_bindings.iter().all(Option::is_none)&&self.owns_nothing_else()}
 fn owns_nothing_else(&self)->bool{self.literal.is_none()&&self.address.is_none()&&self.list.is_none()&&self.code.is_none()&&self.text.is_none()&&self.rows.is_none()&&self.ledger.is_none()&&self.retirement.is_empty()&&self.flight.idle()}
 fn receipt(&self,progress:RetainedCloneProgress,grant:RetainedCloneGrant,complete:bool)->Result<RetainedCloneStep,ValueError>{if !progress.fits(grant){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic actual construction exceeded original admission").with_retained_progress(progress));}Ok(if complete{RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})}
}
impl<const N:usize> Drop for RetainedDiagnosticPreparation<N>{fn drop(&mut self){let empty=self.terminal_is_empty()||self.is_unstarted();assert!(std::thread::panicking()||empty,"semantic diagnostic requires complete original typed closure");if empty{unsafe{ManuallyDrop::drop(&mut self.literal);ManuallyDrop::drop(&mut self.address);ManuallyDrop::drop(&mut self.list);ManuallyDrop::drop(&mut self.code);ManuallyDrop::drop(&mut self.text);ManuallyDrop::drop(&mut self.rows);ManuallyDrop::drop(&mut self.ledger);}}}}

fn unsigned_digits(mut value:u32)->([u8;10],usize){let mut digits=[0u8;10];let mut start=10;loop{start-=1;digits[start]=b'0'+(value%10)as u8;value/=10;if value==0{return(digits,start);}}}
impl<const N:usize> RetainedDiagnosticPreparation<N>{
 fn list_length(&self)->usize{self.list.as_ref().map_or(0,Vec::len)}
 fn segments(&self,part:RetainedDiagnosticPart)->usize{match part{RetainedDiagnosticPart::ListJoined=>self.list_length().saturating_mul(2).saturating_sub(1),_=>1}}
 fn message_length(&self,spec:RetainedDiagnosticSpec)->Result<usize,ValueError>{let mut total=0usize;let mut listed=false;for part in spec.message.as_slice(){total=total.saturating_add(match *part{RetainedDiagnosticPart::ListJoined=>{listed=true;self.list_bytes.saturating_add(2*self.list_length().saturating_sub(1))},part=>segment_text(part,0,&self.address,&self.list,&self.counts).len()})}if !listed&&total>MUTATION_MESSAGE_ENTRY_BYTES{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"semantic diagnostic message exceeds its owned row bound"))}Ok(total)}
 /// 🧹️ Whether the message prints target slot `index` as a detail, so the row's target list leaves it out.
 fn is_detail(spec:RetainedDiagnosticSpec,index:usize)->bool{spec.message.as_slice().contains(&RetainedDiagnosticPart::Detail(index))}
 /// 📏️ The bytes the detail strings give back once the message is complete.
 fn detail_capacity(&self,spec:RetainedDiagnosticSpec)->usize{self.address.as_ref().map_or(0,|address|address.iter().enumerate().filter(|(index,_)|Self::is_detail(spec,*index)).map(|(_,text)|text.capacity()).sum())}
 /// 🗑️ Drops the detail strings in place and reports the bytes returned.
 fn drop_details(&mut self,spec:RetainedDiagnosticSpec)->usize{let mut released=0;let mut index=0;if let Some(address)=self.address.as_mut(){address.retain(|text|{let keep=!Self::is_detail(spec,index);index+=1;if !keep{released+=text.capacity()}keep})}released}
 /// 📏️ The bytes of the slot vector that a target list replaces in the row.
 fn listed_address_release(&self)->usize{if self.list.is_some(){self.address.as_ref().map_or(0,|address|address.capacity()*size_of::<String>())}else{0}}
 fn settle_message(&mut self,spec:RetainedDiagnosticSpec){while let Some(part)=spec.message.as_slice().get(self.part).copied(){if self.segment>=self.segments(part){self.part+=1;self.segment=0;self.literal_offset=0}else if self.literal_offset>=segment_text(part,self.segment,&self.address,&self.list,&self.counts).len(){self.segment+=1;self.literal_offset=0}else{return}}}
 fn message_demand(&self,spec:RetainedDiagnosticSpec,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{
  let fixed=size_of::<String>();
  if self.text.is_none(){return Ok(RetirementDemand{copy_bytes:fixed,capacity_bytes:self.message_length(spec)?,depth:1,..Default::default()})}
  let Some(part)=spec.message.as_slice().get(self.part).copied()else{return Ok(RetirementDemand{copy_bytes:fixed,release_bytes:self.detail_capacity(spec),depth:1,..Default::default()})};
  Ok(diagnostic_text_demand(segment_text(part,self.segment,&self.address,&self.list,&self.counts),self.literal_offset,true,body,maximum_work_units))
 }
}
fn diagnostic_text_demand(text:&str,offset:usize,prepared:bool,body:usize,maximum_work_units:u64)->RetirementDemand{let fixed=size_of::<String>();if !prepared{return RetirementDemand{copy_bytes:fixed,capacity_bytes:text.len(),depth:1,..Default::default()}}let work=usize::try_from(maximum_work_units.saturating_sub(1)).unwrap_or(usize::MAX);let count=text.len().saturating_sub(offset).min(body).min(2048).min(work);let mut end=offset+count;while end>offset&&!text.is_char_boundary(end){end-=1;}if end==offset&&count>0{end+=text[offset..].chars().next().map_or(0,char::len_utf8)}RetirementDemand{copy_bytes:fixed+end-offset,depth:1,..Default::default()}}
fn unsigned_demand(value:u32,prepared:bool)->RetirementDemand{let length=if value==0{1}else{value.ilog10()as usize+1};RetirementDemand{copy_bytes:2*size_of::<String>()+2*size_of::<Option<String>>()+2*size_of::<usize>()+1+if prepared{0}else{20+2*size_of::<u32>()+length},capacity_bytes:if prepared{0}else{length},depth:1,..Default::default()}}

const TARGET_FIXED:usize=size_of::<String>()*2+size_of::<usize>()+size_of::<Option<&'static str>>()+size_of::<u8>();

/// 🔢️ The decimal digits of one count, kept inline so no message turn allocates for them.
#[derive(Clone,Copy,Default)]
struct Decimal{digits:[u8;20],start:u8}
fn decimal(mut value:usize)->Decimal{let mut out=Decimal{digits:[0;20],start:20};loop{out.start-=1;out.digits[out.start as usize]=b'0'+(value%10)as u8;value/=10;if value==0{return out}}}
impl Decimal{fn text(&self)->&str{std::str::from_utf8(&self.digits[self.start as usize..]).unwrap_or("")}}

/// 🔍️ The text of one segment of one message part: a part is one segment, except the joined list which alternates ids and separators.
fn segment_text<'a>(part:RetainedDiagnosticPart,segment:usize,address:&'a Option<Vec<String>>,list:&'a Option<Vec<String>>,counts:&'a[Decimal;2])->&'a str{match part{RetainedDiagnosticPart::Text(text)=>text,RetainedDiagnosticPart::Target(index)|RetainedDiagnosticPart::Detail(index)=>address.as_ref().map_or("",|address|address[index].as_str()),RetainedDiagnosticPart::ListCount=>counts[0].text(),RetainedDiagnosticPart::TotalCount=>counts[1].text(),RetainedDiagnosticPart::ListJoined=>if segment%2==0{list.as_ref().map_or("",|list|list[segment/2].as_str())}else{", "}}}

/// 🪟️ Copies a text view into a reserved string window by window, carrying an incomplete trailing character across windows and source chunks.
#[derive(Default)]
struct TextCopy{cursor:TextReadCursor,offset:usize,length:usize,carry:[u8;4],carried:usize}
impl TextCopy{
 fn check(&self,view:TextReadView<'_>)->Result<(),ValueError>{if view.len()!=self.length{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic text target authority changed"))}Ok(())}
 fn window(&self,view:TextReadView<'_>,body:usize,maximum_work_units:u64)->usize{view.len().saturating_sub(self.offset).min(body).min(2048).min(usize::try_from(maximum_work_units.saturating_sub(1)).unwrap_or(usize::MAX))}
 fn step(&mut self,view:TextReadView<'_>,count:usize,output:&mut String)->Result<usize,ValueError>{
  let mut buffer=[0u8;2052];let carried=self.carried;buffer[..carried].copy_from_slice(&self.carry[..carried]);
  let copied=match self.cursor.copy_step(view,self.offset,&mut buffer[carried..carried+count])?{Poll::Ready(copied)=>copied,Poll::Pending=>0};
  let total=carried+copied;
  let valid=match std::str::from_utf8(&buffer[..total]){Ok(_)=>total,Err(error)=>if error.error_len().is_some(){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"semantic text target is not valid UTF-8"))}else{error.valid_up_to()}};
  output.push_str(std::str::from_utf8(&buffer[..valid]).map_err(|_|ValueError::literal(ValueRefusalKind::InvalidValue,"semantic text target is not valid UTF-8"))?);
  self.carry[..total-valid].copy_from_slice(&buffer[valid..total]);self.carried=total-valid;self.offset+=copied;Ok(copied)
 }
 fn finish(&self)->Result<(),ValueError>{if self.carried!=0{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"semantic text target ends inside a character"))}Ok(())}
}

const LIST_ROWS:u8=0;const LIST_TEXT:u8=1;const LIST_COPY:u8=2;const LIST_PUSH:u8=3;const LIST_DONE:u8=4;

/// 📋️ A funded list of target ids of any count: the caller names one text view per id, each id is copied in bounded windows into its own exactly reserved string, and the finished list moves into a diagnostic without allocation.
///
/// Every turn quotes its demand first; per-turn work depends on the window, never on the count. A cancelled list closes to empty at any turn.
pub struct RetainedDiagnosticList{
 rows:ManuallyDrop<Option<Vec<String>>>,text:ManuallyDrop<Option<String>>,copy:TextCopy,bytes:usize,expected:usize,state:u8,
 retirement:RetainedCloneClose,flight:Flight,closing:bool,
}

impl RetainedDiagnosticList{
 /// 🌱️ A list that will hold `expected` ids.
 pub fn new(expected:usize)->Self{Self{rows:ManuallyDrop::new(None),text:ManuallyDrop::new(None),copy:Default::default(),bytes:0,expected,state:LIST_ROWS,retirement:Default::default(),flight:Default::default(),closing:false}}
 /// 🔢️ How many ids are finished.
 pub fn len(&self)->usize{self.rows.as_ref().map_or(0,Vec::len)}
 /// 🔢️ How many ids the list was told to hold.
 pub fn expected(&self)->usize{self.expected}
 /// 🔎️ Whether the next turn reads an id and therefore needs its view.
 pub fn needs_source(&self)->bool{!self.closing&&matches!(self.state,LIST_TEXT|LIST_COPY)}
 /// ✅️ Whether every id is finished and awaits the hand-over to a diagnostic.
 pub fn is_done(&self)->bool{self.state==LIST_DONE&&self.rows.is_some()}
 fn hand_over(&mut self)->Option<(Vec<String>,usize)>{if !self.is_done(){return None}let rows=self.rows.take()?;Some((rows,self.bytes))}
 /// 🎟️ The next turn's quote; `source` is `Some(view)` exactly when [`Self::needs_source`].
 pub fn demand(&self,source:Option<TextReadView<'_>>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{
  let invalid=||ValueError::literal(ValueRefusalKind::InvariantViolated,"diagnostic target list custody changed");
  if self.closing||self.state==LIST_DONE{return Err(invalid())}
  Ok(match self.state{
   LIST_ROWS=>RetirementDemand{copy_bytes:size_of::<Vec<String>>(),capacity_bytes:self.expected.checked_mul(size_of::<String>()).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic target list layout overflow"))?,depth:1,..Default::default()},
   LIST_TEXT=>RetirementDemand{copy_bytes:size_of::<String>(),capacity_bytes:source.ok_or_else(invalid)?.len(),depth:1,..Default::default()},
   LIST_COPY=>{let view=source.ok_or_else(invalid)?;self.copy.check(view)?;RetirementDemand{copy_bytes:size_of::<String>()+self.copy.window(view,body,maximum_work_units),depth:1,..Default::default()}},
   LIST_PUSH=>RetirementDemand{copy_bytes:size_of::<String>()+size_of::<usize>(),depth:1,..Default::default()},
   _=>return Err(invalid()),
  })
 }
 /// ⛽️ The next turn's work quote; zero means the turn is not fundable under `maximum_work_units`.
 pub fn work_demand(&self,source:Option<TextReadView<'_>>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>{
  let demand=self.demand(source,body,maximum_work_units)?;
  let work=if self.state==LIST_COPY{let bytes=demand.copy_bytes-size_of::<String>();if bytes==0{return Ok(0)}1+bytes as u64}else{1};
  Ok(if work<=maximum_work_units{work}else{0})
 }
 /// 🔁️ Runs one funded turn: reserve the list, then per id reserve its string, copy its windows and push it.
 pub fn advance_into<'r>(&mut self,source:Option<TextReadView<'_>>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{
  let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
   let invalid=||ValueError::literal(ValueRefusalKind::InvariantViolated,"diagnostic target list custody changed");
   let demand=self.demand(source,body,maximum_work_units)?;
   if !retained_mutation_demand_fits(demand,grant)||self.work_demand(source,body,maximum_work_units)?==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
   let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};work=1;
   let refused=|progress|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic target list reservation refused").with_retained_progress(progress);
   match self.state{
    LIST_ROWS=>{let mut rows=Vec::new();if rows.try_reserve_exact(self.expected).is_err(){return Err(refused(progress).into())}progress.retained_capacity_bytes=rows.capacity()*size_of::<String>();*self.rows=Some(rows);self.state=if self.expected==0{LIST_DONE}else{LIST_TEXT}}
    LIST_TEXT=>{let view=source.ok_or_else(invalid)?;let mut text=String::new();if text.try_reserve_exact(view.len()).is_err(){return Err(refused(progress).into())}progress.retained_capacity_bytes=text.capacity();*self.text=Some(text);self.copy=TextCopy{length:view.len(),..Default::default()};self.bytes=self.bytes.saturating_add(view.len());self.state=if view.is_empty(){LIST_PUSH}else{LIST_COPY}}
    LIST_COPY=>{let view=source.ok_or_else(invalid)?;let count=demand.copy_bytes-size_of::<String>();work+=self.copy.step(view,count,self.text.as_mut().ok_or_else(invalid)?)? as u128;if self.copy.offset==view.len(){self.copy.finish()?;self.state=LIST_PUSH}}
    _=>{let text=self.text.take().ok_or_else(invalid)?;self.rows.as_mut().ok_or_else(invalid)?.push(text);self.copy=Default::default();self.state=if self.len()==self.expected{LIST_DONE}else{LIST_TEXT}}
   }
   if !progress.fits(grant){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"diagnostic target list actual construction exceeded its admission").with_retained_progress(progress).into())}
   Ok(if self.state==LIST_DONE{RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();
  if let Ok(step)=&result{let allocated=step.progress().retained_capacity_bytes;if allocated!=0&&effect.actual().is_none(){*effect.actual()=Some(allocated)}}
  conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 /// 🔁️ A list turn performs no original action of its own, so there is nothing to recover.
 pub fn recover_advance_into<'r>(&mut self,_:Option<TextReadView<'_>>,_:usize,_:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{let base=effect.performed_work();conclude(effect,base,Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"diagnostic target list has no original action to recover").into()),0,|step:&RetainedCloneStep|step.progress(),reply)}
 /// 🛑️ Starts the closure: no further id is read.
 pub fn begin_close(&mut self){self.closing=true}
 /// ♻️ The next closing turn's quote: first the partial string, then the finished ids as one owner.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.retirement.is_empty(){return Ok(self.retirement.next_owner_demands::<Vec<String>>(false,&None,body)?)}
  if self.text.is_some(){return Ok(self.retirement.next_owner_demands::<String>(true,&None,body)?)}
  if self.rows.is_some(){return Ok(self.retirement.next_owner_demands::<Vec<String>>(true,&None,body)?)}
  Ok(Default::default())
 }
 /// ⛽️ The next closing turn's work quote.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{
  if !self.retirement.is_empty(){return self.retirement.next_owner_work::<Vec<String>>(false,&None,body)}
  if self.text.is_some(){return self.retirement.next_owner_work::<String>(true,&None,body)}
  if self.rows.is_some(){return self.retirement.next_owner_work::<Vec<String>>(true,&None,body)}
  Ok(0)
 }
 /// 👶️ Whether the closing turn needs the original birth first.
 pub fn requires_original_birth(&self)->bool{self.closing&&self.flight.idle()&&!self.retirement.is_empty()&&self.retirement.requires_original_birth()}
 /// 🪪️ Whether the closing turn needs the original controller loan.
 pub fn requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}!self.retirement.is_empty()&&self.retirement.requires_original_control()}
 /// 🍼️ Continues the selected birth on the original controller.
 pub fn close_original_birth_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->semio_framework_value::OriginalRetirementPoll{
  if !self.requires_original_birth(){return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("diagnostic list birth is not selected").into()),work:0})}
  self.retirement.step_original_birth(original,grant)
 }
 pub fn close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close_reply(None,body,effect,reply,false)}
 pub fn recover_close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close_reply(None,body,effect,reply,true)}
 pub fn close_original_into<'r>(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close_reply(Some(original),body,effect,reply,false)}
 pub fn recover_close_original_into<'r>(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close_reply(Some(original),body,effect,reply,true)}
 fn close_reply<'r>(&mut self,original:Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
  if !self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"diagnostic target list closure not started").into());}
  if !recover{
   let demand=self.close_demand(body)?;if !retained_mutation_demand_fits(demand,grant)||self.close_work_demand(body)?>effect.remaining_work_units()?{return Ok(RetainedCloneStep::Progress(Default::default()));}
   if self.requires_original_birth(){return Err(ValueError::invariant("diagnostic list birth must settle before effect").into())}
   if self.requires_original_control()&&original.is_none(){return Err(ValueError::invariant("diagnostic list close requires original controller").into())}
  }
  if !self.retirement.is_empty(){
   let retirement=&mut self.retirement;
   return poll_list_close(&mut self.flight,original,body,effect,recover,&mut work,|original,effect|if let Some(original)=original{retirement.step_original(original,body,effect)}else{retirement.step_granted(body,effect)});
  }
  if recover{return Err(ValueError::invariant("diagnostic list close has no original action").into())}
  macro_rules! begin{($slot:ident)=>{{let turn=self.retirement.begin_granted(&mut self.$slot,effect);work+=u128::from(turn.work);if let Some(step)=turn.result?{return Ok(RetainedCloneStep::Progress(step.progress()));}}};}
  begin!(text);begin!(rows);
  Ok(RetainedCloneStep::Complete(Default::default()))
 })();conclude(effect,base,result,work,|step|step.progress(),reply)}
 /// 🫙️ No id, partial string or retirement remains.
 pub fn terminal_is_empty(&self)->bool{self.rows.is_none()&&self.text.is_none()&&self.retirement.is_empty()&&self.flight.idle()}
}
impl Drop for RetainedDiagnosticList{fn drop(&mut self){let empty=self.terminal_is_empty();assert!(std::thread::panicking()||empty,"diagnostic target list requires complete typed closure");if empty{unsafe{ManuallyDrop::drop(&mut self.rows);ManuallyDrop::drop(&mut self.text);}}}}

const LIST_RETIREMENT:u8=3;
fn poll_list_close(flight:&mut Flight,mut original:Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128,action:impl FnOnce(Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll)->Result<RetainedCloneStep,RetirementPollExit>{
 if recover{if flight.resume(effect,body,0,original.as_deref_mut())?!=LIST_RETIREMENT{return Err(ValueError::invariant("diagnostic list close route changed").into())}}else{flight.start(effect,LIST_RETIREMENT,body,0,original.as_deref_mut())?;}
 match action(original,effect){
  semio_framework_value::RetainedWorkPoll::Complete(turn)=>{*work+=u128::from(turn.work);flight.settle(&mut Some(()));turn.result.map_err(Into::into)}
  semio_framework_value::RetainedWorkPoll::Pending{work:performed}=>{*work+=u128::from(performed);Err(RetirementPollExit::Pending(0))}
 }
}

/// 📏️ The longest text Rust's `{}` prints for any f64: a sign, `0.`, up to 323 leading zeros (the smallest subnormal is 5e-324) and at most 17 shortest round-trip digits; `f64::MAX` needs only 309 characters.
pub const RETAINED_DIAGNOSTIC_NUMBER_BYTES:usize=1+2+323+17;

/// 🔢️ One f64 formatted by `core::fmt` into an inline buffer, without any heap.
struct NumberText{bytes:[u8;RETAINED_DIAGNOSTIC_NUMBER_BYTES],length:usize,fits:bool}
impl core::fmt::Write for NumberText{fn write_str(&mut self,text:&str)->core::fmt::Result{let end=self.length+text.len();if end>self.bytes.len(){self.fits=false;return Err(core::fmt::Error)}self.bytes[self.length..end].copy_from_slice(text.as_bytes());self.length=end;Ok(())}}
impl NumberText{
 fn of(value:f64)->Self{let mut text=Self{bytes:[0;RETAINED_DIAGNOSTIC_NUMBER_BYTES],length:0,fits:true};let _=core::fmt::write(&mut text,format_args!("{value}"));text}
 fn as_str(&self)->&str{std::str::from_utf8(&self.bytes[..self.length]).unwrap_or("")}
}

/// 🔢️ The inline texts of the number targets of one call, so a number goes through the text target path unchanged.
struct NumberTexts<const N:usize>([Option<NumberText>;N]);
impl<const N:usize> NumberTexts<N>{
 fn new(target:&[RetainedDiagnosticTarget<'_>;N])->Self{Self(std::array::from_fn(|index|match target[index]{RetainedDiagnosticTarget::Number(value)=>Some(NumberText::of(value)),_=>None}))}
 fn resolve<'b,'a:'b>(&'b self,target:[RetainedDiagnosticTarget<'a>;N])->Result<[RetainedDiagnosticTarget<'b>;N],ValueError>{
  if self.0.iter().flatten().any(|text|!text.fits){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic number target does not fit its inline text"))}
  Ok(std::array::from_fn(|index|match(&self.0[index],target[index]){(Some(text),_)=>RetainedDiagnosticTarget::Text(TextReadView::from_str(text.as_str())),(None,other)=>other}))
 }
}
