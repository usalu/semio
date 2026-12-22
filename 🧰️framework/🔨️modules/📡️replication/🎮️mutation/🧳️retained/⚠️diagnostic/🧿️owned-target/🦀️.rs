//! 🧿️ Paid ownership of one externally bound diagnostic target.
use super::{target::RetainedDiagnosticTarget,text::RetainedDiagnosticText,message::{RetainedDiagnosticMessage,NumericSegment},number};
use semio_framework_replication_retained_field::{field::{Done,Reply},conclude,retained_mutation_demand_fits};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetirementDemand,RetirementPollExit,ValueError,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
use std::mem::size_of;

fn invalid()->ValueError{ValueError::invariant("diagnostic owned target source changed")}
fn numeric(target:RetainedDiagnosticTarget<'_>)->Option<NumericSegment>{match target{RetainedDiagnosticTarget::Number(value)=>Some(NumericSegment::Number(value.to_bits())),RetainedDiagnosticTarget::Unsigned(value)=>Some(NumericSegment::Count(*value.get() as usize)),_=>None}}
fn fixed(bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()}}

/// 🧿️ Builds one original target while its caller retains and checks its source binding.
pub struct OwnedTarget{kind:u8,text:Option<RetainedDiagnosticText>,number:Option<NumericSegment>,message:Option<RetainedDiagnosticMessage>,started:bool,closing:bool}
impl OwnedTarget{
 /// 🌱️ Selects the source route without copying or retaining the source.
 pub fn new(target:RetainedDiagnosticTarget<'_>)->Self{let number=numeric(target);Self{kind:target.kind(),text:if number.is_none(){Some(RetainedDiagnosticText::new())}else{None},number,message:None,started:false,closing:false}}
 fn check(&self,target:RetainedDiagnosticTarget<'_>)->Result<(),ValueError>{if self.closing||target.kind()!=self.kind||numeric(target)!=self.number{return Err(invalid())}Ok(())}
 /// 📐️ Quotes the next bounded initialization or source operation.
 pub fn demand(&self,target:RetainedDiagnosticTarget<'_>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{self.check(target)?;if let Some(text)=&self.text{return text.demand(target.text().ok_or_else(invalid)?,body,max)}let Some(message)=&self.message else{return Ok(fixed(size_of::<Option<RetainedDiagnosticMessage>>()))};if !self.started{let mut demand=message.numeric_start_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(invalid)?;return Ok(demand)}message.numeric_demand(self.number.ok_or_else(invalid)?,body,max)}
 /// ⛽️ Quotes the next turn including bounded numeric formatting.
 pub fn work_demand(&self,target:RetainedDiagnosticTarget<'_>,body:usize,max:u64)->Result<u64,ValueError>{self.check(target)?;if let Some(text)=&self.text{return text.work_demand(target.text().ok_or_else(invalid)?,body,max)}let Some(message)=&self.message else{return Ok(if max>=number::NUMBER_BYTES as u64{number::NUMBER_BYTES as u64}else{0})};if !self.started{let work=message.numeric_start_work_demand()?;return Ok(if work<=max{work}else{0})}message.numeric_work_demand(self.number.ok_or_else(invalid)?,body,max)}
 /// ▶️ Advances one admitted target turn.
 pub fn advance_into<'r>(&mut self,target:RetainedDiagnosticTarget<'_>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.advance(target,body,max,effect,reply,false)}
 /// 🔁️ Recovers the selected source operation.
 pub fn recover_advance_into<'r>(&mut self,target:RetainedDiagnosticTarget<'_>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.advance(target,body,max,effect,reply,true)}
 fn advance<'r>(&mut self,target:RetainedDiagnosticTarget<'_>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.check(target)?;if let Some(text)=&mut self.text{let source=target.text().ok_or_else(invalid)?;return if recover{text.recover_advance_into(source,body,max,effect,reply)}else{text.advance_into(source,body,max,effect,reply)}}let value=self.number.ok_or_else(invalid)?;if self.started{let message=self.message.as_mut().ok_or_else(invalid)?;return if recover{message.recover_advance_numeric_into(value,body,max,effect,reply)}else{message.advance_numeric_into(value,body,max,effect,reply)}}if recover{return Err(invalid())}let base=effect.performed_work();let mut work=0u128;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{let demand=self.demand(target,body,max)?;let units=self.work_demand(target,body,max)?;if units==0||!retained_mutation_demand_fits(demand,effect.grant())||effect.remaining_work_units()?<units{return Ok(RetainedCloneStep::Progress(Default::default()))}if self.message.is_none(){if !effect.performed(units)?{return Err(invalid().into())}work=u128::from(units);let mut bytes=[0;number::NUMBER_BYTES];let len=match value{NumericSegment::Number(bits)=>number::format_f64(f64::from_bits(bits),&mut bytes),NumericSegment::Count(n)=>number::format_usize(n,&mut bytes)}.ok_or_else(invalid)?;self.message=Some(RetainedDiagnosticMessage::new(len));return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}let turn=self.message.as_mut().ok_or_else(invalid)?.numeric_start(value,effect);work=turn.work;let mut progress=turn.result?.ok_or_else(invalid)?;self.started=true;progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<bool>()).ok_or_else(invalid)?;Ok(RetainedCloneStep::Progress(progress))})();conclude(effect,base,result,work,|step|step.progress(),reply)}
 /// ✅️ Reports that the complete target can be transferred.
 pub fn is_done(&self)->bool{self.text.as_ref().is_some_and(RetainedDiagnosticText::is_done)||self.started&&self.message.as_ref().is_some_and(RetainedDiagnosticMessage::segment_done)}
 /// 📤️ Quotes transfer of one original target.
 pub fn take_demand(&self)->RetirementDemand{if self.text.is_some(){RetainedDiagnosticText::take_demand()}else{RetainedDiagnosticMessage::take_demand()}}
 /// 📤️ Moves one fully built target under the caller grant.
 pub fn take(&mut self,grant:RetainedCloneGrant)->Result<Option<(String,RetainedCloneProgress)>,ValueError>{if let Some(text)=&mut self.text{return text.take(grant)}self.message.as_mut().ok_or_else(invalid)?.take(grant)}
 /// 🛑️ Starts irreversible paid closure.
 pub fn begin_close(&mut self){self.closing=true;if let Some(text)=&mut self.text{text.begin_close()}if let Some(message)=&mut self.message{message.begin_close()}}
 /// 📐️ Quotes the selected child closure.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.closing{return Err(invalid())}if let Some(text)=&self.text{return text.close_demand(body)}if let Some(message)=&self.message{return message.close_demand(body)}Ok(Default::default())}
 /// ⛽️ Quotes closure work.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(invalid())}if let Some(text)=&self.text{return text.close_work_demand(body)}if let Some(message)=&self.message{return message.close_work_demand(body)}Ok(0)}
 /// 🧹️ Retires one selected child turn.
 pub fn close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{if let Some(text)=&mut self.text{return text.close_into(body,effect,reply)}if let Some(message)=&mut self.message{return message.close_into(body,effect,reply)}Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
 /// 🔁️ Recovers the selected child closure.
 pub fn recover_close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{if let Some(text)=&mut self.text{return text.recover_close_into(body,effect,reply)}if let Some(message)=&mut self.message{return message.recover_close_into(body,effect,reply)}Err(invalid())}
 /// 🪪️ Retires through the original controller.
 pub fn close_original_into<'r>(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{if let Some(text)=&mut self.text{return text.close_original_into(original,body,effect,reply)}if let Some(message)=&mut self.message{return message.close_original_into(original,body,effect,reply)}Err(invalid())}
 /// 🔁️ Recovers original-controller closure.
 pub fn recover_close_original_into<'r>(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{if let Some(text)=&mut self.text{return text.recover_close_original_into(original,body,effect,reply)}if let Some(message)=&mut self.message{return message.recover_close_original_into(original,body,effect,reply)}Err(invalid())}
 /// 👶️ Reports whether closure needs original birth.
 pub fn requires_original_birth(&self)->bool{self.text.as_ref().is_some_and(RetainedDiagnosticText::requires_original_birth)||self.message.as_ref().is_some_and(RetainedDiagnosticMessage::requires_original_birth)}
 /// 🪪️ Reports whether closure needs the original controller.
 pub fn requires_original_control(&self)->bool{self.text.as_ref().is_some_and(RetainedDiagnosticText::requires_original_control)||self.message.as_ref().is_some_and(RetainedDiagnosticMessage::requires_original_control)}
 /// 👶️ Continues the selected child birth.
 pub fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{if let Some(text)=&mut self.text{return text.close_original_birth_step(original,grant)}self.message.as_mut().expect("selected diagnostic child").close_original_birth_step(original,grant)}
 /// 🫙️ Reports that no child custody remains.
 pub fn terminal_is_empty(&self)->bool{self.text.as_ref().is_none_or(RetainedDiagnosticText::terminal_is_empty)&&self.message.as_ref().is_none_or(RetainedDiagnosticMessage::terminal_is_empty)}
}
