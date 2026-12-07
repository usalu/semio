//! 🏷️ Reserved preparation owns partial metadata, actual arguments and every admission receiver through original closure.

extern crate semio_os_kernel as store;

use semio_plugin_decl_app::{ArtifactApp,OriginalCompletionBirth};
use semio_plugin_decl_app::tool_contract::{ArtifactReservedToolInput,ArtifactReservedToolJobRequest,ArtifactReservedToolJob,ArtifactReservedJob,ArtifactToolCompletion};
use semio_framework_job::{StepContext,OriginalTurnFailure,InteractiveJob,InteractiveJobCloseStep};
use semio_framework_value::{DslValue,OriginalRetirementFailure,RetirementDemand,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,ValueError,ValueRefusalKind,retirement::arc_custody::ArcLease};
use semio_framework_value::retained_clone::{NativeAllocationIdentity,RetainedCloneClose};
use semio_plugin_job::original_steps::{funded,retired,retired_poll};
use semio_framework_pack_json::ArtifactCanonicalJsonTreeWireCursor;
use semio_plugin_instance_stores::stores_command_routes::AuthoringSeedWork;
use std::mem::{ManuallyDrop,size_of};

/// 🎯️ The initiating clipboard window only; later focus is never an implicit target.
pub fn clipboard_window_view<'a>(action: &str, view: Option<&'a semio_framework::ViewModel>) -> Option<&'a semio_framework::ViewModel> {
    view.filter(|view| matches!(action, "copy" | "cut" | "paste") && view.window_id.is_some())
}

