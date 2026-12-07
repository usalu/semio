//! 🧩️ Export retains actual parent and child source custody before lending a Drawing graph to its core.
use super::{invalid, paid, sum};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, retained_clone::RetainedCloneGrant};
use semio_os_kernel::os_store::snapshot_read::SnapshotRead;
use semio_s_artifact_layout_layout_engine_export::{LayoutExportJob, LayoutExportTurn};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;

pub const MAX_DRAWING_SOURCES: usize = semio_s_artifact_layout_layout_engine_export::MAX_LAYOUT_EXPORT_PAGES + 1;
use semio_plugin::app::vector_read::ChildVectorAdmissionProvider;
use semio_plugin::app::{MemberKeyRef,child_read::{OriginalChildMemberLookup,ChildReadCursor,ChildReadStamp,ChildReadSourceCustody}};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::vector_source::DRAWING_CHILD_VECTOR_READ;
use semio_s_artifact_layout_layout_model::{DrawingSourceAddress,drawing_member_at,drawing_read_at,drawing_read_demand,drawing_member::source::reference::LAYOUT_DRAWING_REFERENCE_LENDER};
use semio_framework_io_ports::{erase_child_admission_source};
use semio_framework_value::retirement::{RetireOwned,RetirementCursor};
pub type ParentSource=semio_framework_value::retained_clone::RetainedCloneSource<LayoutSnapshot,SnapshotRead<LayoutSnapshot>>;
#[derive(semio_framework_value::RetireOwned)]pub struct DrawingOwners{lookup:Option<OriginalChildMemberLookup>,qualification:Option<ChildReadCursor>,custody:ChildReadSourceCustody<DrawingSnapshot>}
pub struct OriginalExportDrawingRead{owners:DrawingOwners,stamp:Option<ChildReadStamp>,phase:u8}
impl RetireOwned for OriginalExportDrawingRead{type RetirementCursor=<DrawingOwners as RetireOwned>::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{self.owners.retirement_seed()}fn retirement_birth_bytes(&self)->Option<usize>{self.owners.retirement_birth_bytes()}fn controlled_retirement_supported()->bool{true}}
pub struct OriginalExportDrawingContext<'a>{pub snapshot:&'a LayoutSnapshot,pub children:&'a semio_plugin::app::ChildContentView,pub operation:&'a semio_plugin::AppOperationContext}
pub fn settle_ready_borrow(cx:&mut StepContext<'_>,borrowed:RetainedCloneProgress,borrow_work:u128,action:Option<(Result<RetainedCloneProgress,ValueError>,u128)>)->Result<(),OriginalTurnFailure>{
 let Some((result,work))=action else{cx.consume_fuel(u64::try_from(borrow_work).unwrap_or(u64::MAX));cx.consume_retained(borrowed)?;return Ok(())};
 cx.consume_fuel(u64::try_from(work.max(borrow_work)).unwrap_or(u64::MAX));
 let combine=|p:RetainedCloneProgress|RetainedCloneProgress{copied_items:p.copied_items.max(borrowed.copied_items),copied_bytes:p.copied_bytes+borrowed.copied_bytes,retained_capacity_bytes:p.retained_capacity_bytes+borrowed.retained_capacity_bytes,released_bytes:p.released_bytes+borrowed.released_bytes};
 match result{Ok(p)=>cx.consume_retained(combine(p))?,Err(error)=>{let p=combine(error.retained_progress());return Err(OriginalTurnFailure::debit_original(error.with_retained_progress(p),cx))}}Ok(())
}
impl OriginalExportDrawingRead{
 const HEADER:usize=2*std::mem::size_of::<Self>();
 pub fn new()->Self{Self{owners:DrawingOwners{lookup:None,qualification:None,custody:ChildReadSourceCustody::new()},stamp:None,phase:0}}
 pub fn ready(&self)->bool{self.phase==4}
 pub fn demand(&self,parent:&ParentSource,address:DrawingSourceAddress,input:&OriginalExportDrawingContext<'_>)->Result<RetirementDemand,ValueError>{
  let header=RetirementDemand{copy_bytes:Self::HEADER,depth:1,..Default::default()};
  if self.phase==0{return sum(header,OriginalChildMemberLookup::birth_demand())}if self.ready(){return Ok(Default::default())}
  let parent=parent.try_borrow()?;if parent.get()as*const _!=input.snapshot as*const _{return Err(invalid("export Drawing parent differs from original retained snapshot"))}
  let ordinal=ordinal(address)?;let member=drawing_member_at(parent.get(),address)?.ok_or_else(||invalid("export original Drawing member is absent"))?;
  let key=MemberKeyRef::root(if ordinal==0{"backgroundDrawing"}else{"pages"},&member.handle.child_id);let lookup=self.owners.lookup.as_ref().ok_or_else(||invalid("export Drawing lookup is absent"))?;
  let child=if !lookup.ready(){lookup.next_demand::<DrawingSnapshot,_>(parent,input.children,key,input.operation)?}else if self.owners.qualification.is_none(){ChildReadCursor::birth_demand()}else{let original=erase_child_admission_source(parent,0x4c41594f);lookup.quote_ready_receiving::<DrawingSnapshot,_>(parent,input.children,key,input.operation,|read|{if self.stamp.is_none(){self.owners.qualification.as_ref().ok_or_else(||invalid("export Drawing qualifier is absent"))?.next_demand(original,&LAYOUT_DRAWING_REFERENCE_LENDER,ordinal,read,&DRAWING_CHILD_VECTOR_READ.native.identity)}else{self.owners.custody.next_admit_demand()}})?};sum(header,child)
 }
 pub fn advance(&mut self,parent:&ParentSource,address:DrawingSourceAddress,input:OriginalExportDrawingContext<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.ready(){return Ok(true)}let demand=self.demand(parent,address,&input)?;if cx.should_yield()||cx.is_cancelled()||cx.retained_grant().maximum_items<3||!cx.retained_work_can_enter(demand){return Ok(false)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:Self::HEADER,..Default::default()})?;
  if self.phase==0{let(cursor,p)=OriginalChildMemberLookup::admit(cx.retained_grant())?;self.owners.lookup=Some(cursor);cx.consume_retained(p)?;cx.consume_fuel(1);self.phase=1;return Ok(false)}
  let parent=parent.try_borrow()?;if parent.get()as*const _!=input.snapshot as*const _{return Err(invalid("export Drawing parent differs from original retained snapshot").into())}let member=drawing_member_at(parent.get(),address)?.ok_or_else(||invalid("export original Drawing member is absent"))?;let ordinal=ordinal(address)?;
  let key=MemberKeyRef::root(if ordinal==0{"backgroundDrawing"}else{"pages"},&member.handle.child_id);
  let lookup=self.owners.lookup.as_mut().ok_or_else(||invalid("export Drawing lookup is absent"))?;
  if !lookup.ready(){let step=lookup.advance::<DrawingSnapshot,_>(parent,input.children,key,input.operation,cx.retained_grant());cx.consume_work(u128::from(lookup.last_turn_work()));paid(cx,step,|step|step.progress)?;return Ok(false)}
  if self.owners.qualification.is_none(){let(cursor,p)=ChildReadCursor::admit(cx.retained_grant())?;self.owners.qualification=Some(cursor);cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)}
  let loan=lookup.borrow_ready_demand::<DrawingSnapshot>();let turn=lookup.borrow_ready::<DrawingSnapshot,_>(parent,input.children,key,input.operation,cx.retained_grant());
  let borrowed=match turn.result{Ok(value)=>value,Err(error)=>{cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));return Err(OriginalTurnFailure::debit_original(error,cx))}};
  let read=borrowed.read.ok_or_else(||invalid("export ready Drawing lookup has no read"))?;
  let grant=RetainedCloneGrant{maximum_copy_bytes:cx.retained_grant().maximum_copy_bytes-loan.copy_bytes,..cx.retained_grant()};
  let action=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneProgress,ValueError>{
   if let Some(stamp)=self.stamp.as_ref(){let step=DRAWING_CHILD_VECTOR_READ.native.admit_original_source(&read,stamp,&mut self.owners.custody,effect)?;if self.owners.custody.ready(){self.phase=4}Ok(step.progress())}
   else{let step=DRAWING_CHILD_VECTOR_READ.native.qualify(erase_child_admission_source(parent,0x4c41594f),&LAYOUT_DRAWING_REFERENCE_LENDER,ordinal,&read,self.owners.qualification.as_mut().unwrap(),effect)?;if let Some(stamp)=step.stamp{self.stamp=Some(stamp)}Ok(step.progress)}
  })?;
  settle_ready_borrow(cx,borrowed.progress,turn.work,action)?;Ok(self.ready())
 }
 pub fn provider_demand()->Result<RetirementDemand,ValueError>{sum(ChildVectorAdmissionProvider::<DrawingSnapshot>::demand(),drawing_read_demand())}
 fn with_core_read<T>(&self,parent:&ParentSource,address:DrawingSourceAddress,cx:&mut StepContext<'_>,drive:impl FnOnce(&semio_framework_io_ports::ChildAdmissionRead<'_>,&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->Result<Option<T>,OriginalTurnFailure>{
  if !self.ready(){return Err(invalid("export Drawing source custody is not ready").into())}let demand=Self::provider_demand()?;if cx.should_yield()||cx.is_cancelled()||cx.retained_grant().maximum_items<4||!cx.retained_work_can_enter(demand){return Ok(None)}
  let issued=DRAWING_CHILD_VECTOR_READ.admission_provider(&self.owners.custody,ordinal(address)?,cx.retained_grant());let(provider,p)=paid(cx,issued,|step|step.1)?;
  let _=p;let routed=drawing_read_at(parent.try_borrow()?.get(),address,&provider,provider.address(),cx.retained_grant());let routed=paid(cx,routed,|step|step.progress)?;let read=routed.read.ok_or_else(||invalid("export qualified original Drawing route returned no read"))?;
  drive(&read,cx).map(Some)
 }
 pub fn advance_core(&self,parent:&ParentSource,address:DrawingSourceAddress,inner:&mut LayoutExportJob,cx:&mut StepContext<'_>)->Result<semio_s_artifact_layout_layout_engine_export::LayoutExportWorkTurn,OriginalTurnFailure>{Ok(self.with_core_read(parent,address,cx,|read,cx|inner.advance_original_work(cx,Some(read)))?.unwrap_or(semio_s_artifact_layout_layout_engine_export::LayoutExportWorkTurn::Pending))}
 pub fn step_core<'a>(&self,parent:&ParentSource,address:DrawingSourceAddress,inner:&'a mut LayoutExportJob,cx:&mut StepContext<'_>)->LayoutExportTurn<'a>{Ok(self.with_core_read(parent,address,cx,|read,cx|inner.step_with_drawing_read(cx,Some(read)))?.flatten())}

}
pub fn ordinal(address:DrawingSourceAddress)->Result<usize,ValueError>{match address{DrawingSourceAddress::Document=>Ok(0),DrawingSourceAddress::Page(index)=>index.checked_add(1).filter(|ordinal|*ordinal<MAX_DRAWING_SOURCES).ok_or_else(||invalid("export original Drawing page address exceeds its bound"))}}
