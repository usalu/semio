//! 🥞️ Original retained layer baking publishes direct raw pixels through one funded private owner.
use semio_s_artifact_raster_raster_import_ingress::image_storage::admit_mutations;
use crate::RasterCommand;
use crate::commands::work_app::RasterWorkApp;
use crate::config::{RasterConfig,RasterConfigMutation};
use semio_s_artifact_raster_raster_model::{RasterLayerNode,layer_node_id};
use semio_s_artifact_raster_raster_model::SemioImageSnapshot;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_plugin::{ArtifactView,ConfigView,Emit,Fault};
use semio_plugin::retained_command::{ArtifactCommandInputs,ArtifactCommandWork,ArtifactCommandWorkStep};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::RetainedCloneClose};
use semio_framework_value_derive::{FromValue,ToValue};
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetirementPollExit};
use std::mem::ManuallyDrop;
thread_local!{static BAKE_DIAGNOSTIC_PHASE:std::cell::Cell<Option<u8>>=const{std::cell::Cell::new(None)};}
fn trace_bake_phase<const MERGE:bool>(owner:&LayerBakeOwner<MERGE>,body:usize,demand:RetirementDemand){
 if !semio_framework_job::runtime_diagnostics_enabled(){return}let phase=owner.diagnostic_phase();BAKE_DIAGNOSTIC_PHASE.with(|last|{if last.get()!=Some(phase){last.set(Some(phase));eprintln!("raster bake phase={phase} merge={MERGE} body={body} demand={demand:?} minimum_work={}",owner.minimum_work());}});
}
const BAKE_PREPARE:&[u8]=br#"{"en":"Preparing layers","de":"Ebenen werden vorbereitet"}"#;
const BAKE_RENDER:&[u8]=br#"{"en":"Baking layers","de":"Ebenen werden gerendert"}"#;

#[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
#[dsl(keyword="flatten-layers")]
pub struct FlattenLayers{pub name:Option<String>}

semio_ui_locale::app_labels! {
    /// 🥞️ The label set of the flattened result layer: the name a flatten gives its layer when the caller states none.
    pub struct RasterFlattenLabels {
        flattened_image: native_en "Flattened Image", native_de "Reduziertes Bild", reuse_en "Flattened Image", reuse_de "Reduziertes Bild";
    }
}

