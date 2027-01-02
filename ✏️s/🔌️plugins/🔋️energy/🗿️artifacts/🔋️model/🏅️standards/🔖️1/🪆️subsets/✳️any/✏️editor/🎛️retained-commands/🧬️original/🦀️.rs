//! 🧬️ A native editor command transfers its sole mutation into one funded durable emission row.
use super::*;
#[path = "🌧️station.rs"]
mod station;
use semio_plugin::retained_command::{ArtifactCommandWork,ArtifactCommandInputs,ArtifactCommandWorkStep};
use semio_framework_job::{StepContext,OriginalTurnFailure,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalConstructionFailure,InteractiveJobCloseStep};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::RetainedCloneClose,retirement::RetireOwned};
use std::{mem::{size_of,ManuallyDrop}};
type App=EditorApp<EnergyModelEditor>;
type Output=Emit<EnergyModelMutation,EnergyModelConfigMutation,NoDraftMutation>;
const JSON_BIRTH: RetirementDemand = RetirementDemand { copy_bytes: 1024 + size_of::<super::json::JsonExport>(), capacity_bytes: 1024, release_bytes: 0, depth: 1 };
pub(crate)struct EnergyModelCommandWork{bounded:BoundedArtifactCommandWork<App>,mutation:ManuallyDrop<Option<EnergyModelMutation>>,rows:ManuallyDrop<Option<Vec<EnergyModelMutation>>>,failure:ManuallyDrop<Option<OriginalConstructionFailure>>,retirement:RetainedCloneClose,construction:OriginalConstructionAdmission,json:Option<super::json::JsonExport>,station:station::StationWork,unit:Option<()>,body:usize,native:bool,born:bool,consumed:bool,emitted:bool}
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"original Energy mutation command ownership changed")}
fn construction(d:RetirementDemand)->OriginalConstructionDemand{OriginalConstructionDemand{items:1,copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth}}
fn receipt(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,released_bytes:d.release_bytes}}
fn actual<O>(result:&Result<(O,RetainedCloneProgress),ValueError>,reported:&mut Option<usize>){if let Ok((_,progress))=result{if progress.retained_capacity_bytes!=0&&reported.is_none(){*reported=Some(progress.retained_capacity_bytes)}}}
/// 🚨️ A constructor's own refusal is the failure the caller sees; its complete causes stay in the resident admission until closure retires them.
fn built<O>(cx:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,output:&mut Option<O>,demand:OriginalConstructionDemand,construct:impl FnOnce()->Result<(O,RetainedCloneProgress),ValueError>)->Result<bool,OriginalTurnFailure>{let mut refused=None;let settled=semio_framework_job::admit_original_construction_settled(cx,admission,output,demand,1,|_,reported|{let result=construct();actual(&result,reported);if let Err(error)=&result{refused=Some(error.clone())}RetainedWorkOutcome{result,work:1}});match refused{Some(error)=>Err(error.into()),None=>settled}}
/// 🪜️ One bounded state change settles through the resident admission and its resident marker, so a pending turn never repeats the change.
fn stepped(cx:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,marker:&mut Option<()>,demand:RetirementDemand,apply:impl FnOnce()->Result<(),ValueError>)->Result<bool,OriginalTurnFailure>{let settled=built(cx,admission,marker,construction(demand),||apply().map(|()|((),receipt(demand))))?;if settled{marker.take();}Ok(settled)}
fn settled(effect:&mut RetainedAllocationEffect<'_>,result:Result<RetainedCloneStep,ValueError>)->OriginalRetirementPoll{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(Into::into),work:effect.performed_work()})}
fn begun<T:RetireOwned>(retirement:&mut RetainedCloneClose,value:&mut Option<T>,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{let turn=retirement.begin_granted(value,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into),work:turn.work})}
impl EnergyModelCommandWork{pub(crate)fn new(tool:&'static str)->Self{Self{bounded:BoundedArtifactCommandWork::new(tool,energy_model_reduce,energy_model_extent),mutation:ManuallyDrop::new(None),rows:ManuallyDrop::new(None),failure:ManuallyDrop::new(None),retirement:Default::default(),construction:Default::default(),json:None,station:Default::default(),unit:None,body:0,native:false,born:false,consumed:false,emitted:false}}fn owned_is_empty(&self)->bool{self.station.empty()&&self.json.is_none()&&self.mutation.is_none()&&self.rows.is_none()&&self.failure.is_none()&&self.retirement.is_empty()}fn close_quote(&self)->Result<RetirementDemand,ValueError>{if !self.station.empty(){return self.station.close_quote(self.body)}if let Some(json)=self.json.as_ref(){return json.close_demands(self.body)}if !self.retirement.is_empty(){return self.retirement.demands(self.body)}if self.failure.is_none()&&self.construction.failure_untaken(){return Ok(self.construction.take_failure_demand().physical())}if self.failure.is_some(){return self.retirement.next_owner_demands::<OriginalConstructionFailure>(true,&None,self.body)}if self.mutation.is_some(){return self.retirement.next_owner_demands::<EnergyModelMutation>(true,&None,self.body)}if self.rows.is_some(){return self.retirement.next_owner_demands::<Vec<EnergyModelMutation>>(true,&None,self.body)}Ok(Default::default())}}
impl ArtifactCommandWork<App> for EnergyModelCommandWork{
 fn tool_id(&self)->&'static str{self.bounded.tool_id}
 fn receive_original_command(&mut self,command:&mut EnergyModelEditorCommand,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let EnergyModelEditorCommand::ApplyNativeMutation{mutation,..}=command else{return Ok(true)};if !self.construction.settling()&&(self.native||self.mutation.is_some()||mutation.is_none()){return Err(invalid().into())}let d=RetirementDemand{copy_bytes:2*size_of::<Option<EnergyModelMutation>>()+size_of::<(bool,usize)>(),depth:1,..Default::default()};let body=cx.retained_grant().maximum_copy_bytes;stepped(cx,&mut self.construction,&mut self.unit,d,||{*self.mutation=mutation.take();self.body=body;self.native=true;Ok(())})}
 fn extent(&self,command:&EnergyModelEditorCommand,snapshot:&EnergyModelSnapshot,interaction:&protocol::InteractionState,context:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>)->Option<usize>{self.bounded.extent(command,snapshot,interaction,context)}
 fn work_demands(&self,input:&ArtifactCommandInputs<'_,App>,body:usize)->Result<RetirementDemand,ValueError>{if station::StationWork::handles(input){return self.station.demand(input,body)}if matches!(input.command,EnergyModelEditorCommand::ExportModel{format} if format=="json"){return if self.born{self.json.as_ref().ok_or_else(invalid)?.work_demands()}else{Ok(JSON_BIRTH)}}if !self.native{return self.bounded.work_demands(input,body)}if self.emitted{return Err(invalid())}if self.rows.is_none(){Ok(RetirementDemand{copy_bytes:size_of::<Option<Vec<EnergyModelMutation>>>(),capacity_bytes:size_of::<EnergyModelMutation>(),depth:1,..Default::default()})}else{Ok(RetirementDemand{copy_bytes:size_of::<EnergyModelMutation>()+size_of::<Option<Vec<EnergyModelMutation>>>()+size_of::<Output>()+size_of::<bool>(),depth:1,..Default::default()})}}
 fn step(&mut self,input:&ArtifactCommandInputs<'_,App>,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<App>,OriginalTurnFailure>{
  if station::StationWork::handles(input) {
      self.body = cx.retained_grant().maximum_copy_bytes;
      return self.station.step(input, cx, &mut self.construction);
  }
  if matches!(input.command,EnergyModelEditorCommand::ExportModel{format} if format=="json"){
   if !self.born {
       self.body = cx.retained_grant().maximum_copy_bytes;
       self.born = built(cx, &mut self.construction, &mut self.json, construction(JSON_BIRTH), || {
           let mut json = super::json::JsonExport::default();
           let filename = format!("{}.json", crate::file_transfer::file_stem(&input.snapshot.model.read().name));
           let retained_capacity_bytes = filename.capacity();
           json.set_filename(filename);
           Ok((json, RetainedCloneProgress { retained_capacity_bytes, ..receipt(JSON_BIRTH) }))
       })?;
       return Ok(if self.born { ArtifactCommandWorkStep::Progress { stage: "energy-json-filename", preview: b"" } }
           else { ArtifactCommandWorkStep::Pending { stage: "energy-json-filename", preview: b"" } });
   }
   return self.json.as_mut().ok_or_else(invalid)?.step(input,cx)
  }
  if !self.native&&gesture_reduce::handles(input.command){return gesture_step(input).map_err(OriginalTurnFailure::from)}
  if !self.native{return self.bounded.step(input,cx)}let d=self.work_demands(input,self.body)?;
  if !self.born&&!self.construction.settling(){if let Some(mutation)=self.mutation.as_ref(){multi_edit::admitted(mutation,input.snapshot).map_err(OriginalTurnFailure::from)?;}}
  if !self.born{self.born=built(cx,&mut self.construction,&mut self.rows,construction(d),||{let mut rows=Vec::new();rows.try_reserve_exact(1).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"original Energy command row could not be reserved"))?;let mut p=receipt(d);p.retained_capacity_bytes=rows.capacity()*size_of::<EnergyModelMutation>();Ok((rows,p))})?;return Ok(ArtifactCommandWorkStep::Pending{stage:"energy-original-command-row",preview:&[]})}
  if !self.emitted{self.emitted=stepped(cx,&mut self.construction,&mut self.unit,d,||{let mutation=self.mutation.take().ok_or_else(invalid)?;self.rows.as_mut().ok_or_else(invalid)?.push(mutation);self.consumed=true;Ok(())})?;if !self.emitted{return Ok(ArtifactCommandWorkStep::Pending{stage:"energy-original-command-handoff",preview:&[]})}}
  Ok(ArtifactCommandWorkStep::Complete(Output::mutations(self.rows.take().ok_or_else(invalid)?)))}
 fn terminal_frame_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
 fn reports_progress(&self)->bool{self.json.is_some()||!self.station.empty()}
 fn publishes_checkpoints(&self) -> bool { self.json.is_some() }
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_quote()?.copy_bytes)}
 fn next_close_capacity_byte_demand(&self,_:usize)->Result<usize,ValueError>{Ok(self.close_quote()?.capacity_bytes)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_quote()?.release_bytes)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_quote()?.depth)}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  if !self.station.empty() {
      let progress = self.station.close(cx)?;
      return Ok(InteractiveJobCloseStep::Pending { progress });
  }
  if let Some(json)=self.json.as_mut(){let step=json.close(cx)?;if json.is_empty(){self.json=None;}return Ok(if self.json.is_none()&&self.owned_is_empty()&&self.construction.terminal_is_empty(){InteractiveJobCloseStep::Complete{progress:step.progress()}}else{InteractiveJobCloseStep::Pending{progress:step.progress()}})}
  if self.terminal_is_empty(){return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})}
  if self.failure.is_none()&&self.construction.failure_untaken(){self.construction.take_failure_into_step(&mut self.failure,cx)?;return Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})}
  if self.owned_is_empty(){if !self.construction.terminal_is_empty(){self.construction.close_step(cx)?;}return Ok(if self.terminal_is_empty(){InteractiveJobCloseStep::Complete{progress:Default::default()}}else{InteractiveJobCloseStep::Pending{progress:Default::default()}})}
  let d=self.close_quote()?;let body=self.body;
  let step=semio_framework_job::close_original_effect_step(cx,d,|effect|{if !self.retirement.is_empty(){return self.retirement.step_granted(body,effect)}if self.failure.is_some(){return begun(&mut self.retirement,&mut self.failure,effect)}if self.mutation.is_some(){return begun(&mut self.retirement,&mut self.mutation,effect)}if self.rows.is_some(){return begun(&mut self.retirement,&mut self.rows,effect)}settled(effect,Ok(RetainedCloneStep::Complete(Default::default())))})?;
  let progress=step.progress();
  Ok(if self.terminal_is_empty(){InteractiveJobCloseStep::Complete{progress}}else{InteractiveJobCloseStep::Pending{progress}})
 }
 fn terminal_is_empty(&self)->bool{self.owned_is_empty()&&self.construction.terminal_is_empty()}
}
/// 🕹️ A direct-editing command reads its window's gesture transient and selection and publishes both lanes at once.
fn gesture_step(input:&ArtifactCommandInputs<'_,App>)->Result<ArtifactCommandWorkStep<App>,Fault>{
 let view=input.context.and_then(|context|context.view_state.as_deref());
 let transient=model_window::transient::from_snapshot(input.context.and_then(|context|context.window_transient.as_ref()));
 let selection=input.interaction.selection.get(ENERGY_MODEL_INTERACTION_DOMAIN).map_or(&[][..],|selection|selection.ids.as_slice());
 let(emit,state)=gesture_reduce::gesture_emit(input.command,&ArtifactView::with_operation(input.snapshot,input.history,input.operation.clone()),selection,input.context.and_then(|context|context.window_config.as_ref()).and_then(|config|config.get::<model_window::config::EnergyModelWindowConfigOwner>()).map_or(&[][..],|window|window.hidden_zones.as_slice()),view,&transient)?;
 let Some(state)=state else{return Ok(ArtifactCommandWorkStep::Complete(emit))};
 let view=view.ok_or_else(||crate::editor_commands::refusal("energy.model.3d.window-required","a window gesture requires a concrete 3d model window","eine Geste braucht ein konkretes 3D-Modellfenster"))?;
 Ok(ArtifactCommandWorkStep::CompleteWithEphemeral{emit,ephemeral:semio_plugin::EphemeralEmit{presence:Vec::new(),transient:Vec::new(),window_transient:vec![model_window::transient::addressed(view,state)?]}})
}
impl Drop for EnergyModelCommandWork{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original Energy command work requires funded closure")}}

