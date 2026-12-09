//! 🎟️ Actual action parser slots retain unused original arguments and faults through paid receiving retirement.
use semio_framework_value::DslValue;
use semio_framework::Fault;
use semio_framework_job::{OriginalCallerSourceLoan,OriginalSourceBinding,StepContext};
use semio_plugin_ownership::bounded_ownership::{original_lifecycle_step,plugin_effect_close,PluginLifecycleFailure,PluginLifecycleStep};
use semio_framework_value::{RetireOwned, RetirementDemand, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
use crate::stores_components::ActionIngress;
use semio_plugin_decl_app::ArtifactApp;

/// 🫴️ Original parser input is transferred only by the receiving caller, never by a structural copy.
#[derive(RetireOwned)]
pub struct ActionIngressSource{pub original_typing_ready:bool,pub original_typing_control_ready:bool,pub original_press_selected:bool,pub original_press_result:Option<bool>,pub original_tool_dispatch:Option<bool>,pub original_press_tag:Option<semio_plugin_tool_machine::ScrubTag>,pub original_tool_tag:Option<semio_plugin_tool_machine::ToolTag>,pub original_tool_tag_ready:bool,pub action:Option<String>,pub args:Option<DslValue>,pub prepared:Option<DslValue>,pub assembled:Option<DslValue>,pub fault:Option<Fault>}

impl ActionIngressSource{
 /// 🫴️ The caller-loaned source selects the same authoritative argument slot as its parser.
 pub fn original_arguments_mut(&mut self)->&mut Option<DslValue>{if self.assembled.is_some(){&mut self.assembled}else if self.prepared.is_some(){&mut self.prepared}else{&mut self.args}}
}

/// ♻️ One exact receiving record holds the original source until its acknowledged paid close.
pub struct ActionIngressRecord{pub source:std::mem::ManuallyDrop<Option<ActionIngressSource>>,pub retirement:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<ActionIngressSource>>>,pub caller:std::mem::ManuallyDrop<Option<semio_framework_job::OriginalCallerSourceLoan>>,pub ready:bool,binding:OriginalSourceBinding}

fn retired(poll:semio_framework_value::OriginalRetirementPoll)->Result<RetainedCloneStep,ValueError>{match poll{semio_framework_value::RetainedWorkPoll::Pending{..}=>Ok(RetainedCloneStep::Progress(Default::default())),semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.result.map_err(|failure|failure.into_value_error())}}
impl ActionIngressRecord{
 const RECEIVE_COPY_BYTES:usize=size_of::<ActionIngressSource>()+size_of::<OriginalSourceBinding>();

 pub fn receive(source:&mut Option<ActionIngressSource>,caller:&mut Option<semio_framework_job::OriginalCallerSourceLoan>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<Self>,semio_framework_job::OriginalTurnFailure>{
  let grant=cx.retained_grant();let bytes=Self::RECEIVE_COPY_BYTES;
  if source.is_none()||cx.should_yield()||grant.maximum_items<1+usize::from(caller.is_none())||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(None)}
  if caller.is_none(){
   let loan=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-bytes,..grant};
   if !cx.with_retained_loan(loan,|cx|cx.original_source_parent()?.admit_loan(caller,cx))?{cx.note_silent_gate("action-ingress#receive-caller-loan-pending",None);return Ok(None)}
  }
  Self::receive_with_loan(source,caller,cx)
 }
 fn receive_with_loan(source:&mut Option<ActionIngressSource>,caller:&mut Option<semio_framework_job::OriginalCallerSourceLoan>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<Self>,semio_framework_job::OriginalTurnFailure>{
  let grant=cx.retained_grant();let bytes=Self::RECEIVE_COPY_BYTES;if source.is_none()||cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{cx.note_silent_gate("action-ingress#receive-unpaid",None);return Ok(None)}
  caller.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original action caller loan is absent"))?.validate_context(cx)?;
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
  Ok(Some(Self{source:std::mem::ManuallyDrop::new(source.take()),retirement:std::mem::ManuallyDrop::new(None),caller:std::mem::ManuallyDrop::new(caller.take()),ready:false,binding:OriginalSourceBinding::borrow(cx)}))
 }
 pub fn validate_context(&self,cx:&semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{self.caller.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original action caller loan has returned"))?.validate_context(cx).map_err(Into::into)}
 pub fn parser_slots(&mut self)->Result<(&mut Option<DslValue>,&mut Option<Fault>),ValueError>{if self.ready{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original action source has already left its parser"))}let source=self.source.as_mut().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original action source is absent"))?;Ok((if source.assembled.is_some(){&mut source.assembled}else if source.prepared.is_some(){&mut source.prepared}else{&mut source.args},&mut source.fault))}
 pub fn loan_source(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<std::mem::ManuallyDrop<ActionIngressSource>>,semio_framework_job::OriginalTurnFailure>{
  self.validate_context(cx)?;let grant=cx.retained_grant();let bytes=2*size_of::<ActionIngressSource>();if cx.should_yield()||grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{cx.note_silent_gate("action-ingress#loan-source-unpaid",None);return Ok(None)}
  cx.consume_retained(RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()})?;
  Ok(self.source.take().map(std::mem::ManuallyDrop::new))
 }
 pub fn return_source(&mut self,source:ActionIngressSource,terminal:bool){assert!(!self.ready&&self.source.is_none());*self.source=Some(source);self.ready=terminal;}
 pub fn finish_parser(&mut self){self.ready=true;}
 pub fn terminal_is_empty(&self)->bool{self.source.is_none()&&self.retirement.is_none()&&self.caller.is_none()}
 pub fn ready(&self)->bool{self.ready}
 fn source_retirement_copy_bytes(&self)->usize{size_of::<ActionIngressSource>()+usize::from(!self.ready)*size_of::<bool>()}
 pub fn retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.source.is_none()&&self.retirement.is_none()&&!self.ready{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original action parser still owns its receiving loan"))}if let Some(owner)=self.retirement.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{depth:1,..Default::default()})}else{owner.selected_demand(body)}}if self.source.is_some(){return Ok(RetirementDemand{copy_bytes:self.source_retirement_copy_bytes(),depth:1,..Default::default()})}Ok(self.caller.as_ref().map_or(Default::default(),|caller|caller.retirement_demands()))}
 pub fn close_granted(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{
  let grant=effect.grant();let demand=match self.retirement_demands(grant.maximum_copy_bytes){Ok(demand)=>demand,Err(error)=>return Self::completed(Err(error))};
  if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return Self::completed(Ok(RetainedCloneStep::Progress(Default::default())))}
  if let Some(owner)=self.retirement.as_mut(){if owner.terminal_is_empty(){self.retirement.take();return Self::completed(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()})))}return owner.step(grant.maximum_copy_bytes,effect)}
  Self::completed(self.retire_source(effect))
 }
 fn completed(result:Result<RetainedCloneStep,ValueError>)->semio_framework_value::OriginalRetirementPoll{semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:result.map_err(Into::into),work:1})}
 fn retire_source(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
  semio_plugin_ownership::bounded_ownership::plugin_pay_unit(effect)?;
  let bytes=self.source_retirement_copy_bytes();
  if let Some(source)=self.source.take(){match semio_framework_value::retirement::controlled::ControlledRetirement::new(source){Ok(owner)=>{*self.retirement=Some(owner);if !self.ready{self.ready=true;}Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))},Err((cause,source))=>{*self.source=Some(source);Err(cause)}}}else{Ok(RetainedCloneStep::Complete(Default::default()))}
 }
 pub fn close_original_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
  if self.terminal_is_empty(){return Ok(semio_framework_job::InteractiveJobCloseStep::Complete{progress:Default::default()})}
  let demand=self.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
  if self.source.is_none()&&self.retirement.is_none(){let step=self.caller.as_mut().unwrap().close_step(cx.original_source_parent()?,cx)?;if self.caller.as_ref().unwrap().terminal_is_empty(){self.caller.take();}return Ok(step)}
  self.validate_context(cx)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|self.close_granted(effect))
 }
}

