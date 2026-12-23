//! 📥️ The tessellate round trip of a preview: the request, the echoed answer and the custody that receives it on the initiating turn.

use crate::{geometry_extension_address, preview_viewport_items_for_widget, PreviewMeshLookup};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{DslValue, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_os_flow::{FlowEvalSession, FlowPreviewCompletedAddress, FlowPreviewCompletedIntakeSource, FlowPreviewCompletedReceiver, FlowPreviewLedgerFold};
use semio_plugin::ExtensionInvocation;

/// 🔺️ One budgeted `tessellate` round trip's answer, carrying the same echoed window address so a
/// resumable tessellation re-arms the tick on the window that owns the mesh it is building.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "flow-tessellate-resolve")]
pub struct FlowTessellateResolve {
    pub window_id: String,
    pub window_kind_id: String,
    pub node_hash: u64,
    pub handle: String,
    pub tolerance: f64,
    pub output: semio_framework_value::DslValue,
    #[value(default)]
    pub fault: Option<semio_framework_value::DslValue>,
    #[value(default)]
    pub original_input:Option<semio_framework_value::DslValue>,
    pub input_valid:bool,
}

/// 🔓️ Decodes one echoed fault wire value into the typed fault; an undecodable value is itself a typed refusal, never a default.
pub fn echoed_fault(value: semio_framework_value::DslValue) -> semio_framework::Fault {
    <semio_framework::Fault as semio_framework_value::FromValue>::from_value(value).unwrap_or_else(|error| semio_framework::Fault::new(semio_framework::FaultOrigin::App, semio_framework::FaultCode::new("preview-eval.fault-undecodable"), error.to_string()))
}

/// 🧵️ The actual Editor and Viewer command work own the exact moved reply until cache commit or full close.
pub struct PreviewTessellateReceive{receiver:Option<FlowPreviewCompletedReceiver>,ledger:Option<FlowPreviewLedgerFold>,folded:bool,discarding:bool,closing:bool,scope:PreviewScopeCopy}
impl PreviewTessellateReceive{
 pub fn new()->Self{Self{receiver:None,ledger:None,folded:false,discarding:false,closing:false,scope:PreviewScopeCopy::new()}}
 pub fn is_folded(&self)->bool{self.folded}
 pub fn configure_scope(&mut self,windows:[Option<&'static str>;2],panels:[Option<&'static str>;2]){self.scope.configure(windows,panels);}
 pub fn publish_scope(&mut self,cx:&mut StepContext<'_>)->Result<Option<semio_framework::kernel::UiDirtyScope>,OriginalTurnFailure>{self.scope.step(cx)}
 pub fn receive(&mut self,payload:&mut FlowTessellateResolve,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.receiver.is_some(){return Ok(true)}let grant=cx.retained_grant();if cx.is_cancelled()||cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(false)}
  if !payload.input_valid {
   let progress=semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()};
   if let Some(fault)=payload.fault.take(){
    cx.consume_fuel(1);
    let original=OriginalTurnFailure::from(echoed_fault(fault));
    return Err(OriginalTurnFailure{receipt_refusal:cx.consume_retained(progress).err(),..original})
   }
   cx.consume_fuel(1);
   return Err(OriginalTurnFailure::debit_original(ValueError::literal(ValueRefusalKind::InvalidValue,"original reply routing input is malformed").with_retained_progress(progress),cx))
  }
  self.scope.admit(cx);
  if payload.fault.is_some(){
   cx.consume_fuel(1);
   cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;
   return Ok(true)
  }
  let output=std::mem::replace(&mut payload.output,DslValue::Null);match FlowPreviewCompletedReceiver::new(output,cx){Ok(receiver)=>{self.receiver=Some(receiver);Ok(true)},Err((failure,source))=>{match source{FlowPreviewCompletedIntakeSource::Value(output)=>payload.output=output,FlowPreviewCompletedIntakeSource::Receiver(receiver)=>self.receiver=Some(receiver)}Err(failure)}}
 }
 pub fn demands(&self,payload:&FlowTessellateResolve,session:&FlowEvalSession,copy:usize)->Result<RetirementDemand,ValueError>{
  if let Some(receiver)=self.receiver.as_ref().filter(|receiver|!receiver.terminal_is_empty()){
   return if self.discarding||!session.preview_tessellate_is_pending(payload.node_hash){receiver.next_close_demands(copy)}else{receiver.next_session_demands(session,copy)}
  }
  if let Some(ledger)=self.ledger.as_ref(){return ledger.next_demands(session,&payload.window_id,copy)}
  if !self.folded{return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<u64>()+std::mem::size_of::<semio_os_flow::PreviewTessellateProgress>(),depth:1,..Default::default()})}self.scope.demands(copy)
 }
 pub fn step(&mut self,payload:&FlowTessellateResolve,session:&mut FlowEvalSession,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.folded{return Ok(true)}if self.closing{return Err(ValueError::literal(ValueRefusalKind::Canceled,"original preview receiving is closing").into())}
  if self.ledger.is_none() {
   if self.discarding || !session.preview_tessellate_is_pending(payload.node_hash) {
    self.discarding=true;
    if let Some(receiver)=self.receiver.as_mut().filter(|receiver|!receiver.terminal_is_empty()){
     receiver.close_step(cx)?;return Ok(false)
    }
    self.receiver=None;self.folded=true;return Ok(true)
   }
   let progress=if payload.fault.is_some() {
    semio_os_flow::PreviewTessellateProgress{phase:semio_os_flow::PreviewTessellatePhase::Failed,..Default::default()}
   }else{
    let receiver=self.receiver.as_mut().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original preview reply was not donated"))?;
    if !receiver.terminal_is_empty(){
     let address=FlowPreviewCompletedAddress{window_id:&payload.window_id,window_kind_id:&payload.window_kind_id,handle:&payload.handle,node_hash:payload.node_hash,tolerance:payload.tolerance};
     receiver.resolve(session,&address,cx)?;return Ok(false)
    }
    receiver.received_progress().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original preview receiving completed without a result"))?
   };
   self.ledger=FlowPreviewLedgerFold::new(payload.node_hash,progress,cx)?;
   return Ok(false)
  }
  if self.ledger.as_mut().unwrap().step(session,&payload.window_id,cx)?{self.ledger=None;self.receiver=None;self.folded=true;}Ok(self.folded)
 }
 pub fn begin_close(&mut self){self.closing=true;if let Some(receiver)=self.receiver.as_mut(){receiver.begin_close()}if let Some(ledger)=self.ledger.as_mut(){ledger.begin_close()}self.scope.begin_close()}
 pub fn close_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{if let Some(receiver)=self.receiver.as_ref().filter(|receiver|!receiver.terminal_is_empty()){return receiver.next_close_demands(copy)}if let Some(ledger)=self.ledger.as_ref().filter(|ledger|!ledger.terminal_is_empty()){return ledger.next_close_demands(copy)}self.scope.close_demands(copy)}
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  self.begin_close();if let Some(receiver)=self.receiver.as_mut(){if !receiver.terminal_is_empty(){let step=receiver.close_step(cx)?;if receiver.terminal_is_empty(){self.receiver=None;}return Ok(InteractiveJobCloseStep::Pending{progress:step.progress()})}self.receiver=None;}
  if let Some(ledger)=self.ledger.as_mut(){if !ledger.terminal_is_empty(){let step=ledger.close_step(cx)?;if ledger.terminal_is_empty(){self.ledger=None;}return Ok(InteractiveJobCloseStep::Pending{progress:step.progress()})}self.ledger=None;}
  self.scope.close_step(cx)
 }
 pub fn terminal_is_empty(&self)->bool{self.receiver.as_ref().is_none_or(FlowPreviewCompletedReceiver::terminal_is_empty)&&self.ledger.as_ref().is_none_or(FlowPreviewLedgerFold::terminal_is_empty)&&self.scope.terminal_is_empty()}
}

