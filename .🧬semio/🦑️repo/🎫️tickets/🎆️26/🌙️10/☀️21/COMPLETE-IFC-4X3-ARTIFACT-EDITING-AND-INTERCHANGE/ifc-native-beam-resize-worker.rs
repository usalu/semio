//! 🧵 Retained single-publication candidate for a scoped rectangular beam resize.
use super::beam_affine::{AffineError,AffineQuery,AffineWork};
use super::beam_resize::{BeamResizeAdmission,BeamResizePlan,BeamResizeQuery,ResizeRectangularBeam,ACTION};
use super::beam_resize_command_input::parse_command;
use crate::details::{SourceStaging,closed_in_source,funded_turn,owned_step,settled,IfcPublication,SnapshotLease,SnapshotSource};
use crate::editor::{Ifc4x3AnyEditor,Ifc4x3EditCommand};
use crate::protocol;
use semio_framework_job::{admit_original_construction_resumable_step,original_construction_settled_quote,InteractiveJobCloseStep,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalConstructionStatus,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{DslValue,RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::{retained_clone_grant_admits,RetainedCloneClose,RetainedCloneProgress,RetainedCloneStep};
use semio_plugin::{EditorApp,Emit};
use semio_plugin::retained_command::{ArtifactCommandInputs,ArtifactCommandWork,ArtifactCommandWorkStep,ArtifactRetainedWorkCapacity};
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot;
use semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::schema::mutations::IfcMutation;
use std::{mem::size_of,sync::Arc};

const CAPACITY:ArtifactRetainedWorkCapacity=ArtifactRetainedWorkCapacity::for_invertible_items(3);
#[derive(Clone,Copy)]
struct Binding{original:OriginalSourceBinding,pointer:usize,revision:[u8;32],instance:u32,operation:u64,generation:u64}
semio_framework_value::artifact_retire_leaf!(Binding);
#[derive(Clone,Copy,Default)]
enum Phase{#[default] Parse,Source,ScopeInit,Scope,AffineInit,Affine,Batch,BatchFill,Wire,Emit,Done}
#[derive(Default)]
pub struct BeamResizeWork{
 original:Option<DslValue>,received:bool,command:Option<ResizeRectangularBeam>,binding:Option<Binding>,
 admission:Option<SourceStaging<IfcSnapshot,SnapshotLease>>,unborn:Option<SnapshotLease>,publication:IfcPublication,
 scope:Option<BeamResizePlan>,scoped:Option<BeamResizeAdmission>,affine:Option<AffineWork>,pending:Option<Vec<IfcMutation>>,
 retirement:RetainedCloneClose,construction:OriginalConstructionAdmission,phase:Phase,closing:bool,
}
fn invalid(code:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,code)}
fn affine_error(error:AffineError)->ValueError{let(kind,code)=match error{AffineError::Unsupported=>(ValueRefusalKind::UnsupportedOwner,"beam.affine-unsupported"),AffineError::Limit=>(ValueRefusalKind::WorkLimit,"beam.affine-limit"),AffineError::Cancelled=>(ValueRefusalKind::Canceled,"beam.cancelled"),AffineError::Stale=>(ValueRefusalKind::InvalidValue,"beam.stale"),_ =>(ValueRefusalKind::InvalidValue,"beam.affine-invalid")};ValueError::literal(kind,code)}
fn fixed(bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()}}
fn fits(cx:&StepContext<'_>,d:RetirementDemand)->bool{!cx.should_yield()&&cx.fuel_remaining()>0&&retained_clone_grant_admits(cx.retained_grant(),d)}
fn pay(cx:&mut StepContext<'_>,d:RetirementDemand)->Result<(),OriginalTurnFailure>{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,..Default::default()})?;cx.consume_fuel(1);Ok(())}
fn batch_construction()->OriginalConstructionDemand{OriginalConstructionDemand{items:1,copy_bytes:size_of::<Vec<IfcMutation>>(),capacity_bytes:3*size_of::<IfcMutation>(),release_bytes:0,depth:1}}
#[cfg(test)]
thread_local!{static TEST_RESERVE_COUNT:std::cell::Cell<usize>=const{std::cell::Cell::new(3)};}
fn reserve_count()->usize{#[cfg(test)]{return TEST_RESERVE_COUNT.with(std::cell::Cell::get)}#[cfg(not(test))]{3}}

impl BeamResizeWork{
 fn stage(&self)->&'static str{match self.phase{Phase::Parse|Phase::Source=>"ifc-beam-source",Phase::ScopeInit|Phase::Scope=>"ifc-beam-ownership",Phase::AffineInit|Phase::Affine=>"ifc-beam-geometry",Phase::Batch|Phase::BatchFill=>"ifc-beam-batch",Phase::Wire|Phase::Emit|Phase::Done=>"ifc-beam-publication"}}
 fn drive_batch(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let status=admit_original_construction_resumable_step(cx,&mut self.pending,&mut self.construction,batch_construction(),1,|_,actual|{let mut target=Vec::<IfcMutation>::new();let result=target.try_reserve_exact(reserve_count()).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"beam.mutations-allocation")).and_then(|()|{let bytes=target.capacity().checked_mul(size_of::<IfcMutation>()).ok_or_else(||invalid("beam.capacity-overflow"))?;*actual=Some(bytes);Ok((target,RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Vec<IfcMutation>>(),retained_capacity_bytes:bytes,..Default::default()}))});RetainedWorkOutcome{result,work:1}})?;
  match status{OriginalConstructionStatus::Ready=>Ok(true),OriginalConstructionStatus::Pending=>Ok(false),OriginalConstructionStatus::Failed=>Err(self.construction.failure_refusal("beam mutation vector").into())}
 }
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.construction.terminal_is_empty(){return Ok(self.construction.close_demand())}
  if self.publication.codec_live(){return self.publication.close_demands()}
  if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<DslValue>(false,&None,body)}
  if self.original.is_some(){return self.retirement.next_owner_demands::<DslValue>(true,&None,body)}
  if self.pending.is_some(){return self.retirement.next_owner_demands::<Vec<IfcMutation>>(true,&None,body)}
  if self.affine.is_some(){return self.retirement.next_owner_demands::<AffineWork>(true,&None,body)}
  if self.scope.is_some(){return self.retirement.next_owner_demands::<BeamResizePlan>(true,&None,body)}
  if self.scoped.is_some(){return self.retirement.next_owner_demands::<BeamResizeAdmission>(true,&None,body)}
  if self.command.is_some(){return self.retirement.next_owner_demands::<ResizeRectangularBeam>(true,&None,body)}
  if self.binding.is_some(){return self.retirement.next_owner_demands::<Binding>(true,&None,body)}
  if let Some(admission)=self.admission.as_ref(){return admission.close_demand()}
  if self.unborn.is_some(){return self.retirement.next_owner_demands::<SnapshotLease>(true,&None,body)}
  if let Some(source)=self.publication.view.source.as_ref().filter(|source|!source.terminal_is_empty()){return source.next_close_demand(body)}
  Ok(RetirementDemand{depth:1,..Default::default()})
 }
 fn close_owned(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
  if self.publication.codec_live(){return self.publication.close_codec(effect)}
  if !self.retirement.is_empty(){return settled(self.retirement.step_granted(4096,effect))}
  macro_rules! retire {($slot:expr)=>{return owned_step(self.retirement.begin_granted($slot,effect),"beam.resize-retire")};}
  if self.original.is_some(){retire!(&mut self.original)}if self.pending.is_some(){retire!(&mut self.pending)}
  if self.affine.is_some(){retire!(&mut self.affine)}if self.scope.is_some(){retire!(&mut self.scope)}if self.scoped.is_some(){retire!(&mut self.scoped)}if self.command.is_some(){retire!(&mut self.command)}if self.binding.is_some(){retire!(&mut self.binding)}
  if let Some(admission)=self.admission.as_mut(){let turn=admission.close_into(&mut self.unborn,&mut self.publication.view.source,4096,effect);if admission.terminal_is_empty(){self.admission=None}return turn}
  if self.unborn.is_some(){retire!(&mut self.unborn)}
  if let Some(source)=self.publication.view.source.as_mut().filter(|source|!source.terminal_is_empty()){return settled(source.close_step(4096,effect))}
  RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}
 }
 fn authority(&self,input:&ArtifactCommandInputs<'_,EditorApp<Ifc4x3AnyEditor>>,cx:&StepContext<'_>)->Result<(),ValueError>{
  let owner=input.snapshot_owner.ok_or_else(||invalid("beam.source-owner"))?;if !std::ptr::eq(owner.as_ref(),input.snapshot){return Err(invalid("beam.source-owner"))}
  if let Some(b)=self.binding{if !b.original.matches(cx)||b.pointer!=input.snapshot as *const _ as usize||b.revision!=input.operation.canonical_base_revision||b.instance!=input.operation.app_instance_id||b.operation!=input.operation.operation_id||b.generation!=input.operation.generation{return Err(invalid("beam.stale"))}}
  Ok(())
 }
}
impl ArtifactCommandWork<EditorApp<Ifc4x3AnyEditor>> for BeamResizeWork{
 fn tool_id(&self)->&'static str{ACTION}
 fn original_wire_demands(&self,_:&[u8],_:usize)->Result<Option<RetirementDemand>,ValueError>{Ok(Some(fixed(0)))}
 fn receive_original_wire(&mut self,_:&[u8],_:&mut StepContext<'_>)->Result<Option<Ifc4x3EditCommand>,OriginalTurnFailure>{Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"beam.original-command-required").into())}
 fn receive_original_command(&mut self,command:&mut Ifc4x3EditCommand,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.received{return Ok(true)}if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"beam.cancelled").into())}let demand=fixed(2*size_of::<DslValue>()+size_of::<bool>());if !fits(cx,demand){return Ok(false)}
  let Ifc4x3EditCommand::ResizeRectangularBeam{application}=command else{return Err(invalid("beam.command").into())};pay(cx,demand)?;self.original=Some(std::mem::replace(application,DslValue::Null));self.received=true;Ok(true)
 }
 fn extent(&self,command:&Ifc4x3EditCommand,_:&IfcSnapshot,_:&protocol::InteractionState,_:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Ifc4x3AnyEditor>>>)->Option<usize>{matches!(command,Ifc4x3EditCommand::ResizeRectangularBeam{..}).then_some(CAPACITY.work_items())}
 fn work_demands(&self,_:&ArtifactCommandInputs<'_,EditorApp<Ifc4x3AnyEditor>>,_:usize)->Result<RetirementDemand,ValueError>{
  match self.phase{
   Phase::Parse=>Ok(fixed(size_of::<ResizeRectangularBeam>()+size_of::<Binding>())),
   Phase::Source=>match self.admission.as_ref(){Some(admission)=>{let mut d=admission.next_demand()?;d.copy_bytes=d.copy_bytes.max(size_of::<Arc<IfcSnapshot>>());Ok(d)},None=>{let d=SnapshotSource::borrowed_constructor_demand::<SnapshotLease>();Ok(RetirementDemand{copy_bytes:size_of::<Arc<IfcSnapshot>>(),capacity_bytes:d.capacity_bytes,depth:d.depth.max(1),..Default::default()})}},
   Phase::ScopeInit|Phase::Scope=>Ok(fixed(size_of::<BeamResizePlan>()+size_of::<BeamResizeAdmission>())),
   Phase::AffineInit|Phase::Affine=>Ok(fixed(size_of::<AffineWork>())),
   Phase::Batch=>{let (d,_)=original_construction_settled_quote::<Vec<IfcMutation>>(batch_construction(),1)?;Ok(RetirementDemand{copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth,..Default::default()})},
   Phase::BatchFill=>Ok(fixed(size_of::<Vec<IfcMutation>>()+3*size_of::<IfcMutation>())),
   Phase::Wire=>self.publication.demands(),Phase::Emit|Phase::Done=>Ok(fixed(size_of::<Vec<IfcMutation>>())),
  }
 }
 fn step(&mut self,input:&ArtifactCommandInputs<'_,EditorApp<Ifc4x3AnyEditor>>,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<EditorApp<Ifc4x3AnyEditor>>,OriginalTurnFailure>{
  if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"beam.cancelled").into())}if self.closing{return Err(invalid("beam.closing").into())}self.authority(input,cx)?;
  let demand=self.work_demands(input,4096)?;if !fits(cx,demand){return Ok(ArtifactCommandWorkStep::Pending{stage:"ifc-beam-grant",preview:b""})}
  match self.phase{
   Phase::Parse=>{let command=parse_command(self.original.as_ref().ok_or_else(||invalid("beam.original"))?)?;if command.expected_revision!=input.operation.canonical_base_revision||command.instance_id!=input.operation.app_instance_id{return Err(invalid("beam.stale").into())}pay(cx,demand)?;self.binding=Some(Binding{original:OriginalSourceBinding::borrow(cx),pointer:input.snapshot as *const _ as usize,revision:command.expected_revision,instance:command.instance_id,operation:input.operation.operation_id,generation:input.operation.generation});self.command=Some(command);self.phase=Phase::Source;},
   Phase::Source=>{let owner=input.snapshot_owner.ok_or_else(||invalid("beam.source-owner"))?;if self.admission.is_none(){self.admission=Some(SourceStaging::borrowed(SnapshotLease::new(Arc::clone(owner))));pay(cx,fixed(size_of::<Arc<IfcSnapshot>>()))?}else{let admission=self.admission.as_mut().ok_or_else(||invalid("beam.source"))?;if admission.terminal_is_empty(){if self.publication.view.source.is_none(){return Err(invalid("beam.source").into())}self.admission=None;self.phase=Phase::ScopeInit;pay(cx,fixed(0))?}else if funded_turn(cx,|effect|admission.advance(&mut self.publication.view.source,effect))?.is_none(){return Ok(ArtifactCommandWorkStep::Pending{stage:"ifc-beam-source",preview:b""})}}},
   Phase::ScopeInit=>{let command=self.command.ok_or_else(||invalid("beam.command"))?;let source=self.publication.view.source.as_ref().ok_or_else(||invalid("beam.source"))?.try_authority()?.get()?;pay(cx,demand)?;self.scope=Some(BeamResizePlan::new(source,BeamResizeQuery{entity_id:command.entity_id,expected_revision:command.expected_revision,instance_id:command.instance_id}).map_err(invalid)?);self.phase=Phase::Scope;},
   Phase::Scope=>{let command=self.command.ok_or_else(||invalid("beam.command"))?;let source=self.publication.view.source.as_ref().ok_or_else(||invalid("beam.source"))?.try_authority()?.get()?;pay(cx,demand)?;if let Some(scoped)=self.scope.as_mut().ok_or_else(||invalid("beam.scope"))?.step(source,command.expected_revision,command.instance_id,false).map_err(invalid)?{self.scoped=Some(scoped);self.phase=Phase::AffineInit}},
   Phase::AffineInit=>{let command=self.command.ok_or_else(||invalid("beam.command"))?;let scoped=self.scoped.ok_or_else(||invalid("beam.scope"))?;let (body,solid,profile)=scoped.affine_ids();let source=self.publication.view.source.as_ref().ok_or_else(||invalid("beam.source"))?.try_authority()?.get()?;pay(cx,demand)?;self.affine=Some(AffineWork::new(source,AffineQuery{beam:command.entity_id,body,solid,profile,revision:command.expected_revision,instance:command.instance_id,length:command.length,width:command.width,height:command.height}).and_then(|work|work.with_sorted(source,scoped.sorted_roster())).map_err(affine_error)?);self.phase=Phase::Affine;},
   Phase::Affine=>{let command=self.command.ok_or_else(||invalid("beam.command"))?;let source=self.publication.view.source.as_ref().ok_or_else(||invalid("beam.source"))?.try_authority()?.get()?;pay(cx,demand)?;if self.affine.as_mut().ok_or_else(||invalid("beam.affine"))?.step(source,command.expected_revision,command.instance_id,false).map_err(affine_error)?.is_some(){self.phase=Phase::Batch}},
   Phase::Batch=>{let before=cx.retained_progress();let fuel=cx.fuel_remaining();if self.drive_batch(cx)?{self.phase=Phase::BatchFill}else{return Ok(if cx.retained_progress()!=before||cx.fuel_remaining()<fuel{ArtifactCommandWorkStep::Progress{stage:"ifc-beam-batch",preview:b""}}else{ArtifactCommandWorkStep::Pending{stage:"ifc-beam-batch",preview:b""}})}},
   Phase::BatchFill=>{let command=self.command.ok_or_else(||invalid("beam.command"))?;let source=self.publication.view.source.as_ref().ok_or_else(||invalid("beam.source"))?.try_authority()?.get()?;let edits=self.scoped.ok_or_else(||invalid("beam.scope"))?.mutations(source,command,command.expected_revision,command.instance_id,false).map_err(invalid)?;let pending=self.pending.as_mut().ok_or_else(||invalid("beam.pending"))?;if !pending.is_empty()||pending.capacity()<3{return Err(invalid("beam.mutations-capacity").into())}pay(cx,demand)?;pending.extend(edits);self.phase=Phase::Wire;},
   Phase::Wire=>{if self.publication.advance(self.pending.as_deref().ok_or_else(||invalid("beam.pending"))?,CAPACITY,cx)?{self.phase=Phase::Emit}},
   Phase::Emit=>{pay(cx,demand)?;if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"beam.cancelled").into())}self.authority(input,cx)?;let mut emit=Emit::default();emit.artifact_mutations=self.pending.take().ok_or_else(||invalid("beam.pending"))?;self.phase=Phase::Done;return Ok(ArtifactCommandWorkStep::Complete(emit))},
   Phase::Done=>return Err(invalid("beam.finished").into()),
  }
  Ok(ArtifactCommandWorkStep::Progress{stage:self.stage(),preview:b""})
 }
 fn begin_close(&mut self){self.closing=true}
 fn terminal_is_empty(&self)->bool{self.original.is_none()&&self.command.is_none()&&self.binding.is_none()&&self.scope.is_none()&&self.scoped.is_none()&&self.affine.is_none()&&self.pending.is_none()&&self.admission.is_none()&&self.unborn.is_none()&&self.retirement.is_empty()&&self.construction.terminal_is_empty()&&!self.publication.codec_live()&&self.publication.view.source.as_ref().is_none_or(SnapshotSource::terminal_is_empty)}
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(4096)?.copy_bytes)}
 fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.close_demand(body.min(4096))?.capacity_bytes)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(4096)?.release_bytes)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(4096)?.depth)}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{if !self.closing{return Ok(InteractiveJobCloseStep::Blocked)}if self.terminal_is_empty(){return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})}if self.construction.pending_recovery().is_some(){let before=cx.retained_progress();self.drive_batch(cx)?;let after=cx.retained_progress();return Ok(InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes}})}if !self.construction.terminal_is_empty(){let step=self.construction.retire_step(cx)?;return Ok(InteractiveJobCloseStep::Pending{progress:step.progress()})}let demand=self.close_demand(cx.retained_grant().maximum_copy_bytes.min(4096))?;closed_in_source(cx,demand,|effect|self.close_owned(effect))}
}

#[cfg(test)]
#[path="ifc-native-beam-resize-worker-tests.rs"]
mod tests;
