//! 📋️ The framework-owned clipboard work every editor declaring a clipboard media type inherits: `copy` and `cut` author the clipboard write, `paste` the placed mutations, each through the request's one completion cell.
use semio_plugin_decl_app::tool_contract::{ArtifactReservedToolInput,ArtifactReservedToolJobRequest,ArtifactToolCompletionRejection};
use semio_plugin_decl_app::app_emission::EphemeralEmit;
use semio_framework_job::{InteractiveJobCloseStep,InteractiveJobStep,JobOutcomeBorrow,JobOutcomeDescriptor,JobOutcomeKind,JobOutcomeView,OriginalJobReturnClaim,OriginalTurnFailure,StepContext};
use semio_framework_value::{DslValue,FromValue,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::RetainedCloneClose};
use semio_framework::{Fault,kernel::{ClipboardFragment,Effect,PastePlacement}};
use semio_plugin_decl_views::{AppOperationContext,InteractionHoverState,PeerPresenceRoot};
use semio_plugin_interaction::interaction_topology::empty_draft_references;
use semio_os_kernel::InteractionState;
use crate::{ArtifactEditor,ArtifactView,ArtifactViewer,ConfigView,Emit,EditorApp,InteractionView,ViewerApp};

/// 🚫️ Preserves an authored refusal or supplies the framework notice for empty copy selections.
fn copy_refusal(error: semio_framework::kernel::ClipboardError) -> Fault {
    use semio_framework::kernel::ClipboardError as E;
    match error {
        E::EmptySelection => Fault::new(semio_framework::kernel::FaultOrigin::App, "clipboard.copy.empty-selection".to_string(), "nothing is selected to copy"),
        E::Refused(fault) => fault,
        other => Fault::from(other.to_string()),
    }
}

/// 🫙️ The refusal of a paste that carries no readable fragment: the framework-declared `clipboard.paste.empty` (EN/DE notice in `FRAMEWORK_FAULT_NOTICE_LABELS`).
fn paste_empty_refusal()->Fault{Fault::new(semio_framework::kernel::FaultOrigin::App,"clipboard.paste.empty".to_string(),"the clipboard holds nothing this editor can paste")}

/// 🚧️ The refusal of a paste by its typed error: an incompatible media type is the framework-declared `clipboard.paste.incompatible`, an unreadable fragment `clipboard.paste.unreadable` (EN/DE notices in `FRAMEWORK_FAULT_NOTICE_LABELS`), any other error its own message.
pub fn paste_refusal(error:semio_framework::kernel::ClipboardError)->Fault{use semio_framework::kernel::ClipboardError as E;match error{
 E::IncompatibleMediaType(media_type)=>Fault::new(semio_framework::kernel::FaultOrigin::App,"clipboard.paste.incompatible".to_string(),format!("clipboard fragment media type {media_type:?} not accepted by this app")),
 E::ParseFailed(message)=>Fault::new(semio_framework::kernel::FaultOrigin::App,"clipboard.paste.unreadable".to_string(),format!("clipboard fragment failed to parse: {message}")),
 E::Refused(fault)=>fault,
 other=>Fault::from(other.to_string())}}

