//! 🧵️ Retains cancellable path simplification until one semantic geometry mutation is ready.
use crate::{DRAWING_BOUNDED_PAYLOAD_SCHEMA, DRAWING_PATH_PUBLICATION_CONTRACTS, DRAWING_PATH_TOOL_IDS, DrawingCommand, DrawingPlayApp, DrawingWindowCommandWork};
use semio_s_artifact_draw_drawing_editor_interaction::DRAWING_POINT_DOMAIN;
use semio_s_artifact_draw_drawing_editor_tool as canvas_pointer_down;
#[cfg(test)] use semio_s_artifact_draw_drawing_editor_commands::edit_path;
use semio_s_artifact_draw_drawing_geometry::editing::PathEdit;
use semio_s_artifact_draw_drawing_geometry::editing::simplify::PathSimplifyJob;
use semio_plugin::retained_command::{ArtifactCommandWork,ArtifactCommandInputs,ArtifactCommandWorkStep};
use semio_framework_value::{retirement::controlled::ControlledRetirement, retained_clone::{RetainedCloneGrant}, ValueError};
use semio_framework_value_persistent::list::PagedList;
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA;
use semio_framework::Fault;
use semio_plugin::component::Emit;
use semio_framework_interaction as interaction;
pub type App=semio_plugin::EditorApp<DrawingPlayApp>;
#[derive(semio_framework_value::RetireOwned)]
struct Workspace {source:PagedList<semio_s_artifact_draw_drawing_model::PathSegment,{usize::MAX}>,job:Option<PathSimplifyJob>}
pub struct Work {workspace:Option<ControlledRetirement<Workspace>>,identity:Option<usize>,complete:bool,closing:bool}
impl Work {
    pub fn new()->Self {Self {workspace:None,identity:None,complete:false,closing:false}}
}
impl ArtifactCommandWork<App> for Work {
    fn terminal_frame_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
    fn tool_id(&self)->&'static str {"editPath"}
    fn work_demands(&self,_input:&ArtifactCommandInputs<'_,App>,_maximum_copy_bytes:usize)->Result<semio_framework_value::RetirementDemand,ValueError> {Ok(semio_framework_value::RetirementDemand {copy_bytes:size_of::<Self>()+size_of::<semio_s_artifact_draw_drawing_model::PathSegment>(),depth:1,..Default::default()})}
    fn extent(&self,command:&DrawingCommand,snapshot:&DrawingSnapshot,interaction:&protocol::InteractionState,_context:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>)->Option<usize> {
        let DrawingCommand::EditPath(payload)=command else {return None};
        if let PathEdit::Simplify {tolerance}=payload.edit.as_ref() {if !tolerance.is_finite()||!(1e-6..=1e6).contains(tolerance) {return None;}}
        let DrawingLayerNode::Path(path)=semio_s_artifact_draw_drawing_model::find_drawing_layer(snapshot,&payload.layer_id)? else {return None};
        (!self.complete&&path.segments.len()<=65536&&snapshot.layers.len()+snapshot.assets.len()<=4096&&interaction.selection.values().all(|value|value.ids.len()<=4096)).then_some(1)
    }
    fn step(&mut self,input:&ArtifactCommandInputs<'_,App>,cx:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<App>, semio_framework_job::OriginalTurnFailure> {
        if self.complete||self.closing {return Err(Fault::from("drawing-path-work-terminal").into());}
        if cx.is_cancelled() {return Err(Fault::from("Path simplification cancelled").into());}
        let DrawingCommand::EditPath(payload)=input.command else {return Err(Fault::from("drawing-path-command-required").into());};
        let PathEdit::Simplify {tolerance}=payload.edit.as_ref() else {
            let mut work=DrawingWindowCommandWork::new("editPath",false);
            let result=work.step(input,cx)?;self.complete=true;return Ok(result);
        };
        let identity=input.snapshot as*const DrawingSnapshot as usize;
        if self.identity.is_some_and(|previous|previous!=identity) {return Err(Fault::from("Path simplification source changed").into());}
        self.identity=Some(identity);
        if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(input.snapshot,&payload.layer_id) {return Err(Fault::from("Unlock the path before editing").into());}
        let Some(DrawingLayerNode::Path(path))=semio_s_artifact_draw_drawing_model::find_drawing_layer(input.snapshot,&payload.layer_id) else {return Err(Fault::from("Select a path to edit").into());};
        let owner=self.workspace.get_or_insert_with(||ControlledRetirement::new(Workspace {source:Default::default(),job:None}).unwrap_or_else(|_|unreachable!()));
        let workspace=owner.original_mut().ok_or_else(||Fault::from("drawing-path-retirement-started"))?;
        while !cx.should_yield()&&cx.retained_work_can_enter(semio_framework_value::RetirementDemand {depth:1,..Default::default()}) {
            if cx.is_cancelled() {return Err(Fault::from("Path simplification cancelled").into());}
            if workspace.job.is_none() {
                if workspace.source.len()<path.segments.len() {
                    cx.set_stage("path-copy");
                    workspace.source.try_push(path.segments.get(workspace.source.len()).unwrap().clone()).map_err(|error|Fault::from(error.to_string()))?;
                    cx.consume_fuel(1);cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress {copied_items:1,..Default::default()})?;continue;
                }
                workspace.job=Some(PathSimplifyJob::new_paged(std::mem::take(&mut workspace.source),*tolerance).map_err(Fault::from)?);
                cx.consume_fuel(1);cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress {copied_items:1,..Default::default()})?;continue;
            }
            let job=workspace.job.as_mut().unwrap();
            let progress=job.advance(1).map_err(Fault::from)?;
            cx.set_stage(match progress.phase {semio_s_artifact_draw_drawing_geometry::editing::simplify::PathSimplifyPhase::Scanning=>"path-scan",semio_s_artifact_draw_drawing_geometry::editing::simplify::PathSimplifyPhase::Reducing=>"path-simplify",semio_s_artifact_draw_drawing_geometry::editing::simplify::PathSimplifyPhase::Building=>"path-build",semio_s_artifact_draw_drawing_geometry::editing::simplify::PathSimplifyPhase::Complete=>"path-publish"});
            cx.consume_fuel(1);cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress {copied_items:1,..Default::default()})?;
            if !progress.done {continue;}
            self.complete=true;
            if job.result().map_err(Fault::from)?.len()==path.segments.len() {return Ok(ArtifactCommandWorkStep::Complete(Emit::default()));}
            let segments=job.take_result().map_err(Fault::from)?;
            let mut emit=Emit::mutations(vec![semio_s_artifact_draw_drawing_transform::update_path_geometry::mutation::update_path_geometry(path.base.id.clone(),segments)]);
            if let Some(selection)=input.interaction.selection.get(DRAWING_POINT_DOMAIN) {
                let retained=selection.ids.iter().filter(|id|semio_s_artifact_draw_drawing_editor_interaction::points::parse_point_id(id).is_some_and(|point|point.layer_id!=payload.layer_id)).cloned().collect::<Vec<_>>();
                emit.effects.push(canvas_pointer_down::point_selection_effect(&retained));
            }
            return Ok(ArtifactCommandWorkStep::Complete(emit));
        }
        Ok(ArtifactCommandWorkStep::Progress {stage:"path-simplify",preview:b""})
    }
    fn begin_close(&mut self) {self.closing=true;}
    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::InteractiveJobCloseStep;
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let Some(workspace) = self.workspace.as_mut() else {
            return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() });
        };
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = workspace.next_demand(body)?;
        let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| workspace.step(body, effect))?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }
    fn next_close_copy_byte_demand(&self)->Result<usize,ValueError> {self.workspace.as_ref().map(|owner|owner.next_copy_byte_demand()).unwrap_or(Ok(0))}
    fn next_close_capacity_byte_demand(&self,copy:usize)->Result<usize,ValueError> {self.workspace.as_ref().map(|owner|owner.next_capacity_byte_demand(copy)).unwrap_or(Ok(0))}
    fn next_close_release_byte_demand(&self)->Result<usize,ValueError> {self.workspace.as_ref().map(|owner|owner.next_release_byte_demand()).unwrap_or(Ok(0))}
    fn next_close_depth_demand(&self)->Result<usize,ValueError> {self.workspace.as_ref().map(|owner|owner.next_depth_demand()).unwrap_or(Ok(0))}
    fn terminal_is_empty(&self)->bool {self.closing&&self.workspace.as_ref().is_none_or(|owner|owner.terminal_is_empty())}
}
pub struct DrawingPathCommandJobFactory {keys:Vec<semio_framework::ToolFactoryKey>}
impl DrawingPathCommandJobFactory {pub fn new(controller:&str)->Self {Self {keys:vec![semio_framework::ToolFactoryKey::new(controller,"editPath")]}}}
impl semio_framework::ToolJobFactory for DrawingPathCommandJobFactory {
    type Payload=semio_plugin::retained_command::ArtifactRetainedCommandPayload<App>;
    type Job=semio_plugin::retained_command::ArtifactRetainedCommandJob<App>;
    fn keys(&self)->&[semio_framework::ToolFactoryKey] {&self.keys}
    fn payload_schema_id(&self)->&str {DRAWING_BOUNDED_PAYLOAD_SCHEMA}
    fn classification(&self)->semio_framework::InteractiveJobClassification {semio_framework::InteractiveJobClassification::Migrated}
    fn execution_contract(&self)->semio_framework::ToolExecutionContract {semio_framework::ToolExecutionContract::resumable(65536,4096,1,262144,7500,1,1)}
 semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:65536,checkpoint_resume:false);
}
impl semio_plugin::ArtifactOwnedToolJobFactory for DrawingPathCommandJobFactory {
    type Owner=App;
    const TOOL_IDS:&'static[&'static str]=DRAWING_PATH_TOOL_IDS;
    const DOCUMENT_SCHEMA:&'static str=DRAWING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS:&'static[semio_plugin::ArtifactToolPublicationContract]=DRAWING_PATH_PUBLICATION_CONTRACTS;
}
pub fn build(request:&mut Option<semio_plugin::ArtifactOwnedToolJobRequest<App>>,output:&mut Option<semio_plugin::ErasedToolJob>,cx:&mut semio_plugin::__job::StepContext<'_>)->Result<bool,semio_plugin::__job::OriginalTurnFailure>{
 let original=request.as_ref().ok_or_else(||semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated,"original Path editing request is absent"))?;
 let work=Work::new();
 if original.tool_id!="editPath"||<Work as ArtifactCommandWork<App>>::extent(&work,&original.command,&original.snapshot,&original.interaction_state,Some(&original.context))!=Some(1) {return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::OwnershipLimit,"Path editing exceeds its registered source capacity").into());}
 semio_plugin::retained_command::producer::admit_retained_tool_producer(request,output,cx,DrawingCommand::command_id,65536,4096,false,|_|work)
}