impl Drop for ActionIngressRecord{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original action ingress reached Drop before paid terminal retirement");}}

#[derive(Clone,Copy)]
enum ActionIngressCloseScope { Ready, Whole, Original(OriginalSourceBinding) }

impl ActionIngressCloseScope {
 fn instance(closing:bool)->Self{if closing{Self::Whole}else{Self::Ready}}
}

impl ActionIngress {
 const PENDING_BINDING_COPY_BYTES:usize=size_of::<Option<OriginalSourceBinding>>();
 const RECLAIM_UNITS_PER_TURN:usize=16;
 const CAPTURE_COPY_BYTES:usize=size_of::<ActionIngressSource>()+Self::PENDING_BINDING_COPY_BYTES;

 pub fn action_source_pending(&self)->bool{self.pending_action_ingress_identity.is_some()||(0..16).any(|id|self.action_ingress_sources.get(id).is_some_and(|record|!record.ready()))}

 pub fn action_source_capture_ready(&self,action:&str,cx:&semio_framework_job::StepContext<'_>)->bool{
  for id in 0..16{if let Some(record)=self.action_ingress_sources.get(id){if !record.ready(){let ready=record.binding.matches(cx)&&record.source.as_ref().and_then(|source|source.action.as_deref())==Some(action);if !ready{cx.note_silent_gate("action-ingress#capture-foreign-unready-record",None);}return ready}}}
  if let Some(binding)=self.pending_action_ingress_identity{let ready=binding.matches(cx)&&self.pending_action_ingress.as_ref().and_then(|source|source.action.as_deref())==Some(action);if !ready{cx.note_silent_gate("action-ingress#capture-foreign-pending-ingress",None);}return ready}
  let backing=if self.action_ingress_sources.allocation_admitted{0}else{16*size_of::<std::mem::MaybeUninit<(u64,ActionIngressRecord)>>()};
  let bytes=Self::CAPTURE_COPY_BYTES+ActionIngressRecord::RECEIVE_COPY_BYTES+2*size_of::<ActionIngressSource>()+OriginalCallerSourceLoan::admission_demand().copy_bytes+action.len();
  let grant=cx.retained_grant();let ready=!cx.should_yield()&&grant.maximum_items>=5+usize::from(backing!=0)&&grant.maximum_copy_bytes>=bytes&&grant.maximum_capacity_bytes>=backing+action.len()&&grant.maximum_depth>=2;if !ready{cx.note_silent_gate("action-ingress#capture-grant-unpaid",None);}ready
 }