#[derive(semio_framework_value::RetireOwned)]
struct ScopeFields{windows:Vec<String>,panels:Vec<String>,text:Option<String>}
/// 📣️ Funds the copy of the window and panel bodies one received answer repaints.
pub struct PreviewScopeCopy{keys:[Option<&'static str>;4],fields:std::mem::ManuallyDrop<Option<ScopeFields>>,close:Option<semio_framework_value::retirement::controlled::ControlledRetirement<ScopeFields>>,origin:Option<(u64,u64)>,phase:u8,slot:usize,offset:usize,closing:bool}
impl Default for PreviewScopeCopy{fn default()->Self{Self::new()}}
impl PreviewScopeCopy{
 /// 🔑️ Names the bodies to repaint.
 pub fn configure(&mut self,windows:[Option<&'static str>;2],panels:[Option<&'static str>;2]){self.keys=[windows[0],windows[1],panels[0],panels[1]];}
 /// 🧾️ Binds the publication to the turn that received the answer.
 pub fn admit(&mut self,cx:&StepContext<'_>){self.origin=Some((cx.operation().0,cx.generation().0));}
 pub fn new()->Self{Self{keys:[None;4],fields:std::mem::ManuallyDrop::new(None),close:None,origin:None,phase:0,slot:0,offset:0,closing:false}}
 pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  let d=match self.phase{0=>RetirementDemand{depth:1,..Default::default()},1|2=>RetirementDemand{capacity_bytes:self.keys[if self.phase==1{0..2}else{2..4}].iter().filter(|key|key.is_some()).count()*std::mem::size_of::<String>(),depth:1,..Default::default()},3=>RetirementDemand{capacity_bytes:self.keys.get(self.slot).and_then(|key|*key).map_or(0,str::len),depth:1,..Default::default()},4=>RetirementDemand{copy_bytes:self.keys[self.slot].unwrap().len().saturating_sub(self.offset).min(body),depth:1,..Default::default()},5=>RetirementDemand{copy_bytes:std::mem::size_of::<String>(),depth:1,..Default::default()},6=>RetirementDemand{copy_bytes:std::mem::size_of::<semio_framework::kernel::UiDirtyScope>(),depth:1,..Default::default()},_=>Default::default()};Ok(d)
 }
 pub fn step(&mut self,cx:&mut StepContext<'_>)->Result<Option<semio_framework::kernel::UiDirtyScope>,OriginalTurnFailure>{
  if self.phase==7{return Ok(None)}let g=cx.retained_grant();let d=self.demands(g.maximum_copy_bytes)?;
  if cx.is_cancelled()||cx.should_yield()||g.maximum_items==0||g.maximum_copy_bytes<d.copy_bytes||g.maximum_capacity_bytes<d.capacity_bytes||g.maximum_release_bytes<d.release_bytes||g.maximum_depth<d.depth||(self.phase==4&&d.copy_bytes==0){return Ok(None)}
  if self.origin.is_some_and(|origin|origin!=(cx.operation().0,cx.generation().0)){cx.consume_fuel(1);return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original preview publication initiating source changed").into())}self.origin=Some((cx.operation().0,cx.generation().0));cx.consume_fuel(1);
  let mut p=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};let mut output=None;
  match self.phase{
   0=>{*self.fields=Some(ScopeFields{windows:Vec::new(),panels:Vec::new(),text:None});self.phase=1;},
   1|2=>{let fields=self.fields.as_mut().unwrap();let target=if self.phase==1{&mut fields.windows}else{&mut fields.panels};let count=self.keys[if self.phase==1{0..2}else{2..4}].iter().filter(|key|key.is_some()).count();target.reserve_exact(count);p.retained_capacity_bytes=target.capacity()*std::mem::size_of::<String>();self.phase+=1;},
   3=>{if self.slot==4{self.phase=6;}else if let Some(key)=self.keys[self.slot]{let value=String::with_capacity(key.len());p.retained_capacity_bytes=value.capacity();self.fields.as_mut().unwrap().text=Some(value);self.phase=4;}else{self.slot+=1;}},
   4=>{let source=self.keys[self.slot].unwrap();let mut end=self.offset+d.copy_bytes;while !source.is_char_boundary(end){end-=1;}if end==self.offset{return Err(OriginalTurnFailure::debit_original(ValueError::literal(ValueRefusalKind::OwnershipLimit,"original preview publication text unit exceeds copy body").with_retained_progress(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()}),cx))}self.fields.as_mut().unwrap().text.as_mut().unwrap().push_str(&source[self.offset..end]);p.copied_bytes=end-self.offset;self.offset=end;if end==source.len(){self.phase=5;}},
   5=>{let fields=self.fields.as_mut().unwrap();let value=fields.text.take().unwrap();if self.slot<2{fields.windows.push(value);}else{fields.panels.push(value);}self.offset=0;self.slot+=1;self.phase=3;},
   6=>{let fields=self.fields.take().unwrap();output=Some(semio_framework::kernel::UiDirtyScope::Partial{window_bodies:fields.windows,panel_bodies:fields.panels,utilities:false,tools:false,engagements:false,measures:false,labels:false});self.phase=7;},_=>unreachable!(),
  }if let Err(error)=cx.consume_retained(p){if let Some(semio_framework::kernel::UiDirtyScope::Partial{window_bodies,panel_bodies,..})=output.take(){*self.fields=Some(ScopeFields{windows:window_bodies,panels:panel_bodies,text:None});self.phase=6;}return Err(error.into())}Ok(output)
 }
 pub fn begin_close(&mut self){self.closing=true;}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close.as_ref().map_or(Ok(RetirementDemand{depth:usize::from(self.fields.is_some()),..Default::default()}),|close|close.selected_demand(body))}
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  self.begin_close();if self.terminal_is_empty(){return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})}if self.origin.is_some_and(|origin|origin!=(cx.operation().0,cx.generation().0)){if cx.should_yield(){return Ok(InteractiveJobCloseStep::Blocked)}cx.consume_fuel(1);return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original preview publication close source changed").into())}
  let d=self.close_demands(cx.retained_grant().maximum_copy_bytes)?;let body=cx.retained_grant().maximum_copy_bytes;let step=semio_framework_job::close_original_effect_step(cx,d,|effect|{let result:Result<semio_framework_value::RetainedCloneStep,semio_framework_value::RetirementPollExit>=(||{if let Some(close)=self.close.as_mut(){semio_framework_value::RetirementPollExit::resume(close.step(body,effect))}else{let fields=self.fields.take().ok_or_else(||ValueError::invariant("fields absent"))?;self.close=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(fields).map_err(|(error,_)|error)?);Ok(semio_framework_value::RetainedCloneStep::Progress(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()}))}})();semio_framework_value::RetirementPollExit::settle(effect,result)})?;
  if self.close.as_ref().is_some_and(|close|close.terminal_is_empty()){self.close=None;}Ok(if self.terminal_is_empty(){InteractiveJobCloseStep::Complete{progress:step.progress()}}else{InteractiveJobCloseStep::Pending{progress:step.progress()}})
 }
 pub fn terminal_is_empty(&self)->bool{self.fields.is_none()&&self.close.is_none()}
}
impl Drop for PreviewScopeCopy{fn drop(&mut self){assert!(std::thread::panicking()||(self.terminal_is_empty()),"original preview publication requires paid full close");}}

