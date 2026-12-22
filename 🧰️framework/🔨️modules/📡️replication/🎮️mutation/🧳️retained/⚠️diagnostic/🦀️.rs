//! ⚠️ Semantic refusal rows are constructed from fixed diagnostic declarations and genuine target sources.
use semio_framework_replication_retained_field::{field::{Done,Flight,Reply},RetainedFieldPreparation,conclude,native_child,retained_mutation_demand_fits,retained_routed};
use semio_framework_replication_mutation::{MutationMessage,MUTATION_MESSAGE_ENTRY_BYTES};
use semio_framework_replication_mutation_messages::MutationMessageLedgerRetirement;
use semio_framework_diagnostic::{Severity,FaultCode};
use semio_framework_value::{OriginalRetirementFailure,OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneClose,RetainedCloneBinding,RetainedCloneRef,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
use std::mem::{size_of,ManuallyDrop};

#[path="🔢️number/🦀️.rs"]
mod number;
pub use number::RETAINED_DIAGNOSTIC_NUMBER_BYTES;
#[path="📋️list/🦀️.rs"]
mod list;
pub use list::{RetainedDiagnosticList, TextReadView};
#[path="🪧️render/🦀️.rs"]
mod render;
use render::DiagnosticRender;
#[path="📤️transfer/🦀️.rs"]
mod transfer;

/// 🧩️ One bounded fragment of a diagnostic message.
#[derive(Clone,Copy)]
pub enum RetainedDiagnosticPart{Text(&'static str),Target(usize),Detail(usize),ListCount,TotalCount,ListJoined}

/// 🧮️ The maximum authored fragments in one original diagnostic row.
pub const RETAINED_DIAGNOSTIC_PARTS: usize = 9;

/// 🧾️ Diagnostic identity and bounded message declaration.
#[derive(Clone,Copy)]
pub struct RetainedDiagnosticSpec{pub level:Severity,pub code:&'static str,pub message:&'static str,parts:[RetainedDiagnosticPart;RETAINED_DIAGNOSTIC_PARTS],parts_len:usize,overflow:bool}

impl RetainedDiagnosticSpec{
 fn uses_slot(&self,slot:usize)->bool{
  self.parts_len==0||self.parts[..self.parts_len].iter().any(|part|matches!(part,RetainedDiagnosticPart::Target(index)|RetainedDiagnosticPart::Detail(index) if *index==slot))
 }
 pub const fn fixed(level:Severity,code:&'static str,message:&'static str)->Self{Self{level,code,message,parts:[RetainedDiagnosticPart::Text("");RETAINED_DIAGNOSTIC_PARTS],parts_len:0,overflow:false}}
 pub const fn with_parts(level:Severity,code:&'static str,parts:&[RetainedDiagnosticPart])->Self{let mut result=Self::fixed(level,code,"");let mut index=0;while index<parts.len()&&index<RETAINED_DIAGNOSTIC_PARTS{result.parts[index]=parts[index];index+=1;}result.parts_len=index;result.overflow=parts.len()>RETAINED_DIAGNOSTIC_PARTS;result}
}

/// 🏷️ Diagnostic addresses borrow original fields or finite declared literal targets.
#[derive(Clone,Copy)]
pub enum RetainedDiagnosticTarget<'a>{Original(RetainedCloneRef<'a,String>),Literal(&'static str),Unsigned(RetainedCloneRef<'a,u32>),Text(TextReadView<'a>),Number(f64)}

impl RetainedDiagnosticTarget<'_> {
 fn kind(self)->u8 {match self {Self::Original(_)=>1,Self::Literal(_)=>2,Self::Unsigned(_)=>3,Self::Text(_)=>4,Self::Number(_)=>5}}
}

/// 🧳️ Every original target, literal allocation and final row keeps typed closeable custody.
pub struct RetainedDiagnosticPreparation<const N:usize>{
 targets:[RetainedFieldPreparation<String>;N],target_kinds:[u8;N],integer_bindings:[Option<RetainedCloneBinding>;N],
 address:ManuallyDrop<Option<Vec<String>>>,
 code:ManuallyDrop<Option<String>>,
 text:ManuallyDrop<Option<String>>,
 rows:ManuallyDrop<Option<Vec<MutationMessage>>>,
 ledger:ManuallyDrop<Option<MutationMessageLedgerRetirement>>,
 retirement:RetainedCloneClose,
 literal:ManuallyDrop<Option<String>>,literal_offset:usize,literal_source:Option<&'static str>,
 spec:Option<RetainedDiagnosticSpec>,
 render:DiagnosticRender<N>,
 phase:usize,close_target:usize,close_binding:usize,target_close_started:bool,
 closing:bool,
 transferred:bool,
 flight:Flight,
}

impl<const N:usize> Default for RetainedDiagnosticPreparation<N>{fn default()->Self{Self{targets:std::array::from_fn(|_|Default::default()),target_kinds:[0;N],integer_bindings:std::array::from_fn(|_|None),address:ManuallyDrop::new(None),code:ManuallyDrop::new(None),text:ManuallyDrop::new(None),rows:ManuallyDrop::new(None),ledger:ManuallyDrop::new(None),retirement:Default::default(),literal:ManuallyDrop::new(None),literal_offset:0,literal_source:None,spec:None,render:Default::default(),phase:0,close_target:0,close_binding:0,target_close_started:false,closing:false,transferred:false,flight:Default::default()}}}

impl<const N:usize> RetainedDiagnosticPreparation<N>{
 /// 📐️ Quotes one fixed diagnostic declaration capture before its text or target is inspected.
 pub fn start_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<RetainedDiagnosticSpec>()+size_of::<usize>(),depth:1,..Default::default()}}
 /// 🎟️ Captures only a bounded immutable diagnostic declaration under the original grant.
 pub fn start(&mut self,spec:RetainedDiagnosticSpec,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{
  let demand=Self::start_demand();
  if !retained_mutation_demand_fits(demand,grant){return Ok(Default::default());}
  self.validate_spec(spec,false)?;
  self.spec=Some(spec);
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
 }

 /// 📋️ Quotes the diagnostic declaration and transfer of the finished list spine.
 pub fn start_list_demand()->RetirementDemand{
  let mut demand=Self::start_demand();
  demand.copy_bytes+=RetainedDiagnosticList::take_list_demand().copy_bytes+3*size_of::<usize>();
  demand
 }

 /// 🪢️ Transfers an admitted target list into its diagnostic row owner.
 pub fn start_list(&mut self,spec:RetainedDiagnosticSpec,total:usize,list:&mut RetainedDiagnosticList,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{
  let demand=Self::start_list_demand();
  if !retained_mutation_demand_fits(demand,grant){return Ok(Default::default());}
  self.validate_spec(spec,true)?;
  let count=list.len();
  if total<count||!list.is_done(){return Err(ValueError::invariant("diagnostic target list is unfinished or exceeds its total"));}
  let joined_bytes=list.joined_bytes();
  let (address,_)=list.take_list(grant)?.ok_or_else(||ValueError::invariant("admitted diagnostic list transfer did not settle"))?;
  self.render.start_list(count,total,joined_bytes);
  *self.address=Some(address);
  self.spec=Some(spec);
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
 }

 fn validate_spec(&self,spec:RetainedDiagnosticSpec,listed:bool)->Result<(),ValueError>{
  if self.spec.is_some()||self.closing{return Err(ValueError::invariant("semantic diagnostic already started or closing"));}
  if spec.code.len()>MUTATION_MESSAGE_ENTRY_BYTES||spec.message.len()>MUTATION_MESSAGE_ENTRY_BYTES{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"semantic diagnostic declaration exceeds its owned row bound"));}
  if spec.overflow{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"semantic diagnostic has too many parts"));}
  for part in &spec.parts[..spec.parts_len]{match part{RetainedDiagnosticPart::Target(index)|RetainedDiagnosticPart::Detail(index) if *index>=N=>return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic part target is out of bounds")),_=>{}}}
  let parts=&spec.parts[..spec.parts_len];
  let needs_list=parts.iter().any(|part|matches!(part,RetainedDiagnosticPart::ListCount|RetainedDiagnosticPart::TotalCount|RetainedDiagnosticPart::ListJoined));
  if listed!=needs_list{return Err(ValueError::invariant("diagnostic declaration and list owner disagree"));}
  if listed&&(parts.iter().any(|part|matches!(part,RetainedDiagnosticPart::Target(_)))||(0..N).any(|index|!parts.iter().any(|part|matches!(part,RetainedDiagnosticPart::Detail(slot) if *slot==index)))){
   return Err(ValueError::invariant("a list diagnostic's fixed inputs must be referenced details"));
  }
  Ok(())
 }
 /// 📏️ Quotes one target field, literal, backing allocation or original ledger transfer.
 pub fn demand(&self,target:[RetainedCloneRef<'_,String>;N],body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{self.target_demand(target.map(RetainedDiagnosticTarget::Original),body,maximum_work_units)}
 /// 🎯️ Declared literal targets use the same original address and diagnostic row custody.
 pub fn target_demand(&self,target:[RetainedDiagnosticTarget<'_>;N],body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{
  if self.closing||self.transferred{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic not available for preparation"));}
  let spec=self.spec.ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic declaration missing"))?;
  if self.address.is_none()&&self.phase==0{return Ok(RetirementDemand{copy_bytes:size_of::<Vec<String>>(),capacity_bytes:N.checked_mul(size_of::<String>()).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"semantic target layout overflow"))?,depth:1,..Default::default()});}
  if self.phase<N{
   if !spec.uses_slot(self.phase){return Ok(RetirementDemand{copy_bytes:size_of::<usize>(),depth:1,..Default::default()});}
   let kind=target[self.phase].kind();if self.target_kinds[self.phase]!=0&&self.target_kinds[self.phase]!=kind{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic target authority kind changed"));}
   if let RetainedDiagnosticTarget::Text(source)=target[self.phase]{return self.text_target_demand(source,body,maximum_work_units);}
   if let RetainedDiagnosticTarget::Number(value)=target[self.phase]{return self.number_target_demand(value);}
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
   if self.literal_source.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic literal target cannot switch to an original"));}
   let RetainedDiagnosticTarget::Original(source)=target[self.phase]else{unreachable!()};let field=&self.targets[self.phase];
   if field.value().is_some(){let mut demand=field.exchange_demand()?;demand.copy_bytes+=size_of::<String>()+size_of::<u8>();return Ok(demand);}
   let mut d=field.demand(source,body,maximum_work_units.saturating_sub(1))?;d.copy_bytes+=1;return Ok(d);
  }
  if self.phase==N{return Ok(diagnostic_text_demand(spec.code,self.literal_offset,self.code.is_some(),body,maximum_work_units));}
  if self.phase==N+1 {
   if spec.parts_len!=0{return Ok(self.render.demand(spec,self.address.as_ref().expect("owned diagnostic address"),self.text.is_some(),body,maximum_work_units)?.0);}
   return Ok(diagnostic_text_demand(spec.message,self.literal_offset,self.text.is_some(),body,maximum_work_units));
  }
  if self.phase==N+2{return Ok(RetirementDemand{copy_bytes:size_of::<Vec<MutationMessage>>(),capacity_bytes:size_of::<MutationMessage>(),depth:1,..Default::default()});}
  if self.phase==N+3{return Ok(RetirementDemand{copy_bytes:size_of::<MutationMessage>()+size_of::<MutationMessageLedgerRetirement>(),depth:1,..Default::default()});}
  Ok(RetirementDemand{copy_bytes:size_of::<Vec<MutationMessage>>(),depth:1,..Default::default()})
 }
 /// ▶️ Builds only the admitted next original child and retains custody before validating actual receipts.
 pub fn advance_work_demand(&self,target:[RetainedCloneRef<'_,String>;N],body:usize,maximum_work_units:u64)->Result<u64,ValueError>{self.advance_targets_work_demand(target.map(RetainedDiagnosticTarget::Original),body,maximum_work_units)}
 /// ⛽️ Quotes the selected original target, bounded text segment or owned row handoff.
 pub fn advance_targets_work_demand(&self,target:[RetainedDiagnosticTarget<'_>;N],body:usize,maximum_work_units:u64)->Result<u64,ValueError>{let demand=self.target_demand(target,body,maximum_work_units)?;if maximum_work_units==0{return Ok(0)}let work=if self.address.is_none()&&self.phase==0{1}else if self.phase<N&&!self.spec.as_ref().expect("started diagnostic").uses_slot(self.phase){1}else if self.phase<N{match target[self.phase]{RetainedDiagnosticTarget::Text(source)=>self.text_target_work(source,body,maximum_work_units)?,RetainedDiagnosticTarget::Number(value)=>self.number_target_work(value)?,RetainedDiagnosticTarget::Original(source)=>{let field=&self.targets[self.phase];if field.value().is_some(){2}else{let child=field.advance_work_demand(source,body,maximum_work_units.saturating_sub(1))?;if child==0{return Ok(0)}child.checked_add(1).ok_or_else(||ValueError::invariant("diagnostic target work overflow"))?}},RetainedDiagnosticTarget::Literal(literal)=>{if self.literal.is_none()||self.literal_offset==literal.len(){2}else{let bytes=demand.copy_bytes-(size_of::<String>()*2+size_of::<usize>()+size_of::<Option<&'static str>>()+size_of::<u8>());if bytes==0{return Ok(0)}1+bytes as u64}},RetainedDiagnosticTarget::Unsigned(source)=>{if self.integer_bindings[self.phase].is_none()||self.literal.is_some(){2}else{let digits=if *source.get()==0{1}else{source.get().ilog10() as u64+1};2+2*digits}}}}else if self.phase==N{if self.code.is_some(){let bytes=demand.copy_bytes-size_of::<String>();if bytes==0&&self.literal_offset<self.spec.expect("started diagnostic").code.len(){return Ok(0)}1+bytes as u64}else{1}}else if self.phase==N+1{if self.spec.as_ref().is_some_and(|spec|spec.parts_len!=0){let spec=self.spec.expect("started diagnostic");self.render.demand(spec,self.address.as_ref().expect("owned diagnostic address"),self.text.is_some(),body,maximum_work_units)?.1}else if self.text.is_some(){let bytes=demand.copy_bytes-size_of::<String>();if bytes==0&&self.literal_offset<self.spec.expect("started diagnostic").message.len(){return Ok(0)}1+bytes as u64}else{1}}else{u64::from(self.phase<=N+3)};Ok(if work<=maximum_work_units{work}else{0})}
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
 fn advance_targets_reply<'r>(&mut self,target:[RetainedDiagnosticTarget<'_>;N],body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
  if recover{let RetainedDiagnosticTarget::Original(source)=*target.get(self.phase).ok_or_else(||ValueError::invariant("diagnostic recovery lost its target"))?else{return Err(ValueError::invariant("diagnostic recovery lost its original target").into())};return self.target_advance(source,body,maximum_work_units,effect,&mut work,true)}
  if !self.flight.idle(){return Err(ValueError::invariant("semantic diagnostic requires recovery").into())}
  let selected=self.advance_targets_work_demand(target,body,maximum_work_units)?;if selected==0{return Ok(if self.phase>=N+4{RetainedCloneStep::Complete(Default::default())}else{RetainedCloneStep::Progress(Default::default())})}let demand=self.target_demand(target,body,maximum_work_units)?;if !retained_mutation_demand_fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()));}
  let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};work=1;
  if self.address.is_none()&&self.phase==0{let mut address=Vec::new();address.try_reserve_exact(N).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic target allocation refused"))?;progress.retained_capacity_bytes=address.capacity()*size_of::<String>();*self.address=Some(address);return self.receipt(progress,grant,false).map_err(Into::into);}
  if self.phase<N{
   if !self.spec.as_ref().expect("started diagnostic").uses_slot(self.phase){self.phase+=1;return self.receipt(progress,grant,false).map_err(Into::into);}
   self.target_kinds[self.phase]=target[self.phase].kind();
   if let RetainedDiagnosticTarget::Text(source)=target[self.phase]{return self.advance_text_target(source,body,maximum_work_units,effect,&mut work);}
   if let RetainedDiagnosticTarget::Number(value)=target[self.phase]{return self.advance_number_target(value,grant,demand,selected,&mut work);}
   if let RetainedDiagnosticTarget::Unsigned(source)=target[self.phase]{
    if self.integer_bindings[self.phase].is_none(){let turn=source.bind(&mut self.integer_bindings[self.phase],&mut effect.nested(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-1,..grant}));work+=turn.work;let mut p=turn.result.map_err(|error|{let mut p=error.retained_progress();p.copied_items=p.copied_items.max(1);p.copied_bytes=p.copied_bytes.saturating_add(1);semio_framework_value::OriginalRetirementFailure::from(error.with_retained_progress(p))})?.ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original unsigned target binding omitted its capture").with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()}))?;p.copied_bytes+=1;return self.receipt(p,grant,false).map_err(Into::into);}
    if self.literal.is_none(){let(digits,start)=unsigned_digits(*source.get());work+=(10-start) as u128;let text=std::str::from_utf8(&digits[start..]).map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"native unsigned decimal digits are invalid"))?;let mut value=String::new();work+=1;value.try_reserve_exact(text.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic numeric target allocation refused").with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()}))?;value.push_str(text);work+=text.len() as u128;progress.retained_capacity_bytes=value.capacity();*self.literal=Some(value);return self.receipt(progress,grant,false).map_err(Into::into);}
    work+=1;let value=self.literal.take().expect("original paid decimal target");self.finish_target(value);return self.receipt(progress,grant,false).map_err(Into::into);
   }
   if let RetainedDiagnosticTarget::Literal(literal)=target[self.phase]{
    if self.literal.is_none(){let mut value=String::new();work+=1;value.try_reserve_exact(literal.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"semantic literal target reservation failed").with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()}))?;progress.retained_capacity_bytes=value.capacity();*self.literal=Some(value);self.literal_source=Some(literal);return self.receipt(progress,grant,false).map_err(Into::into);}
    let fixed=size_of::<String>()*2+size_of::<usize>()+size_of::<Option<&'static str>>()+size_of::<u8>();let count=demand.copy_bytes-fixed;
    if self.literal_offset<literal.len(){if count==0{return Ok(RetainedCloneStep::Progress(Default::default()));}let end=self.literal_offset+count;self.literal.as_mut().unwrap().push_str(&literal[self.literal_offset..end]);work+=count as u128;self.literal_offset=end;}else{work+=1;let value=self.literal.take().expect("admitted literal target");self.finish_target(value);self.literal_offset=0;self.literal_source=None;}return self.receipt(progress,grant,false).map_err(Into::into);
   }
   let RetainedDiagnosticTarget::Original(source)=target[self.phase]else{unreachable!()};let field=&mut self.targets[self.phase];
   if field.value().is_some(){let mut value=None;let step=native_child(effect,&mut work,|e,r|field.take_into(&mut value,&mut e.nested(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<String>()-1,..grant}),r))??;let mut receipt=step.progress();let Some(value)=value else{return Ok(RetainedCloneStep::Progress(receipt))};self.finish_target(value);receipt.copied_bytes+=size_of::<String>()+1;return self.receipt(receipt,grant,false).map_err(Into::into);}
   return self.target_advance(source,body,maximum_work_units,effect,&mut work,false);
  }
  let spec=self.spec.expect("started diagnostic");
  if self.phase==N{if self.code.is_none(){let mut code=String::new();code.try_reserve_exact(spec.code.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic code allocation refused"))?;progress.retained_capacity_bytes=code.capacity();*self.code=Some(code);}else if self.literal_offset<spec.code.len(){let count=demand.copy_bytes-size_of::<String>();if count==0{work=0;return Ok(RetainedCloneStep::Progress(Default::default()))}let end=self.literal_offset+count;self.code.as_mut().unwrap().push_str(&spec.code[self.literal_offset..end]);work+=count as u128;self.literal_offset=end;}else{self.literal_offset=0;self.phase+=1;}return self.receipt(progress,grant,false).map_err(Into::into);}
  if self.phase==N+1 && spec.parts_len!=0 {
   let allocating=self.text.is_none();
   work=u128::from(selected);
   if self.render.advance(spec,self.address.as_ref().expect("owned diagnostic address"),&mut self.text,demand)?{self.phase+=1;}
   if allocating {progress.retained_capacity_bytes=self.text.as_ref().expect("admitted rendered text").capacity();}
   return self.receipt(progress,grant,false).map_err(Into::into);
  }
  if self.phase==N+1{if self.text.is_none(){let mut text=String::new();text.try_reserve_exact(spec.message.len()).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic message allocation refused"))?;progress.retained_capacity_bytes=text.capacity();*self.text=Some(text);}else if self.literal_offset<spec.message.len(){let count=demand.copy_bytes-size_of::<String>();if count==0{work=0;return Ok(RetainedCloneStep::Progress(Default::default()))}let end=self.literal_offset+count;self.text.as_mut().unwrap().push_str(&spec.message[self.literal_offset..end]);work+=count as u128;self.literal_offset=end;}else{self.literal_offset=0;self.phase+=1;}return self.receipt(progress,grant,false).map_err(Into::into);}
  if self.phase==N+2{let mut rows=Vec::new();rows.try_reserve_exact(1).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic row allocation refused"))?;progress.retained_capacity_bytes=rows.capacity()*size_of::<MutationMessage>();*self.rows=Some(rows);self.phase+=1;return self.receipt(progress,grant,false).map_err(Into::into);}
  if self.phase==N+3{
   self.rows.as_mut().expect("admitted diagnostic row slot").push(MutationMessage{level:spec.level,code:FaultCode(self.code.take().expect("owned diagnostic code")),message:self.text.take().expect("owned diagnostic text"),target:self.address.take().expect("owned original target"),op_index:None});
   *self.ledger=Some(MutationMessageLedgerRetirement::new(String::new(),self.rows.take().expect("original message rows")));self.phase+=1;return self.receipt(progress,grant,true).map_err(Into::into);
  }
  work=0;Ok(RetainedCloneStep::Complete(Default::default()))
 })();if let Ok(step)=&result{let allocated=step.progress().retained_capacity_bytes;if allocated!=0&&effect.actual().is_none(){*effect.actual()=Some(allocated)}}conclude(effect,base,result,work,|step|step.progress(),reply)}
 /// 📤️ Transfers original semantic diagnostics once after the whole constructor receipt is admitted.
 pub fn take_work_demand(&self)->Result<u64,ValueError>{if self.phase!=N+4||self.closing||self.transferred{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostics not ready for original transfer"))}Ok(1)}
 pub fn take(&mut self,grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<Option<(Vec<MutationMessage>,RetainedCloneProgress)>,semio_framework_value::OriginalRetirementFailure>{let mut work=0;let result:Result<_,semio_framework_value::OriginalRetirementFailure>=(||{
  self.take_work_demand()?;let result=self.ledger.as_mut().expect("original diagnostic ledger").take_messages_controlled(grant)?;if result.is_some(){work=1;self.transferred=true;}Ok(result)
 })();semio_framework_value::RetainedWorkOutcome{result,work}}
 /// 🛑️ Starts irreversible cleanup of every prepared literal and original target alias.
 pub fn begin_close(&mut self){
  self.closing=true;
  if let Some(list)=self.render.text_target.as_mut(){list.begin_close();}
 }

 /// 🌱️ A fresh preparation has never captured a declaration or target.
 pub fn is_unstarted(&self)->bool{N==0&&!self.closing&&self.spec.is_none()}

 fn owns_render_details(&self)->bool{self.spec.as_ref().is_some_and(|spec|spec.parts_len!=0)&&self.render.detail_close<N}

 fn render_close_move_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<String>>() + size_of::<usize>(),depth:1,..Default::default()}}
 /// ♻️ Quotes one typed target, partial text or original ledger child without an ordinary drop.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.close_target<N{let target=&self.targets[self.close_target];if target.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<usize>()+size_of::<bool>(),depth:1,..Default::default()})}if !self.target_close_started{return Ok(RetirementDemand{copy_bytes:3*size_of::<bool>(),depth:1,..Default::default()})}return target.close_demand(body);}
  if self.close_binding<N{let binding=&self.integer_bindings[self.close_binding];if binding.is_none(){return Ok(RetirementDemand{copy_bytes:size_of::<usize>(),depth:1,..Default::default()})}return RetainedCloneBinding::close_demand(binding,body);}
  if let Some(list)=self.render.text_target.as_ref(){
   if list.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<RetainedDiagnosticList>>(),depth:1,..Default::default()});}
   return list.close_demand(body);
  }
  if self.render.number_target.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<(u64,number::DiagnosticNumber)>>(),depth:1,..Default::default()});}
  if !self.retirement.is_empty(){return Ok(RetirementDemand{copy_bytes:self.retirement.next_copy_byte_demand()?,capacity_bytes:self.retirement.next_capacity_byte_demand(body)?,release_bytes:self.retirement.next_release_byte_demand()?,depth:self.retirement.next_depth_demand()?});}
  if self.literal.is_some(){return self.retirement.next_owner_demands::<String>(true,&None,body);}
  if self.owns_render_details(){return Ok(Self::render_close_move_demand());}
  if self.address.is_some(){return Ok(self.retirement.next_owner_demands::<Vec<String>>(true,&None,body)?);}
  if self.code.is_some()||self.text.is_some(){return Ok(self.retirement.next_owner_demands::<String>(true,&None,body)?);}
  if self.rows.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<MutationMessageLedgerRetirement>()+size_of::<Vec<MutationMessage>>(),depth:1,..Default::default()});}
  if let Some(ledger)=self.ledger.as_ref(){return Ok(RetirementDemand{copy_bytes:ledger.next_copy_byte_demand(),capacity_bytes:ledger.next_capacity_byte_demand(body)?,release_bytes:ledger.next_release_byte_demand()?,depth:ledger.next_depth_demand()?});}
  Ok(Default::default())
 }
 /// 🪜️ Closes partial construction and original diagnostic custody on their exact admitted frontier.
 /// ⛽️ Quotes each inspected fixed target slot and the selected original child.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic closure not started"))}self.close_demand(body)?;if self.close_target<N{let target=&self.targets[self.close_target];return if target.terminal_is_empty()||!self.target_close_started{Ok(1)}else{target.close_work_demand(body)}}if self.close_binding<N{let binding=&self.integer_bindings[self.close_binding];return if binding.is_none(){Ok(1)}else{RetainedCloneBinding::close_work_demand(binding,body)}}if let Some(list)=self.render.text_target.as_ref(){return if list.terminal_is_empty(){Ok(1)}else{list.close_work_demand(body)}}if self.render.number_target.is_some(){return Ok(1)}if !self.retirement.is_empty(){return self.retirement.next_owner_work::<String>(false,&None,body)}if self.literal.is_some(){return self.retirement.next_owner_work::<String>(true,&None,body)}if self.owns_render_details(){return Ok(1)}if self.address.is_some(){return self.retirement.next_owner_work::<Vec<String>>(true,&None,body)}if self.code.is_some()||self.text.is_some(){return self.retirement.next_owner_work::<String>(true,&None,body)}Ok(u64::from(self.rows.is_some()||self.ledger.is_some()))}
 /// 👶️ Reports that the selected child Birth must run on the original controller first.
 pub fn requires_original_birth(&self)->bool{if !self.closing||!self.flight.idle(){return false}if self.close_target<N{let t=&self.targets[self.close_target];return !t.terminal_is_empty()&&self.target_close_started&&t.requires_original_birth()}self.close_binding>=N && self.render.text_target.as_ref().map_or_else(||!self.retirement.is_empty()&&self.retirement.requires_original_birth(),RetainedDiagnosticList::requires_original_birth)}
 /// 🪪️ Reports that the selected child close needs the original controller loan.
 pub fn requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}if self.close_target<N{let t=&self.targets[self.close_target];return !t.terminal_is_empty()&&self.target_close_started&&t.requires_original_control()}self.close_binding>=N && self.render.text_target.as_ref().map_or_else(||!self.retirement.is_empty()&&self.retirement.requires_original_control(),RetainedDiagnosticList::requires_original_control)}
 /// 👶️ Continues the selected child Birth on the original controller.
 pub fn close_original_birth_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->semio_framework_value::OriginalRetirementPoll{
  if !self.requires_original_birth(){return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("diagnostic Birth is not selected").into()),work:0})}
  if self.close_target<N{return self.targets[self.close_target].close_original_birth_step(original,grant)}
  if let Some(list)=self.render.text_target.as_mut(){return list.close_original_birth_step(original,grant)}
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
   if self.close_target<N{let target=&mut self.targets[self.close_target];if target.terminal_is_empty(){work=1;self.close_target+=1;self.target_close_started=false;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}if !self.target_close_started{let turn=target.begin_close_paid(effect);work+=turn.work;turn.result?;if turn.work==0{return Ok(RetainedCloneStep::Progress(Default::default()))}self.target_close_started=true;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}route=if target.requires_original_control(){2}else{1};}
   else if self.close_binding<N{let binding=&mut self.integer_bindings[self.close_binding];if binding.is_none(){work=1;self.close_binding+=1;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}let turn=RetirementPollExit::settled(RetainedCloneBinding::close_one(binding,body,effect))?;work=turn.work;return Ok(RetainedCloneStep::Progress(turn.result?.progress()));}
   else if let Some(list)=self.render.text_target.as_ref(){
    if list.terminal_is_empty(){self.render.text_target=None;work=1;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
    route=if list.requires_original_control(){7}else{6};
   }
   else if self.render.number_target.is_some(){
    self.render.number_target=None;work=1;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));
   }
   else if !self.retirement.is_empty(){route=if self.retirement.requires_original_control(){5}else{4};}
   else{
    macro_rules! begin{($slot:ident)=>{{let turn=self.retirement.begin_granted(&mut self.$slot,effect);work+=turn.work;if let Some(step)=turn.result?{return Ok(RetainedCloneStep::Progress(step.progress()));}}};}
    begin!(literal);
    if self.owns_render_details(){
     let value=self.render.close_slot_mut().expect("admitted diagnostic detail slot").take();
     *self.literal=value;
     self.render.detail_close+=1;
     work=1;
     return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));
    }
    begin!(address);begin!(code);begin!(text);
    if let Some(rows)=self.rows.take(){work+=1;*self.ledger=Some(MutationMessageLedgerRetirement::new(String::new(),rows));return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
    if let Some(ledger)=self.ledger.as_mut(){let turn=ledger.close_step(grant);work+=u128::from(ledger.last_turn_work());let step=turn?;if ledger.terminal_is_empty(){*self.ledger=None;}return Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())});}
    return Ok(RetainedCloneStep::Complete(Default::default()));
   }
  }
  let target=self.close_target;let loan=if matches!(route,2|5|7){original.as_deref_mut()}else{None};
  let step=retained_routed!(self.flight,effect,recover,route,body,0,loan,work,|r| match route{
   1=>self.targets[target].close_into(body,effect,r),
   2=>self.targets[target].close_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("diagnostic original controller missing"))?,body,effect,r),
   4=>self.retirement.step_into(body,effect,r),
   5=>self.retirement.step_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("diagnostic original controller missing"))?,body,effect,r),
   6=>self.render.text_target.as_mut().expect("selected diagnostic text").close_into(body,effect,r),
   7=>self.render.text_target.as_mut().expect("selected diagnostic text").close_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("diagnostic original controller missing"))?,body,effect,r),
   _=>Err(ValueError::invariant("diagnostic close route changed"))},
   match route{
   1=>self.targets[target].recover_close_into(body,effect,r),
   2=>self.targets[target].recover_close_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("diagnostic original controller missing"))?,body,effect,r),
   4=>self.retirement.recover_step_into(body,effect,r),
   5=>self.retirement.recover_step_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("diagnostic original controller missing"))?,body,effect,r),
   6=>self.render.text_target.as_mut().expect("selected diagnostic text").recover_close_into(body,effect,r),
   7=>self.render.text_target.as_mut().expect("selected diagnostic text").recover_close_original_into(original.as_deref_mut().ok_or_else(||ValueError::invariant("diagnostic original controller missing"))?,body,effect,r),
   _=>Err(ValueError::invariant("diagnostic close route changed"))})?;
  Ok(RetainedCloneStep::Progress(step.progress()))
 })();conclude(effect,base,result,work,|step|step.progress(),reply)}
 /// 🫙️ No diagnostic row, partial allocation or original target alias remains.
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.close_target==N&&self.close_binding==N&&!self.owns_render_details()&&self.render.text_target.is_none()&&self.render.number_target.is_none()&&self.literal.is_none()&&self.address.is_none()&&self.code.is_none()&&self.text.is_none()&&self.rows.is_none()&&self.ledger.is_none()&&self.retirement.is_empty()&&self.flight.idle()}
 fn receipt(&self,progress:RetainedCloneProgress,grant:RetainedCloneGrant,complete:bool)->Result<RetainedCloneStep,ValueError>{if !progress.fits(grant){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"semantic diagnostic actual construction exceeded original admission").with_retained_progress(progress));}Ok(if complete{RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})}
}
impl<const N:usize> Drop for RetainedDiagnosticPreparation<N>{fn drop(&mut self){let empty=self.is_unstarted()||self.terminal_is_empty();assert!(std::thread::panicking()||empty,"semantic diagnostic requires complete original typed closure");if empty{unsafe{ManuallyDrop::drop(&mut self.literal);ManuallyDrop::drop(&mut self.address);ManuallyDrop::drop(&mut self.code);ManuallyDrop::drop(&mut self.text);ManuallyDrop::drop(&mut self.rows);ManuallyDrop::drop(&mut self.ledger);}}}}