type ActionWire=ArtifactCanonicalJsonTreeWireCursor<(String,Option<DslValue>)>;
type CacheRoots<A>=(ArcLease<<A as ArtifactApp>::Snapshot>,ArcLease<<A as ArtifactApp>::Config>,ArcLease<semio_plugin_decl_views::history_view::HistoryView>);
pub struct ReservedPreparation<A:ArtifactApp>{
 pub source:semio_framework::action_bus::OriginalToolSourceBinding,
 pub decoder:(NativeAllocationIdentity,u64),
 pub revision:[u8;32],
 meta:Option<(usize,usize,u32,Option<(semio_ui_locale::Locale,semio_ui_locale::Terminology)>)>,
 pub admission:ManuallyDrop<Option<semio_framework::ToolWireAdmission>>,
 pub wire_key:ManuallyDrop<Option<semio_framework::ToolFactoryKey>>,
 pub wire_schema:ManuallyDrop<Option<String>>,
 pub wire_cursor:ManuallyDrop<Option<semio_framework::action_bus::OriginalWireAdmission>>,
 pub wire_cursor_ready:bool,
 pub wire_construction:semio_framework_job::OriginalConstructionAdmission,
 pub admission_cursor:(usize,usize),
 pub admission_registration:Option<usize>,
 pub admission_decoded:usize,
 pub cache_roots:ManuallyDrop<Option<CacheRoots<A>>>,
 pub metadata:ManuallyDrop<Option<[Vec<u8>;9]>>,
 pub headers:ManuallyDrop<Option<[String;9]>>,
 metadata_sources:[[(usize,usize);2];9],
 metadata_bound:[bool;9],
 metadata_transferred:[bool;9],
 pub seed:Option<AuthoringSeedWork>,
 pub seed_output:ManuallyDrop<Option<String>>,
 pub completion_birth:OriginalCompletionBirth<A>,
 pub completion:ManuallyDrop<Option<ArtifactToolCompletion<A>>>,
 pub action_wire:ManuallyDrop<Option<ActionWire>>,
 pub action_returned:ManuallyDrop<Option<(String,Option<DslValue>)>>,
 pub raw_wire:ManuallyDrop<Option<Vec<u8>>>,
 pub input:ManuallyDrop<Option<ArtifactReservedToolInput>>,
 pub window_capture:ManuallyDrop<Option<semio_plugin_window_config_original::OriginalWindowConfigCapture>>,
 pub window_authority:ManuallyDrop<Option<semio_plugin_window_config::WindowConfigAuthority>>,
 pub snapshot_read:ManuallyDrop<Option<store::os_store::snapshot_read::SnapshotRead<A::Snapshot>>>,
 pub interaction_read:ManuallyDrop<Option<store::os_store::snapshot_read::SnapshotRead<store::InteractionState>>>,
 pub request:ManuallyDrop<Option<ArtifactReservedToolJobRequest<A>>>,
 pub body:ManuallyDrop<Option<Box<dyn ArtifactReservedJob+Send>>>,
 pub job:ManuallyDrop<Option<ArtifactReservedToolJob>>,
 retirement:RetainedCloneClose,
 closing:bool,
}
impl<A:ArtifactApp> ReservedPreparation<A>{
 fn shell_release_demand()->RetirementDemand{
  RetirementDemand{copy_bytes:size_of::<Option<Box<Self>>>(),release_bytes:size_of::<Self>(),depth:1,..Default::default()}
 }
 pub fn slot_close_demands(slot:&Option<Box<Self>>,birth:&Option<semio_framework_job::OriginalConstructionAdmission>,body:usize)->Result<RetirementDemand,ValueError>{
  match slot.as_ref(){
   None=>Ok(if birth.is_some(){RetirementDemand{copy_bytes:size_of::<semio_framework_job::OriginalConstructionAdmission>(),depth:1,..Default::default()}}else{Default::default()}),
   Some(owner) if owner.terminal_is_empty()=>Ok(Self::shell_release_demand()),
   Some(owner)=>owner.close_demands(body),
  }
 }
 pub fn close_slot(slot:&mut Option<Box<Self>>,birth:&mut Option<semio_framework_job::OriginalConstructionAdmission>,bus:&semio_framework::ActionBus,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  let Some(owner)=slot.as_mut()else{
   let Some(admission)=birth.as_mut()else{return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})};
   let step=admission.retire_step(cx)?;
   if admission.terminal_is_empty(){*birth=None}
   return Ok(step)
  };
  owner.validate(owner.revision,cx)?;
  if !owner.terminal_is_empty(){return owner.close_step(bus,cx)}
  let demand=Self::shell_release_demand();
  semio_framework_job::close_original_retained_step(cx,demand,|_|{
   drop(slot.take());
   RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()})),work:1}
  })
 }
 pub fn owns_birth(slot:&Option<Box<Self>>,birth:&Option<semio_framework_job::OriginalConstructionAdmission>,cx:&StepContext<'_>)->bool{slot.as_ref().is_some_and(|owner|owner.matches(cx))||birth.as_ref().is_some_and(|admission|admission.matches(cx))}
 pub fn admit(slot:&mut Option<Box<Self>>,birth:&mut Option<semio_framework_job::OriginalConstructionAdmission>,revision:[u8;32],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;
  if let Some(owner)=slot.as_ref(){owner.validate(revision,cx)?;return Ok(true)}
  let capacity_bytes=size_of::<Self>();
  let copy_bytes=capacity_bytes+2*size_of::<Box<Self>>();
  let source=semio_framework::action_bus::OriginalToolSourceBinding::borrow(cx);
  let admission=birth.get_or_insert_with(Default::default);
  let demand=semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes,capacity_bytes,release_bytes:0,depth:1};
  let settled=semio_framework_job::admit_original_construction_settled(cx,admission,slot,demand,1,|control,_|{
   let result=control.retirement_recipient_identity().ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"reserved preparation requires its original decoder recipient")).map(|recipient|{
    let owner=Box::write(Box::new_uninit(),Self{source,decoder:(control.ledger_identity(),recipient),revision,meta:None,admission:ManuallyDrop::new(None),wire_key:ManuallyDrop::new(None),wire_schema:ManuallyDrop::new(None),wire_cursor:ManuallyDrop::new(None),wire_cursor_ready:false,wire_construction:Default::default(),admission_cursor:(0,0),admission_registration:None,admission_decoded:0,cache_roots:ManuallyDrop::new(None),metadata:ManuallyDrop::new(Some(Default::default())),headers:ManuallyDrop::new(Some(Default::default())),metadata_sources:[[(0,0);2];9],metadata_bound:[false;9],metadata_transferred:[false;9],seed:None,seed_output:ManuallyDrop::new(None),completion_birth:Default::default(),completion:ManuallyDrop::new(None),action_wire:ManuallyDrop::new(None),action_returned:ManuallyDrop::new(None),raw_wire:ManuallyDrop::new(None),input:ManuallyDrop::new(None),window_capture:ManuallyDrop::new(None),window_authority:ManuallyDrop::new(None),snapshot_read:ManuallyDrop::new(None),interaction_read:ManuallyDrop::new(None),request:ManuallyDrop::new(None),body:ManuallyDrop::new(None),job:ManuallyDrop::new(None),retirement:Default::default(),closing:false});
    (owner,RetainedCloneProgress{copied_items:1,copied_bytes:copy_bytes,retained_capacity_bytes:capacity_bytes,..Default::default()})
   });
   RetainedWorkOutcome{result,work:1}
  })?;
  if settled{if let(Some(owner),Some(residue))=(slot.as_mut(),birth.take()){owner.wire_construction=residue}}
  Ok(settled)
 }
 pub fn validate(&self,revision:[u8;32],cx:&StepContext<'_>)->Result<(),ValueError>{if !self.matches(cx)||self.revision!=revision{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"reserved preparation requires its original caller, decoder and unchanged document revision"))}Ok(())}
 pub fn matches(&self,cx:&StepContext<'_>)->bool{self.source.matches(cx)&&cx.native_receiving_identity()==Some(self.decoder)}
 pub fn header_ready(&self,field:usize)->bool{self.metadata_transferred.get(field).copied().unwrap_or(false)}
 pub fn bind_meta(&mut self,actor:&str,instance:u32,axes:Option<(semio_ui_locale::Locale,semio_ui_locale::Terminology)>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(self.revision,cx)?;let identity=(actor.as_ptr() as usize,actor.len(),instance,axes);if let Some(bound)=self.meta{return if bound==identity{Ok(true)}else{Err(ValueError::invariant("reserved preparation requires its original actor and presentation context").into())}}
  let bytes=std::mem::size_of_val(&self.meta);let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}self.meta=Some(identity);cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;Ok(true)
 }
 pub fn bind_cache(&mut self,roots:(&std::sync::Arc<A::Snapshot>,&std::sync::Arc<A::Config>,&std::sync::Arc<semio_plugin_decl_views::history_view::HistoryView>),cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(self.revision,cx)?;if let Some(bound)=self.cache_roots.as_ref(){return if bound.0.0.as_ref().is_some_and(|root|std::sync::Arc::ptr_eq(root,roots.0))&&bound.1.0.as_ref().is_some_and(|root|std::sync::Arc::ptr_eq(root,roots.1))&&bound.2.0.as_ref().is_some_and(|root|std::sync::Arc::ptr_eq(root,roots.2)){Ok(true)}else{Err(ValueError::invariant("reserved preparation requires its original cache roots").into())}}
  let bytes=size_of::<CacheRoots<A>>();let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
  *self.cache_roots=Some((ArcLease::new(roots.0.clone()),ArcLease::new(roots.1.clone()),ArcLease::new(roots.2.clone())));cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;Ok(true)
 }
 /// 🗃️ The admitted snapshot root the cached read must agree with.
 pub fn snapshot_root(&self)->Option<&std::sync::Arc<A::Snapshot>>{self.cache_roots.as_ref().and_then(|roots|roots.0.0.as_ref())}
 /// 📤️ Hands the admitted cache roots to the request that retires them from now on.
 pub fn take_cache_roots(&mut self)->Option<(std::sync::Arc<A::Snapshot>,std::sync::Arc<A::Config>,std::sync::Arc<semio_plugin_decl_views::history_view::HistoryView>)>{let(snapshot,config,history)=self.cache_roots.take()?;Some((snapshot.0?,config.0?,history.0?))}
 pub fn copy_metadata(&mut self,field:usize,parts:[&str;2],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(self.revision,cx)?;if field>=9{return Err(ValueError::invariant("reserved metadata field exceeds its inventory").into())}
  let identities=parts.map(|part|(part.as_ptr()as usize,part.len()));if self.metadata_bound[field]&&self.metadata_sources[field]!=identities{return Err(ValueError::invariant("reserved metadata source changed during its granted copy").into())}
  if self.metadata_transferred[field]{return Ok(true)}
  let length=parts[0].len().checked_add(parts[1].len()).ok_or_else(||ValueError::invariant("reserved metadata extent overflow"))?;let target=&mut self.metadata.as_mut().ok_or_else(||ValueError::invariant("reserved metadata already transferred"))?[field];
  if target.len()==length&&self.metadata_bound[field]{return Ok(true)}let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(false)}
  if !self.metadata_bound[field]{if grant.maximum_capacity_bytes<length{return Ok(false)}target.try_reserve_exact(length).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"reserved metadata backing allocation refused"))?;self.metadata_sources[field]=identities;self.metadata_bound[field]=true;cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:target.capacity(),..Default::default()})?;return Ok(false)}
  let count=(length-target.len()).min(4096).min(grant.maximum_copy_bytes).min(cx.fuel_remaining()as usize);if count==0{return Ok(false)}let mut left=count;let mut offset=target.len();for part in parts{if offset>=part.len(){offset-=part.len();continue}let copied=left.min(part.len()-offset);target.extend_from_slice(&part.as_bytes()[offset..offset+copied]);left-=copied;offset=0;if left==0{break}}
  cx.consume_fuel(count as u64);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()})?;Ok(target.len()==length)
 }
 pub fn transfer_metadata(&mut self,field:usize,output:&mut String,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(self.revision,cx)?;if field>=9{return Err(ValueError::invariant("reserved metadata transfer exceeds its inventory").into())}if self.metadata_transferred[field]{return Ok(true)}
  let target=&mut self.metadata.as_mut().ok_or_else(||ValueError::invariant("reserved metadata was already retired"))?[field];let length=self.metadata_sources[field].iter().map(|(_,length)|*length).sum::<usize>();if !self.metadata_bound[field]||target.len()!=length{return Err(ValueError::invariant("reserved metadata transfer requires its complete original bytes").into())}if output.capacity()!=0{return Err(ValueError::invariant("reserved metadata receiving string is occupied").into())}
  let bytes=2*size_of::<String>();let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
  *output=unsafe{String::from_utf8_unchecked(std::mem::take(target))};self.metadata_transferred[field]=true;cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;Ok(true)
 }
 pub fn stage_header(&mut self,field:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(self.revision,cx)?;if field>=9{return Err(ValueError::invariant("reserved metadata transfer exceeds its inventory").into())}if self.metadata_transferred[field]{return Ok(true)}
  let source=&mut self.metadata.as_mut().ok_or_else(||ValueError::invariant("reserved metadata was already retired"))?[field];let length=self.metadata_sources[field].iter().map(|(_,length)|*length).sum::<usize>();if !self.metadata_bound[field]||source.len()!=length{return Err(ValueError::invariant("reserved metadata transfer requires its complete original bytes").into())}
  let target=&mut self.headers.as_mut().ok_or_else(||ValueError::invariant("reserved headers were already transferred"))?[field];if target.capacity()!=0{return Err(ValueError::invariant("reserved header receiver is occupied").into())}
  let bytes=2*size_of::<String>();let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
  *target=unsafe{String::from_utf8_unchecked(std::mem::take(source))};self.metadata_transferred[field]=true;cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;Ok(true)
 }
 pub fn begin_action(&mut self,args:&mut Option<DslValue>,maximum_items:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(self.revision,cx)?;if self.action_wire.is_some()||self.action_returned.is_some(){return Ok(true)}if !self.metadata_bound[1]||self.metadata.as_ref().unwrap()[1].len()!=self.metadata_sources[1].iter().map(|(_,length)|*length).sum::<usize>(){return Err(ValueError::invariant("reserved action verb is not completely admitted").into())}
  let bytes=size_of::<ActionWire>()+size_of::<Option<DslValue>>()+size_of::<usize>();let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
  let decoded_items=semio_plugin_retained_command_operation::typed_operation::bounded_json_items(args.as_ref(),maximum_items)?;
  let action=std::mem::take(&mut self.metadata.as_mut().unwrap()[1]);let action=unsafe{String::from_utf8_unchecked(action)};self.metadata_transferred[1]=true;*self.action_wire=Some(ActionWire::new((action,args.take())));self.admission_decoded=decoded_items;cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;Ok(true)
 }
 pub fn advance_action_wire(&mut self,maximum:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(self.revision,cx)?;if self.raw_wire.is_some()&&self.action_returned.is_some(){return Ok(true)}let owner=self.action_wire.as_mut().ok_or_else(||ValueError::invariant("reserved action wire has no original source"))?;
  if owner.phase()=="allocate"&&owner.measured_byte_length()>maximum{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"reserved action wire exceeds its declared input bound").into())}
  if owner.phase()=="sourceClose"{funded(cx,Default::default(),|effect|RetainedWorkPoll::Complete(owner.return_original(&mut self.action_returned,effect)))?;return Ok(false)}
  funded(cx,Default::default(),|effect|{let result=owner.advance(effect).map(|step|{*self.raw_wire=step.output;RetainedCloneStep::Progress(step.progress)});RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})})?;Ok(self.raw_wire.is_some()&&self.action_returned.is_some())
 }
 pub fn advance_builder(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(self.revision,cx)?;
  if self.job.is_some(){return Ok(true)}
  if self.body.is_none(){
   if self.request.as_ref().is_some_and(|request|matches!(request.input,Some(ArtifactReservedToolInput::OriginalPicker{..}))){A::build_original_picker_job(&mut self.request,&mut self.body,&mut self.wire_construction,cx)?;}
   else{A::build_reserved_tool_job(&mut self.request,&mut self.body,&mut self.wire_construction,cx)?;}
   return Ok(false)
  }
  if !self.wire_construction.terminal_is_empty(){self.wire_construction.retire_born_candidate_step(cx)?;return Ok(false)}
  ArtifactReservedToolJob::admit_boxed_original(&mut self.body,&mut self.job,cx)
 }
 /// 🤝️ Moves the built producer, its completion and its wire admission into the receiving slot in one paid step.
 pub fn handoff(&mut self,output:&mut Option<(ArtifactReservedToolJob,ArtifactToolCompletion<A>,semio_framework::ToolWireAdmission)>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(self.revision,cx)?;if output.is_some(){return Ok(true)}
  if self.job.is_none()||self.completion.is_none()||self.admission.is_none(){return Err(ValueError::invariant("reserved handoff requires its built producer, completion and admission").into())}
  let bytes=size_of::<Option<(ArtifactReservedToolJob,ArtifactToolCompletion<A>,semio_framework::ToolWireAdmission)>>();let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
  *output=Some((self.job.take().unwrap(),self.completion.take().unwrap(),self.admission.take().unwrap()));cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;Ok(true)
 }
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  let header=RetirementDemand{depth:1,..Default::default()};
  if let Some(capture)=self.window_capture.as_ref(){return if capture.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<semio_plugin_window_config_original::OriginalWindowConfigCapture>>(),..header})}else{capture.close_demands()}}
  if let Some(cursor)=self.wire_cursor.as_ref(){return if cursor.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<semio_framework::action_bus::OriginalWireAdmission>>(),..header})}else{cursor.close_demands(body)}}
  if !self.wire_construction.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<semio_framework_job::OriginalConstructionAdmission>(),..header})}
  if let Some(job)=self.job.as_ref(){return if job.terminal_is_empty(){Ok(header)}else{Ok(RetirementDemand{copy_bytes:job.next_close_copy_byte_demand()?,capacity_bytes:job.next_close_capacity_byte_demand(body)?,release_bytes:job.next_close_release_byte_demand()?,depth:job.next_close_depth_demand()?})}}
  if let Some(job)=self.body.as_ref(){return if job.terminal_is_empty(){Ok(RetirementDemand{release_bytes:std::mem::size_of_val(&**job),..header})}else{Ok(RetirementDemand{copy_bytes:job.next_close_copy_byte_demand()?,capacity_bytes:job.next_close_capacity_byte_demand(body)?,release_bytes:job.next_close_release_byte_demand()?,depth:job.next_close_depth_demand()?})}}
  if let Some(wire)=self.action_wire.as_ref(){return if wire.terminal_is_empty(){Ok(header)}else{wire.retirement_demands(body)}}
  if !self.completion_birth.terminal_is_empty(){return Ok(self.completion_birth.close_demands())}
  if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<()>(false,&None,body)}
  macro_rules! lane{($field:ident,$type:ty)=>{if self.$field.is_some(){return self.retirement.next_owner_demands::<$type>(true,&None,body)}};}
  lane!(window_authority,semio_plugin_window_config::WindowConfigAuthority);lane!(request,ArtifactReservedToolJobRequest<A>);lane!(input,ArtifactReservedToolInput);lane!(snapshot_read,store::os_store::snapshot_read::SnapshotRead<A::Snapshot>);lane!(interaction_read,store::os_store::snapshot_read::SnapshotRead<store::InteractionState>);lane!(cache_roots,CacheRoots<A>);lane!(admission,semio_framework::ToolWireAdmission);lane!(wire_key,semio_framework::ToolFactoryKey);lane!(wire_schema,String);lane!(action_returned,(String,Option<DslValue>));lane!(raw_wire,Vec<u8>);lane!(metadata,[Vec<u8>;9]);lane!(headers,[String;9]);lane!(seed_output,String);lane!(completion,ArtifactToolCompletion<A>);
  Ok(header)
 }
 pub fn close_step(&mut self,bus:&semio_framework::ActionBus,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  self.validate(self.revision,cx)?;self.closing=true;
  if let Some(capture)=self.window_capture.as_mut(){if !capture.terminal_is_empty(){capture.close_step(cx)?;return Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})}let bytes=size_of::<Option<semio_plugin_window_config_original::OriginalWindowConfigCapture>>();return semio_framework_job::close_original_retained_turn(cx,RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()},|_|{self.window_capture.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})),work:1}})}
  if let Some(cursor)=self.wire_cursor.as_mut(){if !cursor.terminal_is_empty(){let step=cursor.close_step(bus,cx)?;return Ok(InteractiveJobCloseStep::Pending{progress:step.progress()})}let bytes=size_of::<Option<semio_framework::action_bus::OriginalWireAdmission>>();return semio_framework_job::close_original_retained_turn(cx,RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()},|_|{self.wire_cursor.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})),work:1}})}
  if !self.wire_construction.terminal_is_empty(){self.wire_construction.close_step(cx)?;return Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})}
  if let Some(job)=self.job.as_mut(){if !job.terminal_is_empty(){job.begin_close();return job.close_step(cx)}return semio_framework_job::close_original_retained_turn(cx,RetirementDemand{depth:1,..Default::default()},|_|{self.job.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()})),work:1}})}
  if let Some(job)=self.body.as_mut(){if !job.terminal_is_empty(){job.begin_close();return job.close_step(cx)}let released_bytes=std::mem::size_of_val(&**job);return semio_framework_job::close_original_retained_turn(cx,RetirementDemand{release_bytes:released_bytes,depth:1,..Default::default()},|_|{self.body.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes,..Default::default()})),work:1}})}
  if let Some(wire)=self.action_wire.as_mut(){if !wire.terminal_is_empty(){let demand=wire.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;return retired(cx,demand,|effect|wire.close_step(effect).map(RetainedCloneStep::Progress))}return semio_framework_job::close_original_retained_turn(cx,RetirementDemand{depth:1,..Default::default()},|_|{self.action_wire.take();RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()})),work:1}})}
  if !self.completion_birth.terminal_is_empty(){return self.completion_birth.close_step(cx)}
  let demand=self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
  retired_poll(cx,demand,|effect|{
   if !self.retirement.is_empty(){let body=effect.grant().maximum_copy_bytes;return self.retirement.step_granted(body,effect)}
   macro_rules! lane{($field:ident)=>{if self.$field.is_some(){let turn=self.retirement.begin_granted(&mut self.$field,effect);return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(OriginalRetirementFailure::from),work:turn.work})}};}
   lane!(window_authority);lane!(request);lane!(input);lane!(snapshot_read);lane!(interaction_read);lane!(cache_roots);lane!(admission);lane!(wire_key);lane!(wire_schema);lane!(action_returned);lane!(raw_wire);lane!(metadata);lane!(headers);lane!(seed_output);lane!(completion);
   self.seed=None;RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,..Default::default()})),work:1})
  })
 }
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.window_capture.is_none()&&self.window_authority.is_none()&&self.wire_cursor.is_none()&&self.wire_construction.terminal_is_empty()&&self.wire_key.is_none()&&self.wire_schema.is_none()&&self.admission.is_none()&&self.cache_roots.is_none()&&self.metadata.is_none()&&self.headers.is_none()&&self.seed.is_none()&&self.seed_output.is_none()&&self.completion_birth.terminal_is_empty()&&self.completion.is_none()&&self.action_wire.is_none()&&self.action_returned.is_none()&&self.raw_wire.is_none()&&self.input.is_none()&&self.snapshot_read.is_none()&&self.interaction_read.is_none()&&self.request.is_none()&&self.body.is_none()&&self.job.is_none()&&self.retirement.is_empty()}
}
impl<A:ArtifactApp> Drop for ReservedPreparation<A>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"reserved preparation retains original sources or admission receivers before funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.window_capture);ManuallyDrop::drop(&mut self.window_authority);ManuallyDrop::drop(&mut self.wire_key);ManuallyDrop::drop(&mut self.wire_schema);ManuallyDrop::drop(&mut self.wire_cursor);ManuallyDrop::drop(&mut self.admission);ManuallyDrop::drop(&mut self.cache_roots);ManuallyDrop::drop(&mut self.metadata);ManuallyDrop::drop(&mut self.headers);ManuallyDrop::drop(&mut self.seed_output);ManuallyDrop::drop(&mut self.completion);ManuallyDrop::drop(&mut self.action_wire);ManuallyDrop::drop(&mut self.action_returned);ManuallyDrop::drop(&mut self.raw_wire);ManuallyDrop::drop(&mut self.input);ManuallyDrop::drop(&mut self.snapshot_read);ManuallyDrop::drop(&mut self.interaction_read);ManuallyDrop::drop(&mut self.request);ManuallyDrop::drop(&mut self.body);ManuallyDrop::drop(&mut self.job);}}}}

#[cfg(test)]
mod clipboard_window_tests {
    #[test]
    fn original_window_is_selected_from_neutral_cases() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️clipboard-window.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let mut view = semio_framework::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
            view.window_id = case["window"].as_str().map(str::to_owned);
            view.focused_window_id = case["focused"].as_str().map(str::to_owned);
            let selected = super::clipboard_window_view(case["action"].as_str().unwrap(), Some(&view)).and_then(|view| view.window_id.as_deref());
            assert_eq!(selected, case["expected"].as_str());
        }
    }
}