/// 🗣️ The result layer's name in the dispatching locale, empty when the job carries no view (a nameless flatten is then refused).
fn flattened_default_name<A:RasterWorkApp>(input:&ArtifactCommandInputs<'_,A>)->&'static str{input.context.and_then(|context|context.view_state.as_deref()).map_or("",|view|semio_plugin::resolve_labels::<RasterFlattenLabels>(view).flattened_image.as_str())}
pub fn handle(_payload:&FlattenLayers,_doc:&ArtifactView<'_,RasterSnapshot>,_cfg:&ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault>{Err(Fault::from("raster.flatten-requires-retained-work"))}

#[path="🧵️work/🦀️.rs"]mod work;
pub use work::LayerBakeOwner;

pub struct LayerBakeWork<const MERGE:bool>{owner:ManuallyDrop<Option<LayerBakeOwner<MERGE>>>,pending:ManuallyDrop<Option<Emit<RasterMutation,RasterConfigMutation>>>,retirement:RetainedCloneClose,closing:bool}
impl<const MERGE:bool>Default for LayerBakeWork<MERGE>{fn default()->Self{Self{owner:ManuallyDrop::new(None),pending:ManuallyDrop::new(None),retirement:Default::default(),closing:false}}}
impl<const MERGE:bool>LayerBakeWork<MERGE>{
    fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(owner)=self.owner.as_ref(){return owner.close_demands(body)}self.retirement.next_owner_demands::<Emit<RasterMutation,RasterConfigMutation>>(self.pending.is_some(),&None,body)}
    fn close_owned(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
        if let Some(owner)=self.owner.as_mut(){
            let turn=owner.close_step(body,effect);
            if owner.terminal_is_empty(){self.owner.take();}
            return turn;
        }
        if !self.retirement.is_empty(){return self.retirement.step_granted(body,effect)}
        let result=self.retirement.begin_granted(&mut self.pending,effect).result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into);
        RetirementPollExit::settle(effect,result)
    }
    /// 🧲️ Drives an owner the caller admitted itself, such as a merge of a whole sibling range.
    pub fn adopt(&mut self,owner:LayerBakeOwner<MERGE>){assert!(self.owner.is_none(),"layer bake work already owns a bake");*self.owner=Some(owner);}
    pub fn admitted(&self)->bool{self.owner.is_some()}
    pub fn terminal_is_empty(&self)->bool{self.owner.is_none()&&self.pending.is_none()&&self.retirement.is_empty()}
}
impl<A:RasterWorkApp,const MERGE:bool>ArtifactCommandWork<A>for LayerBakeWork<MERGE>{
    fn terminal_frame_release_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self>())}
    fn tool_id(&self)->&'static str{if MERGE{"mergeDown"}else{"flattenLayers"}}
    fn extent(&self,command:&RasterCommand,_snapshot:&RasterSnapshot,_interaction:&protocol::InteractionState,_context:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>)->Option<usize>{matches!((MERGE,command),(false,RasterCommand::FlattenLayers(_))|(true,RasterCommand::MergeDown(_))).then_some(1)}
    fn work_demands(&self,_input:&ArtifactCommandInputs<'_,A>,body:usize)->Result<RetirementDemand,ValueError>{if let Some(owner)=self.owner.as_ref(){if !owner.output_ready(){let body=body.clamp(1,32768);let demand=owner.demands(body)?;trace_bake_phase(owner,body,demand);return Ok(demand)}}Ok(RetirementDemand{depth:1,..Default::default()})}
    fn step(&mut self,input:&ArtifactCommandInputs<'_,A>,cx:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<A>,semio_framework_job::OriginalTurnFailure>{
        if self.closing||cx.is_cancelled(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled,"raster bake is closing").into())}
        if self.owner.is_none(){if semio_framework_job::runtime_diagnostics_enabled(){eprintln!("raster bake begin merge={MERGE} progress={:?}",cx.retained_progress());}if cx.retained_grant().maximum_items==0||cx.retained_grant().maximum_depth==0{return Ok(ArtifactCommandWorkStep::Progress{stage:"bake-prepare",preview:BAKE_PREPARE})}*self.owner=Some(LayerBakeOwner::new(input.command,input.snapshot,flattened_default_name(input))?);cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);return Ok(ArtifactCommandWorkStep::Progress{stage:"bake-prepare",preview:BAKE_PREPARE})}
        let owner=self.owner.as_mut().unwrap();
        if owner.output_ready(){let notice=admit_mutations(input.snapshot,owner.mutations(),input.context.and_then(|context|context.view_state.as_deref()).map_or("en",|view|view.locale.as_str()))?;let turn=owner.take_emit(cx.retained_grant());let work=turn.work;let result=turn.result.map(|output|if let Some((mut emit,progress))=output{emit.effects.extend(notice.map(|message|semio_plugin::Effect::Notify{message}));*self.pending=Some(emit);RetainedCloneStep::Progress(progress)}else{RetainedCloneStep::Progress(Default::default())});semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(emit)=self.pending.take(){if semio_framework_job::runtime_diagnostics_enabled(){eprintln!("raster bake complete merge={MERGE} progress={:?}",cx.retained_progress());}return Ok(ArtifactCommandWorkStep::Complete(emit))}}
        else{if cx.fuel_remaining()<owner.minimum_work(){cx.note_silent_gate("raster-bake:minimum-work",None);return Ok(ArtifactCommandWorkStep::Progress{stage:"bake-prepare",preview:BAKE_PREPARE})}let body=cx.retained_grant().maximum_copy_bytes.min(32768).max(1);let grant=cx.retained_grant();if let Some((turn,_))=cx.with_original_source_effect(grant,|_,effect|owner.advance(input.command,input.snapshot,body,effect))?{if turn.work==0&&turn.result.as_ref().is_ok_and(|step|step.progress()==RetainedCloneProgress::default()){cx.note_silent_gate("raster-bake:owner-zero-work",None);}semio_framework_job::receive_original_retained_work(cx,turn)?;}else{cx.note_silent_gate("raster-bake:source-effect-unavailable",None);}}
        Ok(ArtifactCommandWorkStep::Progress{stage:"bake-layers",preview:BAKE_RENDER})
    }
    fn begin_close(&mut self){self.closing=true;if let Some(owner)=self.owner.as_mut(){owner.cancel();}}
    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{if self.terminal_is_empty(){return Ok(semio_framework_job::InteractiveJobCloseStep::Complete{progress:Default::default()})}let body=cx.retained_grant().maximum_copy_bytes;let demand=self.close_demands(body)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|self.close_owned(body,effect))}
    fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(32768)?.copy_bytes)}
    fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.close_demands(body)?.capacity_bytes)}
    fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(32768)?.release_bytes)}
    fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_demands(32768)?.depth)}
    fn terminal_is_empty(&self)->bool{LayerBakeWork::terminal_is_empty(self)}
}
impl<const MERGE:bool>Drop for LayerBakeWork<MERGE>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"layer bake work retains original private custody until funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.owner);ManuallyDrop::drop(&mut self.pending)}}}}