/// 🤲️ The handles among `handles` that still need a tessellate answer at `tolerance`: not diagnosed, not resident at that tolerance and not refused before.
pub fn pending_preview_handles(session: &FlowEvalSession, handles: impl IntoIterator<Item = String>, tolerance: f64) -> Vec<String> {
    handles
        .into_iter()
        .filter(|handle| {
            !handle.is_empty()
                && session.preview_diagnostics(handle).is_none()
                && session.preview_mesh_for_tolerance(handle, tolerance).is_none()
                && !session.preview_tessellate_failed(semio_os_flow::preview_tessellate_node_hash(handle, tolerance.to_bits()))
        })
        .collect()
}

/// 🧹️ Every geometry handle whose mesh must stay resident for the `shown` widgets: the ones in flight, the current ones and the earlier ones still painted in their place.
pub fn preview_retention_handles<'a>(eval: &semio_framework_pack_json::Value, shown: impl IntoIterator<Item = &'a str>, session: &FlowEvalSession) -> std::collections::HashSet<String> {
    let lookup = PreviewMeshLookup::new(session);
    let mut live: std::collections::HashSet<String> = session.in_flight_preview_handles().map(str::to_owned).collect();
    for widget in shown {
        for item in preview_viewport_items_for_widget(eval, widget) {
            if item.handle.is_empty() { continue; }
            if let Some((source, _)) = lookup.resolve(widget, &item) {
                if source != item.handle.as_str() { live.insert(source.into_owned()); }
            }
            live.insert(item.handle);
        }
    }
    live
}