 pub fn stage_action_source(&mut self,action:&str,args:&mut Option<DslValue>,fault:&mut Option<Fault>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<u64>,semio_framework_job::OriginalTurnFailure>{
  if !self.action_ingress_sources.allocation_admitted{if cx.should_yield(){cx.note_silent_gate("action-ingress#stage-backing-yield",None);return Ok(None)}let step=self.action_ingress_sources.admit_backing_granted(cx.retained_grant())?;cx.consume_retained(step.progress())?;if !self.action_ingress_sources.allocation_admitted{cx.note_silent_gate("action-ingress#stage-backing-not-admitted",None);return Ok(None)}}
  for id in 0..16{if let Some(record)=self.action_ingress_sources.get(id){if !record.ready(){
   if !record.binding.matches(cx)||record.source.as_ref().and_then(|source|source.action.as_deref())!=Some(action){cx.note_silent_gate("action-ingress#stage-foreign-unready-record",None);return Ok(None)}
   record.validate_context(cx)?;
   return Ok(Some(id))
  }}}
  if let Some(binding)=self.pending_action_ingress_identity{
   if !binding.matches(cx)||self.pending_action_ingress.as_ref().and_then(|source|source.action.as_deref())!=Some(action){cx.note_silent_gate("action-ingress#stage-foreign-pending-ingress",None);return Ok(None)}
  }else{
   let grant=cx.retained_grant();
   let bytes=Self::CAPTURE_COPY_BYTES+action.len();
   if cx.should_yield()||grant.maximum_items<2||grant.maximum_copy_bytes<bytes+OriginalCallerSourceLoan::admission_demand().copy_bytes||grant.maximum_capacity_bytes<action.len()||grant.maximum_depth<2{cx.note_silent_gate("action-ingress#stage-capture-grant-unpaid",None);return Ok(None)}
   let parent=cx.original_source_parent()?;
   cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:Self::PENDING_BINDING_COPY_BYTES,..Default::default()})?;
   self.pending_action_ingress_identity=Some(OriginalSourceBinding::borrow(cx));
   let loan=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-bytes,..grant};
   let admitted=cx.with_retained_loan(loan,|cx|parent.admit_loan(&mut *self.pending_action_ingress_caller,cx));
   if self.pending_action_ingress_caller.is_none(){self.pending_action_ingress_identity=None;}
   if !admitted?{cx.note_silent_gate("action-ingress#stage-caller-loan-pending",None);return Ok(None)}
   cx.consume_retained(RetainedCloneProgress{copied_bytes:size_of::<ActionIngressSource>(),..Default::default()})?;
   *self.pending_action_ingress=Some(ActionIngressSource{original_typing_ready:false,original_typing_control_ready:false,original_press_selected:false,original_press_result:None,original_tool_dispatch:None,original_press_tag:None,original_tool_tag:None,original_tool_tag_ready:false,action:Some(String::new()),args:args.take(),prepared:None,assembled:None,fault:fault.take()});
   let original=self.pending_action_ingress.as_mut().unwrap();let name=original.action.as_mut().unwrap();name.try_reserve_exact(action.len()).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"original action name capture allocation refused"))?;name.push_str(action);cx.consume_retained(RetainedCloneProgress{copied_items:0,copied_bytes:action.len(),retained_capacity_bytes:name.capacity(),..Default::default()})?;
  }
  self.pending_action_ingress_caller.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original pending action caller loan is absent"))?.validate_context(cx)?;
  let Some(slot)=(0..16).find(|index|self.action_ingress_sources.slot_is_vacant(*index))else{self.reclaim_ready_slot(cx)?;cx.note_silent_gate("action-ingress#stage-no-vacant-slot",None);return Ok(None)};
  let Some(record)=ActionIngressRecord::receive_with_loan(&mut self.pending_action_ingress,&mut self.pending_action_ingress_caller,cx)?else{cx.note_silent_gate("action-ingress#stage-record-receive-unpaid",None);return Ok(None)};
  self.action_ingress_sources.insert_admitted(slot as u64,record);
  self.pending_action_ingress_identity=None;
  Ok(Some(slot as u64))
 }

 /// ♻️ Frees one slot for a waiting action by paying the retirement of the oldest ready parser under this turn's own grant, so a command never waits for the background maintenance ladder (whose grant is a fraction of a command turn's) to return the parsers of the commands before it; bounded by [`Self::RECLAIM_UNITS_PER_TURN`] units however many records precede it.
 fn reclaim_ready_slot(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
  for _ in 0..Self::RECLAIM_UNITS_PER_TURN{
   if cx.should_yield()||self.selected_action_record(ActionIngressCloseScope::Ready).is_none(){break}
   let grant=cx.retained_grant();
   self.close_action_ingress(cx,grant,ActionIngressCloseScope::Ready).map_err(semio_framework_job::OriginalTurnFailure::from)?;
   if (0..16).any(|index|self.action_ingress_sources.slot_is_vacant(index)){break}
  }
  Ok(())
 }

 pub async fn receive_action_command<A: ArtifactApp>(&mut self,action:&str,args:&mut Option<DslValue>,fault:&mut Option<Fault>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<A::Command>,semio_framework_job::OriginalTurnFailure>{
  let Some(slot)=self.stage_action_source(action, args, fault, cx)?else{return Ok(None)};
  let source=self.action_ingress_sources.get_mut(slot).expect("original admitted parser source");let (args,fault)=source.parser_slots()?;
  let result=A::command_from_action(action,args,fault).await;
  self.action_ingress_sources.get_mut(slot).unwrap().finish_parser();result.map(Some).map_err(semio_framework_job::OriginalTurnFailure::from)
 }

 fn selected_action_record(&self,scope:ActionIngressCloseScope)->Option<u64>{
  (0..16).find(|id|self.action_ingress_sources.get(*id).is_some_and(|record|match scope {
   ActionIngressCloseScope::Ready=>record.ready(),
   ActionIngressCloseScope::Whole=>true,
   ActionIngressCloseScope::Original(binding)=>record.binding==binding,
  }))
 }

 fn selected_pending_action(&self,scope:ActionIngressCloseScope)->bool{
  match scope {
   ActionIngressCloseScope::Ready=>self.pending_action_ingress_retirement.is_some()||self.pending_action_ingress.is_none()&&self.pending_action_ingress_caller.is_some(),
   ActionIngressCloseScope::Whole=>self.pending_action_ingress_identity.is_some(),
   ActionIngressCloseScope::Original(binding)=>self.pending_action_ingress_identity==Some(binding),
  }
 }

 /// 🎯️ Includes the final slot removal even after the original caller loan has returned.
 pub fn owns_original_action_ingress(&self,cx:&StepContext<'_>)->bool{
  let scope=ActionIngressCloseScope::Original(OriginalSourceBinding::borrow(cx));
  self.selected_pending_action(scope)||self.selected_action_record(scope).is_some()
 }

 pub fn action_ingress_sources_idle(&self)->bool{
  let scope=ActionIngressCloseScope::Ready;
  self.selected_action_record(scope).is_none()&&!self.selected_pending_action(scope)
 }

 pub fn action_ingress_sources_closed(&self)->bool{self.action_ingress_sources.empty_backing_byte_demand()==Some(0)&&self.pending_action_ingress_retirement.is_none()&&self.pending_action_ingress.is_none()&&self.pending_action_ingress_caller.is_none()&&self.pending_action_ingress_identity.is_none()}

 pub fn action_ingress_sources_demands(&self,body:usize,closing:bool)->Result<RetirementDemand,ValueError>{
  self.action_ingress_demands(body,ActionIngressCloseScope::instance(closing))
 }

 /// 📏️ Quotes the retained action parser belonging to this original caller.
 pub fn original_action_ingress_close_demands(&self,body:usize,cx:&StepContext<'_>)->Result<RetirementDemand,ValueError>{
  self.action_ingress_demands(body,ActionIngressCloseScope::Original(OriginalSourceBinding::borrow(cx)))
 }

 fn action_ingress_demands(&self,body:usize,scope:ActionIngressCloseScope)->Result<RetirementDemand,ValueError>{
  if self.selected_pending_action(scope){
   if let Some(owner)=self.pending_action_ingress_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{depth:1,..Default::default()})}else{owner.selected_demand(body)}}
   if self.pending_action_ingress.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<ActionIngressSource>>(),depth:1,..Default::default()})}
   if let Some(caller)=self.pending_action_ingress_caller.as_ref(){return Ok(caller.retirement_demands())}
  }
  if let Some(id)=self.selected_action_record(scope){
   let record=self.action_ingress_sources.get(id).unwrap();
   if record.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<ActionIngressRecord>(),depth:1,..Default::default()})}
   return record.retirement_demands(body)
  }
  if matches!(scope,ActionIngressCloseScope::Whole){
   let release_bytes=self.action_ingress_sources.empty_backing_byte_demand().ok_or_else(||ValueError::invariant("action ingress backing retains an active source"))?;
   return Ok(RetirementDemand{release_bytes,depth:usize::from(release_bytes!=0),..Default::default()})
  }
  Ok(Default::default())
 }

 pub fn close_action_ingress_sources(&mut self,cx:&mut StepContext<'_>,grant:RetainedCloneGrant,closing:bool)->Result<PluginLifecycleStep,PluginLifecycleFailure>{
  self.close_action_ingress(cx,grant,ActionIngressCloseScope::instance(closing))
 }

 /// 🎟️ Returns only this original caller's action ingress and keeps the live registry backing.
 pub fn close_original_action_ingress(&mut self,cx:&mut StepContext<'_>,grant:RetainedCloneGrant)->Result<PluginLifecycleStep,PluginLifecycleFailure>{
  let scope=ActionIngressCloseScope::Original(OriginalSourceBinding::borrow(cx));
  self.close_action_ingress(cx,grant,scope)
 }

 fn close_action_ingress(&mut self,cx:&mut StepContext<'_>,grant:RetainedCloneGrant,scope:ActionIngressCloseScope)->Result<PluginLifecycleStep,PluginLifecycleFailure>{
  let demand=self.action_ingress_demands(grant.maximum_copy_bytes,scope)?;
  original_lifecycle_step(cx,grant,demand,|cx,grant|{
   if self.selected_pending_action(scope){
    if let Some(owner)=self.pending_action_ingress_retirement.as_mut(){
     if let Some(caller)=self.pending_action_ingress_caller.as_ref(){caller.validate_context(cx)?;}
     if owner.terminal_is_empty(){
      self.pending_action_ingress_retirement.take();
      return Ok((PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}),false))
     }
     let step=plugin_effect_close(cx,grant,|effect|retired(owner.step(grant.maximum_copy_bytes,effect)))?;
     return Ok((PluginLifecycleStep::Progress(step.progress()),false))
    }
    if self.pending_action_ingress.is_none(){
     if let Some(caller)=self.pending_action_ingress_caller.as_mut(){
      let step=caller.close_step(cx.original_source_parent()?,cx)?;
      if caller.terminal_is_empty(){self.pending_action_ingress_caller.take();self.pending_action_ingress_identity=None;}
      return Ok((PluginLifecycleStep::Progress(step.progress()),false))
     }
    }
    if let Some(caller)=self.pending_action_ingress_caller.as_ref(){caller.validate_context(cx)?;}
    if let Some(source)=self.pending_action_ingress.take(){
     match semio_framework_value::retirement::controlled::ControlledRetirement::new(Some(source)){
      Ok(owner)=>{
       *self.pending_action_ingress_retirement=Some(owner);
       return Ok((PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}),false))
      }
      Err((cause,source))=>{*self.pending_action_ingress=source;return Err(cause.into())}
     }
    }
   }
   if let Some(id)=self.selected_action_record(scope){
    let record=self.action_ingress_sources.get_mut(id).unwrap();
    if record.terminal_is_empty(){
     drop(self.action_ingress_sources.remove(id));
     return Ok((PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<ActionIngressRecord>(),..Default::default()}),false))
    }
    let step=record.close_original_step(cx)?;
    return Ok((PluginLifecycleStep::Progress(step.progress()),false))
   }
   if matches!(scope,ActionIngressCloseScope::Whole){
    let step=self.action_ingress_sources.close_empty_backing_granted(grant)?;
    return Ok((PluginLifecycleStep::Progress(step.progress()),self.action_ingress_sources_closed()))
   }
   Ok((PluginLifecycleStep::Complete(Default::default()),true))
  })
 }

}

