//! 📥️ A single original ordinary replay row remains owned until exact batch completion and paid retirement.
use crate::replay_source::ReplayFrameInput;
use semio_os_spr::{MutationEnvelope,DocumentBackboneBatchLimitsV1,RetainedWireByteSource,causal::RetainedCausalBatchReceiver,OriginalWireSourceIdentity};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};
const MAX_DOCUMENT:usize=semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_IDENTIFIER_BYTES;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"ordinary replay frame or original authority is invalid")}
struct BatchRange<'a,S:RetainedWireByteSource+?Sized>{source:&'a S,start:usize}
impl<S:RetainedWireByteSource+?Sized> RetainedWireByteSource for BatchRange<'_,S>{
 fn original_source_identity(&self)->OriginalWireSourceIdentity{let s=self.source.original_source_identity();OriginalWireSourceIdentity{address:s.address,extent:s.extent-self.start,range_start:s.range_start+self.start,authority:s.authority}}
 fn byte_at(&self,index:usize)->Option<u8>{if index>=self.original_source_identity().extent{return None}self.source.byte_at(self.start+index)}
 fn contiguous(&self,start:usize,length:usize)->Option<&[u8]>{if start.checked_add(length)?>self.original_source_identity().extent{return None}self.source.contiguous(self.start+start,length)}
 fn contiguous_prefix(&self,start:usize,maximum:usize)->Option<&[u8]>{let remaining=self.original_source_identity().extent.checked_sub(start)?;self.source.contiguous_prefix(self.start+start,maximum.min(remaining))}
}
/// 🧺️ Keeps one decoded row while its separately owned original frame is reborrowed each turn.
pub struct ReplayOrdinaryAdmission{identity:OriginalWireSourceIdentity,start:usize,document:[u8;MAX_DOCUMENT],document_len:usize,core:Option<Box<ReplayOrdinaryCore>>}
/// 🧹️ Owns decoded state independently of the original frame owner.
pub struct ReplayOrdinaryCore{receiver:RetainedCausalBatchReceiver,row:Option<MutationEnvelope>,ready:bool,failed:bool}
/// 🚦️ Reports a funded admission frontier without implying durable coverage.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ReplayOrdinaryStep{Runnable,Ready,Cancelled}
impl ReplayOrdinaryAdmission{
 pub fn birth_demands()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Self>()+std::mem::size_of::<ReplayOrdinaryCore>()+2*std::mem::size_of::<Option<Self>>(),capacity_bytes:std::mem::size_of::<ReplayOrdinaryCore>(),depth:1,..Default::default()}}
 /// ⛽️ Quotes the bounded original-frame header and document binding at birth.
 pub fn birth_work<S:ReplayFrameInput+?Sized>(source:&S,document:&str)->u64{(document.len() as u64).saturating_add(12u64.saturating_mul(source.lookup_work().max(1)))}
 /// 🎟️ Admits one canonical single-row frame under its non-reusable original source authority.
 pub fn admit<S:ReplayFrameInput+?Sized>(source:&S,document:&str,limits:DocumentBackboneBatchLimitsV1,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  let demand=Self::birth_demands();let work=Self::birth_work(source,document);if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work||!effect.performed(work)?{return Ok(None)}
  let identity=source.original_source_identity();if identity.authority.is_none()||document.is_empty()||document.len()>limits.maximum_identifier_bytes||document.len()>MAX_DOCUMENT{return Err(invalid())}
  let start=crate::atomic_transport::parse_mutation_hot_source(source).map_err(|_|invalid())?;if identity.range_start.checked_add(start).is_none()||source.byte_at(start)!=Some(1){return Err(invalid())}
  let range=BatchRange{source,start};let receiver=RetainedCausalBatchReceiver::with_limits(&range,limits)?;let mut expected=[0;MAX_DOCUMENT];expected[..document.len()].copy_from_slice(document.as_bytes());
  let owner=Self{identity,start,document:expected,document_len:document.len(),core:Some(Box::new(ReplayOrdinaryCore{receiver,row:None,ready:false,failed:false}))};Ok(Some((owner,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,..Default::default()})))
 }
 fn source_matches<S:RetainedWireByteSource+?Sized>(&self,source:&S,document:&str)->bool{source.original_source_identity()==self.identity&&document.as_bytes()==&self.document[..self.document_len]}
 /// 📐️ Quotes lending the already admitted row without taking ownership of it.
 pub fn ready_demands()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<&MutationEnvelope>>(),depth:1,..Default::default()}}
 /// ⛽️ Quotes the bounded document and original-source identity check.
 pub fn ready_work(&self)->u64{self.document_len as u64+1}
 /// 👁️ Lends the row only against the exact source authority and document under a funded turn.
 pub fn ready<'a,S:ReplayFrameInput+?Sized>(&'a self,source:&S,document:&str,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(&'a MutationEnvelope,RetainedCloneProgress)>,ValueError>{
  let demand=Self::ready_demands();let work=self.ready_work();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work||!effect.performed(work)?{return Ok(None)}if !self.source_matches(source,document){return Err(invalid())}let core=self.core.as_ref().unwrap();Ok(core.row.as_ref().filter(|_|core.ready&&!core.failed).map(|row|(row,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))
 }
 /// 🛑️ Cancels without dropping the receiver or row; controlled retirement retains custody.
 pub fn cancel(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{let demand=RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()};if self.core.as_ref().unwrap().failed||!retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(None)}self.fail();Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
 fn fail(&mut self){let core=self.core.as_mut().unwrap();core.failed=true;core.receiver.cancel()}
 /// 🧹️ Transfers all owned decoder state into its paid retirement cursor.
 pub fn retire(mut self)->semio_framework_value::retirement::controlled::ControlledRetirement<Box<ReplayOrdinaryCore>>{semio_framework_value::retirement::controlled::ControlledRetirement::retain(self.core.take().unwrap())}
 /// 📐️ Quotes the next row decoder or terminal binding turn.
 pub fn advance_demands<S:ReplayFrameInput+?Sized>(&self,source:&S,body:usize)->Result<RetirementDemand,ValueError>{
  if source.original_source_identity()!=self.identity{return Err(invalid())}let core=self.core.as_ref().ok_or_else(invalid)?;if core.failed||core.ready{return Ok(Default::default())}if core.receiver.is_complete(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()})}let range=BatchRange{source,start:self.start};core.receiver.next_turn_demand(&range,body)
 }
 /// ⛽️ Bounds the next decoder turn including original-source lookup and document checks.
 pub fn advance_work<S:ReplayFrameInput+?Sized>(&self,source:&S,body:usize)->Result<u64,ValueError>{
  if source.original_source_identity()!=self.identity{return Err(invalid())}let core=self.core.as_ref().ok_or_else(invalid)?;let identity=self.document_len as u64+1;if core.failed||core.ready{return Ok(identity)}if core.receiver.is_complete(){let tool=core.row.as_ref().and_then(|row|row.transaction.as_ref()).map_or(0,|tx|tx.tool.len());return Ok(identity.saturating_add(self.document_len as u64).saturating_add(tool as u64).saturating_add(1))}let range=BatchRange{source,start:self.start};let demand=core.receiver.next_turn_demand(&range,body)?;let base=if core.receiver.row_ready(){1}else{core.receiver.next_turn_work()};Ok(identity.saturating_add((demand.copy_bytes as u64).saturating_add(12).saturating_mul(source.lookup_work().max(1))).saturating_add(base))
 }
 /// ⏭️ Reborrows the exact original source and advances one funded decoding or binding turn.
 pub fn advance<S:ReplayFrameInput+?Sized>(&mut self,source:&S,document:&str,effect:&mut RetainedAllocationEffect<'_>)->Result<(ReplayOrdinaryStep,RetainedCloneProgress),ValueError>{
  let empty=RetainedCloneProgress::default();let work=self.document_len as u64+1;if effect.remaining_work_units()?<work||!effect.performed(work)?{return Ok((ReplayOrdinaryStep::Runnable,empty))}if !self.source_matches(source,document){self.fail();return Err(invalid())}
  let core=self.core.as_mut().unwrap();if core.failed{return Ok((ReplayOrdinaryStep::Cancelled,empty))}if core.ready{return Ok((ReplayOrdinaryStep::Ready,empty))}
  if core.receiver.is_complete(){let demand=RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()};let tool=core.row.as_ref().and_then(|row|row.transaction.as_ref()).map_or(0,|tx|tx.tool.len());let work=(self.document_len as u64).saturating_add(tool as u64).saturating_add(1);if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work||!effect.performed(work)?{return Ok((ReplayOrdinaryStep::Runnable,empty))}let row=core.row.as_ref().ok_or_else(invalid)?;if row.document_id.0!=document||row.mutation_id.0.is_empty()||row.transaction.as_ref().is_some_and(|tx|semio_os_spr::atomic_group::is_atomic_backbone_tool(&tx.tool)){self.fail();return Err(invalid())}core.ready=true;return Ok((ReplayOrdinaryStep::Ready,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
  let range=BatchRange{source,start:self.start};let grant=effect.grant();let lookup=source.lookup_work().max(1);let remaining=effect.remaining_work_units()?;
  let base=if core.receiver.row_ready(){1}else{core.receiver.next_turn_work()};
  let body=grant.maximum_copy_bytes.min(usize::try_from((remaining.saturating_sub(base)/lookup).saturating_sub(12)).unwrap_or(usize::MAX));
  let demand=core.receiver.next_turn_demand(&range,body)?;
  let work=(demand.copy_bytes as u64).saturating_add(12).saturating_mul(lookup).saturating_add(base);
  if grant.maximum_copy_bytes==0||!retained_clone_grant_admits(grant,demand)||remaining<work||!effect.performed(work)?{return Ok((ReplayOrdinaryStep::Runnable,empty))}
  let mut child_grant=grant;child_grant.maximum_copy_bytes=body;
  let result=if core.receiver.row_ready(){core.receiver.take_row(&range,&mut core.row,child_grant,work)}else{core.receiver.step(&range,child_grant,work)};
  match result{Ok(receipt)=>Ok((ReplayOrdinaryStep::Runnable,receipt.unwrap_or_default())),Err(error)=>{self.fail();Err(error)}}
 }
}
impl Drop for ReplayOrdinaryAdmission{fn drop(&mut self){assert!(self.core.is_none()||std::thread::panicking(),"ordinary replay admission abandoned its owned decoder")}}
impl semio_framework_value::retirement::RetireOwned for ReplayOrdinaryCore{
 type RetirementCursor=semio_framework_value::retirement_fields_type!(RetainedCausalBatchReceiver,Option<MutationEnvelope>,bool,bool);
 fn retirement_ready(&self)->bool{use semio_framework_value::retirement::RetireOwned;self.receiver.retirement_ready()&&self.row.retirement_ready()&&self.ready.retirement_ready()&&self.failed.retirement_ready()}
 fn retirement_seed(self)->Self::RetirementCursor{let Self{receiver,row,ready,failed}=self;semio_framework_value::retirement_fields_seed!(receiver,row,ready,failed)}
 fn controlled_retirement_supported()->bool{semio_framework_value::retirement::support::controlled_retirement_supported::<Self>()}
 fn controlled_retirement_supported_in(path:&semio_framework_value::retirement::RetirementSupport<'_>)->bool{path.supports::<RetainedCausalBatchReceiver>()&&path.supports::<Option<MutationEnvelope>>()&&path.supports::<bool>()}
}
#[cfg(test)]
#[path="replay-ordinary-test.rs"]
mod tests;
