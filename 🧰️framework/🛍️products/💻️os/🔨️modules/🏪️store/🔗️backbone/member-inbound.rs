//! 📥️ The Store retains one source-bound member decoder and its unacknowledged row.
use crate::{BackboneMessage,backbone_retirement::MemberFrontIdentity};
use semio_os_spr::{MutationEnvelope,causal::RetainedCausalBatchReceiver};
use semio_framework_value::{ValueError,ValueRefusalKind};

/// 🤲️ One effect-bound loan keeps the exact queued lane and ready row borrowed together.
pub struct MemberInboundReady<'a,'e:'a>{row:&'a MutationEnvelope,owner:&'a str,slot:&'a str,child:&'a str,identity:MemberFrontIdentity,effect:&'a mut semio_framework_value::RetainedAllocationEffect<'e>}
impl<'a,'e:'a> MemberInboundReady<'a,'e>{
 pub fn lane(&self)->(&str,&str,&str){(self.owner,self.slot,self.child)}
 pub fn identity(&self)->MemberFrontIdentity{self.identity}
 /// 📖️ Lends the same row together with the remaining original effect for this turn.
 pub fn parts(&mut self)->(&MutationEnvelope,&mut semio_framework_value::RetainedAllocationEffect<'e>){(self.row,&mut *self.effect)}
}

/// 🪆️ One admitted receiver keeps its exact queued source and partial typed ownership until paid close.
pub struct RetainedMemberInbound { pub(crate) identity:MemberFrontIdentity, pub(crate) receiver:RetainedCausalBatchReceiver, pub(crate) row:Option<MutationEnvelope> }
/// 🚦️ Reports a retained receive frontier without acknowledging a decoded row.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MemberInboundStep { Runnable, Ready, Complete, Cancelled }

impl RetainedMemberInbound {
 fn source<'a>(&self,message:&'a BackboneMessage)->Result<&'a crate::original_outbox::OriginalBackboneMessageBytes,ValueError>{
  if MemberFrontIdentity::bind(message)!=Some(self.identity){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"member receiver source is not the exact original front"))}
  let BackboneMessage::Member{envelopes,..}=message else{unreachable!()};Ok(envelopes)
 }
 /// 📐️ Quotes one in-place row and exact-lane loan under the original effect.
 pub fn ready_loan_demands()->semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes:std::mem::size_of::<MemberInboundReady<'static,'static>>() + std::mem::size_of::<Option<MemberInboundReady<'static,'static>>>(), depth:1, ..Default::default() } }
 /// 🤝️ Lends the ready row and lane only while the same front and original effect remain borrowed.
 pub fn lend_ready<'a,'e:'a>(&'a self,message:&'a BackboneMessage,effect:&'a mut semio_framework_value::RetainedAllocationEffect<'e>)->Result<Option<(MemberInboundReady<'a,'e>,semio_framework_value::RetainedCloneProgress)>,ValueError>{
  self.source(message)?;let Some(row)=self.row.as_ref().filter(|_|!self.receiver.is_cancelled())else{return Ok(None)};let demand=Self::ready_loan_demands();if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
  let BackboneMessage::Member{owner,slot,child_id,..}=message else{unreachable!()};let receipt=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};Ok(Some((MemberInboundReady{row,owner,slot,child:child_id,identity:self.identity,effect},receipt)))
 }
 /// 👁️ Lends the same retained row while its original front is still present.
 pub fn ready<'a>(&'a self,message:&BackboneMessage)->Result<Option<&'a MutationEnvelope>,ValueError>{self.source(message)?;Ok(self.row.as_ref())}
 /// ⏭️ Advances one admitted field action or retains one complete decoded row.
 pub fn advance(&mut self,message:&BackboneMessage,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(MemberInboundStep,semio_framework_value::RetainedCloneProgress),ValueError>{
  let source=self.source(message)?;let empty=Default::default();if self.receiver.is_cancelled(){return Ok((MemberInboundStep::Cancelled,empty))}if self.row.is_some(){return Ok((MemberInboundStep::Ready,empty))}if self.receiver.is_complete(){return Ok((MemberInboundStep::Complete,empty))}
  let grant=effect.grant();let demand=self.receiver.next_turn_demand(source,grant.maximum_copy_bytes)?;let work=if self.receiver.row_ready(){1}else{self.receiver.next_turn_work()};if grant.maximum_copy_bytes==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand)||effect.remaining_work_units()?<work||!effect.performed(work)?{return Ok((MemberInboundStep::Runnable,empty))}
  let receipt=if self.receiver.row_ready(){self.receiver.take_row(source,&mut self.row,grant,work)?}else{self.receiver.step(source,grant,work)?}.unwrap_or_default();
  Ok((if self.row.is_some(){MemberInboundStep::Ready}else if self.receiver.is_complete(){MemberInboundStep::Complete}else{MemberInboundStep::Runnable},receipt))
 }
 /// 🛑️ Cancels decoding without transferring or dropping the source, partial recipient or ready row.
 pub fn cancel(&mut self,message:&BackboneMessage,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<semio_framework_value::RetainedCloneProgress>,ValueError>{
  self.source(message)?;if self.receiver.is_cancelled(){return Ok(None)}let demand=semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()};if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(None)}self.receiver.cancel();Ok(Some(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
 }
 pub fn birth_demands()->semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes:std::mem::size_of::<Self>() + 2 * std::mem::size_of::<Option<Box<Self>>>(), capacity_bytes:std::mem::size_of::<Self>(), depth:1, ..Default::default() } }
 /// 🎟️ Admits the active owner only under its original effect and finite work grant.
 pub fn admit(message:&BackboneMessage,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<(Box<Self>,semio_framework_value::RetainedCloneProgress)>,ValueError>{
  let demand=Self::birth_demands();if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(None)}
  let owner=Box::new(Self::new(message)?);Ok(Some((owner,semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,..Default::default()})))
 }
 fn new(message:&BackboneMessage)->Result<Self,ValueError>{
  let identity=MemberFrontIdentity::bind(message).ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"member source has no original page"))?;
  let BackboneMessage::Member{envelopes,..}=message else{unreachable!()};
  Ok(Self{identity,receiver:RetainedCausalBatchReceiver::new(envelopes)?,row:None})
 }
}
impl semio_framework_value::retirement::RetireOwned for RetainedMemberInbound {
 type RetirementCursor=semio_framework_value::retirement_fields_type!(MemberFrontIdentity,RetainedCausalBatchReceiver,Option<MutationEnvelope>);
 fn retirement_ready(&self)->bool{use semio_framework_value::retirement::RetireOwned;self.identity.retirement_ready()&&self.receiver.retirement_ready()&&self.row.retirement_ready()}
 fn retirement_seed(self)->Self::RetirementCursor{let Self{identity,receiver,row}=self;semio_framework_value::retirement_fields_seed!(identity,receiver,row)}
 fn controlled_retirement_supported()->bool{semio_framework_value::retirement::support::controlled_retirement_supported::<Self>()}
 fn controlled_retirement_supported_in(path:&semio_framework_value::retirement::RetirementSupport<'_>)->bool{path.supports::<MemberFrontIdentity>()&&path.supports::<RetainedCausalBatchReceiver>()&&path.supports::<Option<MutationEnvelope>>()}
}