/// 🧭️ The admitted protocol command determines its explicit original envelope category.
#[derive(Clone,Copy,RetireOwned)]
pub enum OriginalParsedCommandKind{Command,Artifact}

/// 📦️ Fixed original receiving slots keep complete source bodies beside their declared typed projections.
#[derive(RetireOwned)]
#[value(send_only)]
pub struct OriginalParsedCommandSource{
 pub kind:OriginalParsedCommandKind,
 pub envelope:Option<DslValue>,
 pub args:Option<DslValue>,
 pub view_source:Option<DslValue>,
 pub view:Option<semio_framework::ViewModel>,
 pub action_address:Option<semio_framework::manifest::ActionAddress>,
 pub command_address:Option<semio_framework::manifest::CommandAddress>,
 pub meta:Option<semio_plugin_decl_emission::ActionMeta>,
 pub failure:Option<semio_framework_job::OriginalTurnFailure>,
 args_extracted:bool,
}

impl OriginalParsedCommandSource{
 /// 🪹️ The fixed receiving header owns no body allocation before the actual issuer funds decoding.
 pub fn new(kind:OriginalParsedCommandKind)->Self{Self{kind,envelope:None,args:None,view_source:None,view:None,action_address:None,command_address:None,meta:None,failure:None,args_extracted:false}}
 /// 🫴️ Fixed typed address slots receive exact original text backing without allocating a copied projection.
 pub fn prepare(&mut self,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,grant:RetainedCloneGrant,maximum_work:u64)->semio_framework_job_native_decode::OriginalNativeDecodeIssued<bool>{
  let mut progress=RetainedCloneProgress::default();let mut work=0usize;
  let value=(||{
   if maximum_work<128{return Ok(false)}
   let Some(envelope)=self.envelope.as_ref()else{return Ok(false)};
   let DslValue::Object(fields)=envelope else{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original command envelope must be an object"))};
   let(head,key)=if matches!(self.kind,OriginalParsedCommandKind::Artifact){("action","args")}else{("address","arguments")};
   work+=1;if fields.len()>2{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original command envelope exceeds its declared fields"))}
   for(index,(name,_))in fields.iter().enumerate(){work+=1;if name!=head&&name!=key||fields[..index].iter().any(|(previous,_)|previous==name){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original command envelope has undeclared or repeated fields"))}}
   work+=fields.len();if !fields.iter().any(|(name,_)|name==head)||matches!(self.kind,OriginalParsedCommandKind::Command)&&!fields.iter().any(|(name,_)|name==key){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original command envelope is missing a declared field"))}
   if matches!(self.kind,OriginalParsedCommandKind::Artifact)&&!matches!(envelope.get("action"),Some(DslValue::String(_))){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original artifact action must be a string"))}
   let needs_address=matches!(self.kind,OriginalParsedCommandKind::Command)&&self.action_address.is_none()&&self.command_address.is_none();
   if matches!(self.kind,OriginalParsedCommandKind::Command){
    if !self.args_extracted&&!matches!(envelope.get("arguments"),Some(DslValue::Object(_))){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original command arguments must be an object"))}
    if needs_address&&!envelope.get("address").is_some_and(|address|original_command_address(address,&mut work)){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original command address has undeclared or missing fields"))}
   }
   control.advance(work)?;control.checkpoint()?;
   if self.view_source.is_some()&&self.view.is_none(){return Ok(false)}
   let address_bytes=if needs_address{let address=envelope.get("address").unwrap();if address.get("windowInstanceId").is_some(){size_of::<semio_framework::manifest::ActionAddress>()}else{size_of::<semio_framework::manifest::CommandAddress>()}}else{0};
   let argument_bytes=if envelope.get(key).is_some(){size_of::<DslValue>()}else{size_of::<bool>()};
   let bytes=address_bytes+if self.args_extracted{0}else{argument_bytes};let items=usize::from(needs_address)+usize::from(!self.args_extracted);
   if grant.maximum_items<items||grant.maximum_copy_bytes<bytes||items>0&&grant.maximum_depth==0{return Ok(false)}
   if needs_address{
    let address=original_field_mut(self.envelope.as_mut().unwrap(),"address");
    if address.get("windowInstanceId").is_some(){self.action_address=Some(semio_framework::manifest::ActionAddress{plugin_id:original_take_text(address,"pluginId"),app_id:original_take_text(address,"appId"),mode_id:original_take_text(address,"modeId"),window_kind_id:original_take_text(address,"windowKindId"),window_instance_id:original_take_text(address,"windowInstanceId"),action_id:original_take_text(address,"actionId")});}
    else{
     let command_id=original_take_text(address,"commandId");let source=original_field_mut(address,"owner");
     let owner=if matches!(source,DslValue::String(name)if name=="os"){semio_framework::manifest::CommandOwnerAddress::Os}else{
      let DslValue::Object(fields)=source else{unreachable!("original closed owner was validated")};
      let(tag,value)=&mut fields[0];match tag.as_str(){"plugin"=>semio_framework::manifest::CommandOwnerAddress::Plugin{plugin_id:original_take_text(value,"pluginId")},"app"=>semio_framework::manifest::CommandOwnerAddress::App{plugin_id:original_take_text(value,"pluginId"),app_id:original_take_text(value,"appId")},"mode"=>semio_framework::manifest::CommandOwnerAddress::Mode{plugin_id:original_take_text(value,"pluginId"),app_id:original_take_text(value,"appId"),mode_id:original_take_text(value,"modeId")},_=>unreachable!("original closed owner was validated")}
     };self.command_address=Some(semio_framework::manifest::CommandAddress{owner,command_id});
    }
    progress.copied_items+=1;progress.copied_bytes+=address_bytes;work+=1;
   }
   if !self.args_extracted{
    let DslValue::Object(fields)=self.envelope.as_mut().unwrap()else{unreachable!("original envelope was validated")};
    if let Some((_,value))=fields.iter_mut().find(|(name,_)|name==key){self.args=Some(std::mem::replace(value,DslValue::Null));}
    self.args_extracted=true;progress.copied_items+=1;progress.copied_bytes+=argument_bytes;work+=1;
   }
   Ok(true)
  })();
  semio_framework_job_native_decode::OriginalNativeDecodeIssued{value,grant,progress,work:work as u64}
 }
}

fn original_field_mut<'a>(value:&'a mut DslValue,key:&str)->&'a mut DslValue{let DslValue::Object(fields)=value else{unreachable!("original closed object was validated")};&mut fields.iter_mut().find(|(name,_)|name==key).expect("original declared field exists").1}

fn original_take_text(value:&mut DslValue,key:&str)->String{let DslValue::String(text)=original_field_mut(value,key)else{unreachable!("original closed text was validated")};std::mem::take(text)}

#[doc(hidden)]
pub fn original_fields(value:&DslValue,keys:&[&str],strings:bool,work:&mut usize)->bool{
 *work+=1;let DslValue::Object(fields)=value else{return false};if fields.len()!=keys.len(){return false}
 for key in keys{let mut count=0;for(name,value)in fields{*work+=1;if name==key{if strings&&!matches!(value,DslValue::String(_)){return false}count+=1;}}if count!=1{return false}}
 true
}

fn original_command_address(value:&DslValue,work:&mut usize)->bool{
 if original_fields(value,&["pluginId","appId","modeId","windowKindId","windowInstanceId","actionId"],true,work){return true}
 if !original_fields(value,&["owner","commandId"],false,work)||!matches!(value.get("commandId"),Some(DslValue::String(_))){return false}
 let Some(owner)=value.get("owner")else{return false};if matches!(owner,DslValue::String(name)if name=="os"){return true}
 let DslValue::Object(fields)=owner else{return false};if fields.len()!=1{return false}
 match fields[0].0.as_str(){"plugin"=>original_fields(&fields[0].1,&["pluginId"],true,work),"app"=>original_fields(&fields[0].1,&["pluginId","appId"],true,work),"mode"=>original_fields(&fields[0].1,&["pluginId","appId","modeId"],true,work),_=>false}
}