/// 📋️ Authors the clipboard outcome of one reserved `copy`, `cut` or `paste` request from the editor's own clipboard hooks.
pub(crate) struct EditorClipboardWork<E:ArtifactEditor>{rejected:Option<ArtifactToolCompletionRejection<EditorApp<E>>>,retirement:RetainedCloneClose,completed:bool,closing:bool}
impl<E:ArtifactEditor> Default for EditorClipboardWork<E>{fn default()->Self{Self{rejected:None,retirement:Default::default(),completed:false,closing:false}}}
/// 📋️ The emission of one `copy`, `cut` or `paste` from the editor's own clipboard hooks: `copy` and `cut` answer the fragment as a clipboard write, `cut` and `paste` their operations. An editor declaring no clipboard media type emits nothing.
pub fn editor_clipboard_emit<E:ArtifactEditor>(tool:&str,args:Option<&DslValue>,document:&ArtifactView<'_,E::Snapshot>,config:&ConfigView<'_,E::Config>,interaction:&InteractionState,locale:Option<semio_ui_locale::Locale>)->Result<Emit<E::Mutation,E::ConfigMutation,E::DraftMutation>,Fault>{
 if E::clipboard_media_type().is_none(){return Ok(Emit::default())}
 let hover=InteractionHoverState::default();
 let view=InteractionView::new(interaction,&hover,&PeerPresenceRoot::EMPTY,empty_draft_references()).with_input_locale(locale);
 match tool{
  "paste"=>{
   let Some(args)=args else{return Err(paste_empty_refusal())};
   let Some(fragment)=args.get("fragment").and_then(|value|ClipboardFragment::from_value(value.clone()).ok()) else{return Err(paste_empty_refusal())};
   let placement=PastePlacement::from_action_args(args).map_err(|error|Fault::from(error.to_string()))?;
   let placement=E::paste_placement(document,config,&view,placement).map_err(paste_refusal)?;
   E::paste_emit_into(document,config,&view,&fragment,&placement).map_err(paste_refusal)
  },
  tool=>{
   let fragment=if tool=="cut"{E::cut_fragment(document,config,&view)}else{E::copy_fragment(document,config,&view)}.map_err(copy_refusal)?;
   let mut emit=Emit::effect(Effect::ClipboardWrite{fragment});
   if tool=="cut"{let cut=E::cut_emit(document,config,&view);emit.artifact_mutations=cut.artifact_mutations;emit.config_mutations=cut.config_mutations;emit.child_preparations=cut.child_preparations;emit.ui_scope=cut.ui_scope;emit.interaction_writes=cut.interaction_writes}
   Ok(emit)
  },
 }
}

impl<E:ArtifactEditor> EditorClipboardWork<E>{
 fn emit(request:&ArtifactReservedToolJobRequest<EditorApp<E>>)->Result<Emit<E::Mutation,E::ConfigMutation,E::DraftMutation>,Fault>{
  let Some(ArtifactReservedToolInput::Action{args,interaction}) = request.input.as_ref() else{return Err(Fault::from("the clipboard requires an action input"))};
  let operation=AppOperationContext{app_instance_id:request.app_instance_id,parent_document_id:request.parent_document_id.clone(),operation_id:0,generation:0,canonical_base_revision:request.canonical_base_revision,retained:request.retained,authoring_seed:request.authoring_seed.clone()};
  let mut document=ArtifactView::with_operation(request.snapshot.as_ref(),request.history.as_ref(),operation);
  document.children=request.children.clone();
  let config=ConfigView{snapshot:request.config.as_ref(),window:request.window_config.as_ref().map(|authority| &authority.snapshot)};
  let locale=request.ui_axes.as_ref().map(|(locale,_)|*locale);
  editor_clipboard_emit::<E>(request.tool_id.as_str(),args.as_ref(),&document,&config,interaction.get(),locale)
 }
 fn step_value<'a>(&'a mut self,request:&mut ArtifactReservedToolJobRequest<EditorApp<E>>,cx:&mut StepContext<'_>)->Result<Option<JobOutcomeBorrow<'a>>,OriginalTurnFailure>{
  if cx.is_cancelled(){return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into)}
  if self.rejected.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"the clipboard completion remains rejected").into())}
  if cx.should_yield(){return Ok(None)}
  if !self.completed{
   let emit=Self::emit(request);cx.consume_fuel(1);
   if let Err(rejected)=request.completion.complete(emit,EphemeralEmit::default()){self.rejected=Some(rejected);return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"the clipboard completion was rejected").into())}
   self.completed=true;
  }
  JobOutcomeBorrow::admit_complete(cx,None,None).map_err(Into::into)
 }
}
impl<E:ArtifactEditor> semio_plugin_decl_app::tool_contract::ArtifactReservedWork<EditorApp<E>> for EditorClipboardWork<E>{
 fn step<'a>(&'a mut self,request:&'a mut ArtifactReservedToolJobRequest<EditorApp<E>>,cx:&mut StepContext<'_>,_:&mut OriginalJobReturnClaim<'_>)->InteractiveJobStep<'a>{InteractiveJobStep::from_callback(self.step_value(request,cx))}
 fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{match descriptor.kind(){JobOutcomeKind::Cancelled=>descriptor.cancelled(),JobOutcomeKind::Yield=>descriptor.yielded(),_=>descriptor.complete(None,None)}}
 fn begin_close(&mut self){self.closing=true}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.retirement.next_owner_demands::<ArtifactToolCompletionRejection<EditorApp<E>>>(self.rejected.is_some(),&None,body)}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  self.closing=true;let body=cx.retained_grant().maximum_copy_bytes;let demand=self.close_demands(body)?;
  let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|{
   if self.retirement.is_empty(){let turn=self.retirement.begin_granted(&mut self.rejected,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{work:turn.work,result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into)})}
   else{self.retirement.step_granted(body,effect)}
  })?;
  Ok(if self.terminal_is_empty(){InteractiveJobCloseStep::Complete{progress:step.progress()}}else{step})
 }
 fn terminal_is_empty(&self)->bool{self.closing&&self.rejected.is_none()&&self.retirement.is_empty()}
}