/// ♻️ Retains exactly the live roster of preview meshes, one step per loop inside the caller's original effect, and refuses a retention that stops making progress.
pub fn retain_preview_meshes(session: &mut FlowEvalSession, live: std::collections::HashSet<String>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
    session.begin_retain_preview_meshes(live.into_iter().collect()).map_err(|(error, _)| error)?;
    while !session.preview_retention_terminal_is_empty() {
        session.retain_preview_meshes_step(effect)?;
        if session.preview_retention_step_progress() == Default::default() && !session.preview_retention_terminal_is_empty() {
            return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview mesh retention was granted too little to advance"));
        }
    }
    Ok(())
}

/// 📨️ Asks the geometry kernel to tessellate every handle not already pending; each answer returns on `flowTessellateResolve` with the request's own window address.
pub fn preview_tessellate_requests(window_id: &str, window_kind_id: &str, session: &mut FlowEvalSession, handles: Vec<String>, tolerance: f64) -> Vec<ExtensionInvocation> {
    let Ok(address) = geometry_extension_address() else { return Vec::new(); };
    let mut invocations = Vec::new();
    for handle in handles {
        let node_hash = semio_os_flow::preview_tessellate_node_hash(&handle, tolerance.to_bits());
        if session.note_pending_tessellate(node_hash, handle.clone(), tolerance) {
            let mut request = semio_framework_pack_json::Object::new();
            request.insert("handle", semio_framework_pack_json::Value::String(handle));
            request.insert("tolerance", semio_framework_pack_json::Value::from(tolerance));
            request.insert("nodeHash", semio_framework_pack_json::Value::from(node_hash));
            request.insert("windowId", semio_framework_pack_json::Value::String(window_id.to_string()));
            request.insert("windowKindId", semio_framework_pack_json::Value::String(window_kind_id.to_string()));
            let request_json = semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::Object(request));
            invocations.push(ExtensionInvocation::new(address.clone(), "tessellate", request_json, "flowTessellateResolve"));
        }
    }
    invocations
}