fn unsigned_digits(mut value:u32)->([u8;10],usize){let mut digits=[0u8;10];let mut start=10;loop{start-=1;digits[start]=b'0'+(value%10)as u8;value/=10;if value==0{return(digits,start);}}}
fn diagnostic_text_demand(text:&str,offset:usize,prepared:bool,body:usize,maximum_work_units:u64)->RetirementDemand{let fixed=size_of::<String>();if !prepared{return RetirementDemand{copy_bytes:fixed,capacity_bytes:text.len(),depth:1,..Default::default()}}let work=usize::try_from(maximum_work_units.saturating_sub(1)).unwrap_or(usize::MAX);let count=text.len().saturating_sub(offset).min(body).min(2048).min(work);let mut end=offset+count;while end>offset&&!text.is_char_boundary(end){end-=1;}RetirementDemand{copy_bytes:fixed+end-offset,depth:1,..Default::default()}}
fn unsigned_demand(value:u32,prepared:bool)->RetirementDemand{let length=if value==0{1}else{value.ilog10()as usize+1};RetirementDemand{copy_bytes:2*size_of::<String>()+2*size_of::<Option<String>>()+2*size_of::<usize>()+1+if prepared{0}else{20+2*size_of::<u32>()+length},capacity_bytes:if prepared{0}else{length},depth:1,..Default::default()}}