/// 📋️ The viewer's copy outcome over its document, config and interaction selection: nothing when it declares no clipboard media type, the framework-declared `clipboard.copy.empty-selection` refusal when nothing is selected, else exactly one clipboard write and never a document mutation.
pub fn viewer_copy_emit<V:ArtifactViewer>(document:&ArtifactView<'_,V::Snapshot>,config:&ConfigView<'_,V::Config>,interaction:&semio_os_kernel::InteractionState)->Result<Emit<V::Mutation,V::ConfigMutation,semio_plugin_decl_views::NoDraftMutation>,Fault>{
 if V::clipboard_media_type().is_none(){return Ok(Emit::default())}
 let hover=InteractionHoverState::default();
 let view=InteractionView::new(interaction,&hover,&PeerPresenceRoot::EMPTY,empty_draft_references());
 let fragment=V::copy_fragment(document,config,&view).map_err(copy_refusal)?;
 Ok(Emit::effect(Effect::ClipboardWrite{fragment}))
}

/// 🧵️ Admits or resumes the editor Clipboard producer beside another reserved producer.
pub fn admit_editor_clipboard<E: ArtifactEditor>(source: &mut Option<ArtifactReservedToolJobRequest<EditorApp<E>>>, body: &mut Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactReservedJob + Send>>, construction: &mut semio_framework_job::OriginalConstructionAdmission, cx: &mut StepContext<'_>) -> Result<Option<bool>, OriginalTurnFailure> {
    use semio_plugin_decl_app::tool_contract::{ArtifactReservedRequestJob, admit_reserved_work};
    let resumed = body.as_ref().is_some_and(|job| (&**job as &dyn std::any::Any).is::<ArtifactReservedRequestJob<EditorApp<E>, EditorClipboardWork<E>>>());
    let requested = source.as_ref().is_some_and(|request| matches!(request.tool_id.as_str(), "copy" | "cut" | "paste") && matches!(request.input, Some(ArtifactReservedToolInput::Action { .. })));
    if !resumed && !requested { return Ok(None); }
    admit_reserved_work::<EditorApp<E>, EditorClipboardWork<E>>(source, body, construction, cx).map(Some)
}

/// 📋️ Completes one reserved `copy` of a viewer: the viewer's own clipboard hook writes the framework interaction selection onto the workspace clipboard, and a viewer declaring no clipboard media type settles with the empty emission instead of refusing for want of a producer. It never emits a document mutation.
pub(crate) struct ViewerClipboardWork<V:ArtifactViewer>{rejected:Option<ArtifactToolCompletionRejection<ViewerApp<V>>>,retirement:RetainedCloneClose,completed:bool,closing:bool}
impl<V:ArtifactViewer> Default for ViewerClipboardWork<V>{fn default()->Self{Self{rejected:None,retirement:Default::default(),completed:false,closing:false}}}
impl<V:ArtifactViewer> ViewerClipboardWork<V>{
 fn emit(request:&ArtifactReservedToolJobRequest<ViewerApp<V>>)->Result<Emit<V::Mutation,V::ConfigMutation,semio_plugin_decl_views::NoDraftMutation>,Fault>{
  if V::clipboard_media_type().is_none(){return Ok(Emit::default())}
  let Some(ArtifactReservedToolInput::Action{interaction,..}) = request.input.as_ref() else{return Err(Fault::from("the clipboard requires an action input"))};
  let operation=AppOperationContext{app_instance_id:request.app_instance_id,parent_document_id:request.parent_document_id.clone(),operation_id:0,generation:0,canonical_base_revision:request.canonical_base_revision,retained:request.retained,authoring_seed:request.authoring_seed.clone()};
  let document=ArtifactView::with_operation(request.snapshot.as_ref(),request.history.as_ref(),operation);
  let config=ConfigView{snapshot:request.config.as_ref(),window:request.window_config.as_ref().map(|authority| &authority.snapshot)};
  viewer_copy_emit::<V>(&document,&config,interaction.get())
 }
 fn step_value<'a>(&'a mut self,request:&mut ArtifactReservedToolJobRequest<ViewerApp<V>>,cx:&mut StepContext<'_>)->Result<Option<JobOutcomeBorrow<'a>>,OriginalTurnFailure>{
  if cx.is_cancelled(){return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into)}
  if self.rejected.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"the clipboard completion remains rejected").into())}
  if cx.should_yield(){return Ok(None)}
  if !self.completed{
   let emit=Self::emit(request);cx.consume_fuel(1);
   if let Err(rejected)=request.completion.complete(emit,EphemeralEmit::default()){self.rejected=Some(rejected);return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"the clipboard completion was rejected").into())}
   self.completed=true;
  }
  JobOutcomeBorrow::admit_complete(cx,None,None).map_err(Into::into)
 }
}
impl<V:ArtifactViewer> semio_plugin_decl_app::tool_contract::ArtifactReservedWork<ViewerApp<V>> for ViewerClipboardWork<V>{
 fn step<'a>(&'a mut self,request:&'a mut ArtifactReservedToolJobRequest<ViewerApp<V>>,cx:&mut StepContext<'_>,_:&mut OriginalJobReturnClaim<'_>)->InteractiveJobStep<'a>{InteractiveJobStep::from_callback(self.step_value(request,cx))}
 fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{match descriptor.kind(){JobOutcomeKind::Cancelled=>descriptor.cancelled(),JobOutcomeKind::Yield=>descriptor.yielded(),_=>descriptor.complete(None,None)}}
 fn begin_close(&mut self){self.closing=true}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.retirement.next_owner_demands::<ArtifactToolCompletionRejection<ViewerApp<V>>>(self.rejected.is_some(),&None,body)}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  self.closing=true;let body=cx.retained_grant().maximum_copy_bytes;let demand=self.close_demands(body)?;
  let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|{
   if self.retirement.is_empty(){let turn=self.retirement.begin_granted(&mut self.rejected,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{work:turn.work,result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into)})}
   else{self.retirement.step_granted(body,effect)}
  })?;
  Ok(if self.terminal_is_empty(){InteractiveJobCloseStep::Complete{progress:step.progress()}}else{step})
 }
 fn terminal_is_empty(&self)->bool{self.closing&&self.rejected.is_none()&&self.retirement.is_empty()}
}
