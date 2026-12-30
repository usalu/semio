//! 🧵️ Vector and raster jobs of a prepared scene: tracing, Boolean, text and decoration passes over the plan of the core crate.
pub use semio_s_artifact_draw_drawing_scene_core::preparation::*;
use semio_framework_value::paged::Utf8Text;
use semio_framework_value_persistent::work::RetainedWorkLedger;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_job::{ClockStride,StepContext,OriginalWorkFailure};
use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, FillStyle, StrokeStyle, PathSegment};
use crate::picture::PicturePixels;
use crate::raster::{RasterSceneAsset, RasterSceneNode, RasterSceneContent, RasterSceneInput};
use crate::retirement::ScenePlanCloseJob;
use std::{collections::VecDeque,sync::Arc};
use semio_framework_value::retirement::{RetireOwned,RetirementCursor,controlled::ControlledRetirement};
use semio_framework_value::{OriginalRetirementPoll, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, ValueError, ValueRefusalKind};
use crate::booleans::{DocumentBooleanInput, DocumentBooleanJob, DocumentBooleanProgress, DocumentBooleanRetirement};
use crate::text::{DocumentTextJob, DocumentTextRetirement};
use crate::trace::{DocumentTraceInput, DocumentTraceJob, DocumentTraceProgress, DocumentTraceRetirement};
use crate::booleans::DocumentBooleanLimits;
use crate::trace::DocumentTraceLimits;
use crate::decoration::{needs_decoration, DocumentDecorationJob, DocumentDecorationProgress, DocumentDecorationRetirement};
#[cfg(any(test, feature = "testkit"))]
#[path="../🧰️testkit/🦀️.rs"]
pub mod testkit;
#[derive(Clone,Debug)]
pub struct DocumentRasterProgress{pub phase:&'static str,pub preparation:DocumentSceneProgress,pub tracing:Option<DocumentTraceProgress>,pub resolution:Option<DocumentBooleanProgress>,pub raster:Option<crate::raster::RasterSceneProgress>,pub nodes:usize,pub work:u64,pub done:bool}
#[derive(Clone,Copy,Debug)]
pub struct DocumentAlgorithmLimits{pub booleans:DocumentBooleanLimits,pub trace:DocumentTraceLimits,pub max_work:u64}
impl Default for DocumentAlgorithmLimits{fn default()->Self{Self{max_work:1000000000,trace:DocumentTraceLimits{max_pixels:16777216,max_admitted_pixels:67108864,max_source_bytes:268439552,max_edges:65536,max_segments:65536,max_retained_segments:65536,max_work:1000000000},booleans:DocumentBooleanLimits{tolerance:0.05,epsilon:1e-8,max_depth:32,max_references:32768,max_edges:65536,max_parameters:262144,max_atomic_edges:65536,max_segments:65536,max_retained_segments:262144,max_work:1000000000}}}}
#[derive(Clone,Debug)]
pub struct DocumentVectorProgress{pub phase:&'static str,pub preparation:DocumentSceneProgress,pub tracing:Option<DocumentTraceProgress>,pub resolution:Option<DocumentBooleanProgress>,pub decoration:Option<DocumentDecorationProgress>,pub work:u64,pub done:bool}
impl Default for DocumentVectorProgress{fn default()->Self{Self{phase:"preparing",preparation:DocumentSceneProgress{phase:"assets",layers:0,assets:0,segments:0,references:0,source_bytes:0,work:0,done:false},tracing:None,resolution:None,decoration:None,work:0,done:false}}}
fn vector_slot<T>(values:&mut Vec<T>,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DocumentSceneError>{let needed=values.len().checked_add(1).ok_or_else(||DocumentSceneError::literal("Vector retained frontier overflow"))?;if values.capacity()<needed{let target=needed.checked_next_power_of_two().ok_or_else(||DocumentSceneError::literal("Vector retained capacity overflow"))?;if !work.reserve_vec(values,target,effect.actual()).map_err(DocumentSceneError::literal)?{return Ok(false);}}work.vec_slot(values).map_err(DocumentSceneError::literal)}
enum DocumentVectorSource<'a>{Borrowed(&'a DrawingSnapshot),SnapshotRead(store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>)}
impl DocumentVectorSource<'_>{fn document(&self)->&DrawingSnapshot{match self{Self::Borrowed(document)=>document,Self::SnapshotRead(read)=>read.get()}}}
#[derive(semio_framework_value::RetireOwned)]
enum VectorChildRetirement{Preparation(DocumentSceneRetirement),Trace(DocumentTraceRetirement),Text(DocumentTextRetirement),Boolean(DocumentBooleanRetirement),Decoration(DocumentDecorationRetirement)}
/// 🎯️ A strictly ascending subset of at most 1024 roots held inline.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SceneRootMask([u64;16]);
impl SceneRootMask{
 /// 🎯️ Admits only strictly ascending root indices below 1024.
 pub fn new(roots:&[usize])->Option<Self>{let mut bits=[0u64;16];let mut previous=None;for &root in roots{if root>=1024||previous.is_some_and(|p|p>=root){return None;}bits[root/64]|=1<<(root%64);previous=Some(root);}Some(Self(bits))}
 fn count(&self)->usize{self.0.iter().map(|word|word.count_ones() as usize).sum()}
 fn nth(&self,index:usize)->Option<usize>{let mut left=index;for(at,word)in self.0.iter().enumerate(){let ones=word.count_ones() as usize;if left<ones{let mut bits=*word;for _ in 0..left{bits&=bits-1;}return Some(at*64+bits.trailing_zeros() as usize);}left-=ones;}None}
}
/// 🧩️ A subset of the roots of one snapshot without assets; node source paths keep the root index of the complete document.
struct SceneRootSubset<'a>{document:&'a DrawingSnapshot,mask:&'a SceneRootMask}
impl DrawingSceneSource for SceneRootSubset<'_>{
 fn root_count(&self)->usize{self.mask.count()}
 fn root(&self,index:usize)->Option<&DrawingLayerNode>{self.document.layers.get(self.mask.nth(index)?)}
 fn asset_count(&self)->usize{0}
 fn asset_at(&self,_index:usize)->Option<(&dyn Utf8Text,&semio_s_artifact_draw_drawing_model::DrawingImageAsset)>{None}
 fn asset(&self,_key:&str)->Option<&semio_s_artifact_draw_drawing_model::DrawingImageAsset>{None}
 fn root_origin(&self,index:usize)->usize{self.mask.nth(index).unwrap_or(index)}
}
/// 🎬️ Resolves one stable source while retaining text and authored paint metadata.
pub struct DocumentVectorJob<'a>{
 pub source:Option<DocumentVectorSource<'a>>,pub preparation:Option<DocumentSceneCursor>,pub traces:Option<DocumentTraceJob>,texts:Option<DocumentTextJob>,pub algorithms:Option<DocumentBooleanJob>,decorations:Option<DocumentDecorationJob>,progress:DocumentVectorProgress,
 pub output:Option<DocumentScenePlan>,failure:Option<DocumentSceneError>,cancelled:bool,limits:DocumentAlgorithmLimits,scene_limits:DocumentSceneLimits,raster_only:bool,roots:Option<SceneRootMask>,pub closing:Option<VectorChildRetirement>,discard:Option<ScenePlanCloseJob>,handoff:Option<DocumentScenePlan>,retired_children:Vec<VectorChildRetirement>,retired_plans:Vec<ScenePlanCloseJob>,pending:RetirementDemand,last_turn_work:u64,last_turn_semantic_work:u64,step_semantic:bool,step_cpu:bool,
}
impl<'a> DocumentVectorJob<'a>{
 pub fn new(document:&'a DrawingSnapshot,limits:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits)->Result<Self,DocumentSceneError>{Self::from_source(DocumentVectorSource::Borrowed(document),limits,algorithms)}
 fn from_source(source:DocumentVectorSource<'a>,limits:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits)->Result<Self,DocumentSceneError>{let mut job=Self::from_scene_source(source.document(),limits,algorithms)?;job.source=Some(source);Ok(job)}
 /// 👁️ Stores only preparation positions while the caller retains real root and asset custody.
 pub fn from_scene_source(document:&impl DrawingSceneSource,limits:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits)->Result<Self,DocumentSceneError>{
  if !(1..=1000000000).contains(&algorithms.max_work){return Err(invalid("Invalid document vector work limit"));}
  let preparation=DocumentSceneCursor::new(document,limits)?;
  DocumentBooleanJob::validate_limits(algorithms.booleans)?;DocumentTraceJob::validate_limits(algorithms.trace)?;
  Ok(Self{preparation:Some(preparation),source:None,traces:None,texts:None,algorithms:None,decorations:None,progress:DocumentVectorProgress::default(),output:None,failure:None,cancelled:false,limits:algorithms,scene_limits:limits,raster_only:false,roots:None,closing:None,discard:None,handoff:None,retired_children:Vec::new(),retired_plans:Vec::new(),pending:RetirementDemand{depth:1,..Default::default()},last_turn_work:0,last_turn_semantic_work:0,step_semantic:false,step_cpu:false})
 }
 /// 🔐️ Owns the genuine immutable store read while preparation retains only source positions.
 pub fn from_snapshot_read(read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,limits:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits)->DocumentVectorJob<'static>{
  Self::from_snapshot_read_mode(read,limits,algorithms,None)
 }
 /// 🖼️ Reads and prepares only the raster catalogue for an exact mounted baseline.
 pub fn from_raster_snapshot_read(read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,limits:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits,traced:bool,baseline_pictures:PicturePixels)->DocumentVectorJob<'static>{
  Self::from_snapshot_read_mode(read,limits,algorithms,Some((traced,baseline_pictures)))
 }
 fn from_snapshot_read_mode(read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,limits:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits,raster_policy:Option<(bool,PicturePixels)>)->DocumentVectorJob<'static>{
  let mut job=DocumentVectorJob{preparation:None,source:Some(DocumentVectorSource::SnapshotRead(read)),traces:None,texts:None,algorithms:None,decorations:None,progress:DocumentVectorProgress::default(),output:None,failure:None,cancelled:false,limits:algorithms,scene_limits:limits,raster_only:raster_policy.is_some(),roots:None,closing:None,discard:None,handoff:None,retired_children:Vec::new(),retired_plans:Vec::new(),pending:RetirementDemand{depth:1,..Default::default()},last_turn_work:0,last_turn_semantic_work:0,step_semantic:false,step_cpu:false};
  let admitted=(||->Result<(),DocumentSceneError>{
   if !(1..=1000000000).contains(&algorithms.max_work){return Err(invalid("Invalid document vector work limit"));}
   let document=job.source.as_ref().unwrap().document();
   let cursor=match raster_policy{
    Some((traced,baseline_pictures))=>DocumentSceneCursor::new_rasters(document,limits,traced,baseline_pictures)?,
    None=>{
     DocumentBooleanJob::validate_limits(algorithms.booleans)?;DocumentTraceJob::validate_limits(algorithms.trace)?;
     DocumentSceneCursor::new(document,limits)?
    }
   };
   job.preparation=Some(cursor);Ok(())
  })();job.failure=admitted.err();job
 }
 /// 🛂️ Checks the captured generation and revision against the store's current event authority.
 pub fn snapshot_authority_matches(&self,generation:u64,revision:[u8;32])->bool{match &self.source{Some(DocumentVectorSource::SnapshotRead(read))=>read.commit_authority_matches(generation,revision),_=>false}}
 fn step(&mut self,document:&impl DrawingSceneSource,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>,refinement:Option<RasterRefinementBudget<'_>>)->Result<(),DocumentSceneError>{
  if self.closing.is_some(){if !vector_slot(&mut self.retired_children,work,effect)?{return Ok(());}work.vec_push(&mut self.retired_children,self.closing.take().ok_or_else(DocumentSceneError::held)?).map_err(|_|DocumentSceneError::literal("Vector child archive authority lost"))?;self.step_cpu=true;return Ok(());}
  if self.discard.is_some(){if !vector_slot(&mut self.retired_plans,work,effect)?{return Ok(());}work.vec_push(&mut self.retired_plans,self.discard.take().ok_or_else(DocumentSceneError::held)?).map_err(|_|DocumentSceneError::literal("Vector plan archive authority lost"))?;self.step_cpu=true;return Ok(());}
  if self.handoff.is_some(){if !work.can_step(){return Ok(());}let plan=self.handoff.take().ok_or_else(DocumentSceneError::held)?;match self.progress.phase{"preparing"=>{self.traces=Some(DocumentTraceJob::new(DocumentTraceInput{plan,limits:self.limits.trace}));self.progress.phase="tracing";},"tracing"=>{self.texts=Some(DocumentTextJob::new(plan,self.limits.max_work));self.progress.phase="text";},"text"=>{self.algorithms=Some(DocumentBooleanJob::new(DocumentBooleanInput{plan,limits:self.limits.booleans}));self.progress.phase="algorithms";},"algorithms" if needs_decoration(&plan)=>{self.decorations=Some(DocumentDecorationJob::new(plan));self.progress.phase="decorating";},_=>{self.output=Some(plan);self.progress.phase="complete";self.progress.done=true;}}self.step_cpu=true;return Ok(());}
  match self.progress.phase{
   "preparing"=>{if self.progress.preparation.done{let(close,plan)=self.preparation.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.closing=Some(VectorChildRetirement::Preparation(close));if self.raster_only{
    self.output=plan;
    if self.output.as_ref().is_none_or(|output|!output.nodes.is_empty()){return Err(invalid("Raster preparation produced invalid scene geometry"));}self.progress.phase="complete";self.progress.done=true;
   }else{self.handoff=plan;}self.step_cpu=true;return Ok(());}let child=self.preparation.as_mut().ok_or_else(DocumentSceneError::held)?;let result=child.advance_refining(document,1,work,effect,refinement);self.last_turn_work+=child.last_turn_work();self.last_turn_semantic_work+=child.last_turn_semantic_work();self.progress.preparation=result?;}
   "tracing"=>{if self.traces.as_ref().ok_or_else(DocumentSceneError::held)?.result().is_ok(){let(close,input,plan)=self.traces.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.closing=Some(VectorChildRetirement::Trace(close));self.discard=Some(ScenePlanCloseJob::new(input));self.handoff=plan;self.step_cpu=true;return Ok(());}let child=self.traces.as_mut().ok_or_else(DocumentSceneError::held)?;let result=child.advance(1,work,effect);self.last_turn_work+=child.last_turn_work();self.last_turn_semantic_work+=child.last_turn_semantic_work();self.progress.tracing=Some(result?);}
   "text"=>{if self.texts.as_ref().ok_or_else(DocumentSceneError::held)?.result().is_ok(){let(close,plan)=self.texts.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.closing=Some(VectorChildRetirement::Text(close));self.handoff=plan;self.step_cpu=true;return Ok(());}let child=self.texts.as_mut().ok_or_else(DocumentSceneError::held)?;let result=child.advance(1,work,effect);self.last_turn_work+=child.last_turn_work();self.last_turn_semantic_work+=child.last_turn_semantic_work();result?;}
   "algorithms"=>{if self.algorithms.as_ref().ok_or_else(DocumentSceneError::held)?.result().is_ok(){let(close,input,plan)=self.algorithms.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.closing=Some(VectorChildRetirement::Boolean(close));self.discard=Some(ScenePlanCloseJob::new(input));self.handoff=plan;self.step_cpu=true;return Ok(());}let child=self.algorithms.as_mut().ok_or_else(DocumentSceneError::held)?;let result=child.advance(1,work,effect);self.last_turn_work+=child.last_turn_work();self.last_turn_semantic_work+=child.last_turn_semantic_work();self.progress.resolution=Some(result?);}
   "decorating"=>{if self.decorations.as_ref().ok_or_else(DocumentSceneError::held)?.result().is_ok(){let(close,plan)=self.decorations.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.closing=Some(VectorChildRetirement::Decoration(close));self.handoff=plan;self.step_cpu=true;return Ok(());}let child=self.decorations.as_mut().ok_or_else(DocumentSceneError::held)?;let result=child.advance(1,work,effect);self.last_turn_work+=child.last_turn_work();self.last_turn_semantic_work+=child.last_turn_semantic_work();self.progress.decoration=Some(result?);}
   _=>{}
  }Ok(())
 }
 /// 🔬️ Confirms that this producer owns only raster preparation or its asset-only result.
 pub fn is_raster_only(&self)->bool{
  self.raster_only&&matches!(self.progress.phase,"preparing"|"complete")
   &&self.preparation.as_ref().is_none_or(|cursor|cursor.raster_only&&cursor.frame_count==0&&cursor.node.is_none()&&cursor.plan.nodes.is_empty()&&cursor.graph_len==0)
   &&self.output.as_ref().is_none_or(|plan|plan.nodes.is_empty())
   &&self.handoff.is_none()&&self.traces.is_none()&&self.texts.is_none()&&self.algorithms.is_none()&&self.decorations.is_none()
 }
 pub fn failure_pending(&self)->bool{self.failure.is_some()||self.preparation.as_ref().is_some_and(DocumentSceneCursor::failure_pending)||self.traces.as_ref().is_some_and(DocumentTraceJob::failure_pending)||self.texts.as_ref().is_some_and(DocumentTextJob::failure_pending)||self.algorithms.as_ref().is_some_and(DocumentBooleanJob::failure_pending)||self.decorations.as_ref().is_some_and(DocumentDecorationJob::failure_pending)}
 pub fn settlement_pending(&self)->bool{if self.progress.done||self.closing.is_some()||self.discard.is_some(){return true;}if self.handoff.is_some(){return true;}match self.progress.phase{"preparing"=>self.preparation.as_ref().is_some_and(DocumentSceneCursor::settlement_pending),"tracing"=>self.traces.as_ref().is_some_and(DocumentTraceJob::settlement_pending),"text"=>self.texts.as_ref().is_some_and(DocumentTextJob::settlement_pending),"algorithms"=>self.algorithms.as_ref().is_some_and(DocumentBooleanJob::settlement_pending),"decorating"=>self.decorations.as_ref().is_some_and(DocumentDecorationJob::settlement_pending),_=>false}}
 pub fn next_work_demand(&self)->RetirementDemand{self.pending}
 pub fn last_turn_work(&self)->u64{self.last_turn_work}
 pub fn last_turn_semantic_work(&self)->u64{self.last_turn_semantic_work}
 pub fn advance_scene_source(&mut self,document:&impl DrawingSceneSource,budget:usize,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<DocumentVectorProgress,DocumentSceneError>{
  self.advance_scene_source_refining(document,budget,work,effect,None)
 }
 fn advance_scene_source_refining(&mut self,document:&impl DrawingSceneSource,budget:usize,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>,refinement:Option<RasterRefinementBudget<'_>>)->Result<DocumentVectorProgress,DocumentSceneError>{
  self.last_turn_work=0;self.last_turn_semantic_work=0;if budget==0||budget as u128>9_007_199_254_740_991{return Err(DocumentSceneError::literal("Invalid document work grant"));}if self.cancelled{return Err(DocumentSceneError::Cancelled);}if let Some(error)=&self.failure{return Err(error.clone());}
  for _ in 0..budget{
   if self.progress.done||effect.actual().is_some(){break;}let d=self.pending;
   if !work.admits_absolute(d){work.require_absolute(d);break;}
   if self.progress.work>=self.limits.max_work&&!self.failure_pending()&&!self.settlement_pending(){let error=DocumentSceneError::literal("Document vector work limit exceeded");self.failure=Some(error.clone());return Err(error);}
   let settling=self.failure_pending();let before=work.receipt();let before_cpu=self.last_turn_work;let before_semantic=self.last_turn_semantic_work;self.step_semantic=false;self.step_cpu=false;let entered=work.enter();
   if entered.is_none(){self.pending=work.next_demand();break;}
   let result=self.step(document,work,effect,refinement);let child_cpu=self.last_turn_work-before_cpu;let child_semantic=self.last_turn_semantic_work-before_semantic;let actual=child_cpu>0||work.receipt()!=before||self.step_cpu||result.is_err();
   if actual{work.note_source(entered==Some(true));if child_cpu==0{self.last_turn_work+=1;}}if !settling&&child_semantic==0&&(self.step_semantic||result.is_err()){self.last_turn_semantic_work+=1;}if !settling{self.progress.work+=self.last_turn_semantic_work-before_semantic;}work.exit();
   self.pending=work.next_demand();if let Err(error)=result{self.failure=Some(error.clone());return Err(error);}
   if work.blocked()||!actual{break;}
  }Ok(self.progress.clone())
 }
 pub fn advance(&mut self,budget:usize,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<DocumentVectorProgress,DocumentSceneError>{
  self.advance_refining(budget,work,effect,None)
 }
 fn advance_refining(&mut self,budget:usize,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>,refinement:Option<RasterRefinementBudget<'_>>)->Result<DocumentVectorProgress,DocumentSceneError>{
  let source=self.source.take().ok_or_else(||DocumentSceneError::literal("Borrowed scene producer requires its real source each turn"))?;
  let roots=self.roots;
  let result=match &roots{
   Some(mask)=>self.advance_scene_source_refining(&SceneRootSubset{document:source.document(),mask},budget,work,effect,refinement),
   None=>self.advance_scene_source_refining(source.document(),budget,work,effect,refinement),
  };
  self.source=Some(source);result
 }
 /// 👁️ The immutable snapshot this job reads.
 pub fn document(&self)->Option<&DrawingSnapshot>{self.source.as_ref().map(DocumentVectorSource::document)}
 /// 🎯️ Restricts a job that has not started to the given strictly ascending roots of its snapshot: only their subtrees are prepared, no assets are copied and node source paths keep the real root index.
 pub fn restrict(&mut self,roots:&[usize])->Result<(),DocumentSceneError>{
  if self.raster_only{return Err(invalid("Raster preparation has no authored roots"));}
  let mask=SceneRootMask::new(roots).ok_or_else(||invalid("Invalid scene root subset"))?;
  let document=self.source.as_ref().ok_or_else(DocumentSceneError::held)?.document();
  if self.progress.work!=0||self.preparation.is_none()||roots.last().is_some_and(|last|*last>=document.root_count()){return Err(invalid("Invalid scene root subset"));}
  self.preparation=Some(DocumentSceneCursor::new(&SceneRootSubset{document,mask:&mask},self.scene_limits)?);self.roots=Some(mask);Ok(())
 }
 pub fn advance_original(&mut self,cx:&mut StepContext<'_>)->Result<DocumentVectorProgress,OriginalWorkFailure<DocumentSceneError>>{
  self.advance_original_refining(cx,None)
 }
 /// 📏️ Charges only new raster pixels against a mounted job's unchanged baseline byte allowance.
 pub fn advance_original_refining(&mut self,cx:&mut StepContext<'_>,refinement:Option<RasterRefinementBudget<'_>>)->Result<DocumentVectorProgress,OriginalWorkFailure<DocumentSceneError>>{
  self.last_turn_work=0;self.last_turn_semantic_work=0;
  let idle=self.progress.clone();
  let turn=advance_original_scene(cx, idle, |work, effect| {
   let result = self.advance_refining(1,work,effect,refinement);
   SceneUnit::new(result, self.last_turn_work, self.last_turn_semantic_work, |progress| progress.done)
  });
  turn.settle(&mut self.last_turn_work,&mut self.last_turn_semantic_work)
 }
 /// 🧹️ Retain actual source authority while all child and intermediate plan owners drain.
 pub fn into_retirement(mut self)->(DocumentVectorRetirement<'a>,Option<DocumentScenePlan>){
  let output=if self.progress.done&&!self.cancelled&&self.failure.is_none(){self.output.take()}else{None};
  let owners=DocumentVectorOwners{children:self.retired_children,plans:self.retired_plans,preparation:self.preparation,traces:self.traces,texts:self.texts,algorithms:self.algorithms,decorations:self.decorations,closing:self.closing,discard:self.discard,handoff:self.handoff,output:self.output,failure:self.failure};
  (DocumentVectorRetirement{source:self.source.take(),owner:ControlledRetirement::retain(owners)},output)
 }
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn result(&mut self)->Result<DocumentScenePlan,DocumentSceneError>{if self.cancelled{return Err(DocumentSceneError::Cancelled);}if let Some(e)=&self.failure{return Err(e.clone());}if !self.progress.done{return Err(DocumentSceneError::Incomplete);}self.output.take().ok_or(DocumentSceneError::Incomplete)}
}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct DocumentVectorOwners{children:Vec<VectorChildRetirement>,plans:Vec<ScenePlanCloseJob>,preparation:Option<DocumentSceneCursor>,traces:Option<DocumentTraceJob>,texts:Option<DocumentTextJob>,algorithms:Option<DocumentBooleanJob>,decorations:Option<DocumentDecorationJob>,closing:Option<VectorChildRetirement>,discard:Option<ScenePlanCloseJob>,handoff:Option<DocumentScenePlan>,output:Option<DocumentScenePlan>,failure:Option<DocumentSceneError>}
/// 🔐️ Actual private byte ownership closes before the exact source read returns to its registry; only the mounted scene cleanup may return it earlier through `release_snapshot_read`, because the private owners are lifetime-free and never dereference the source while they drain.
pub struct DocumentVectorRetirement<'a>{pub source:Option<DocumentVectorSource<'a>>,owner:ControlledRetirement<DocumentVectorOwners>}
impl DocumentVectorRetirement<'_>{
 pub fn private_is_empty(&self)->bool{self.owner.terminal_is_empty()}
 pub fn terminal_is_empty(&self)->bool{self.private_is_empty()&&self.source.is_none()}
 pub fn snapshot_authority_matches(&self,generation:u64,revision:[u8;32])->bool{match &self.source{Some(DocumentVectorSource::SnapshotRead(read))=>read.commit_authority_matches(generation,revision),_=>false}}
 pub fn take_snapshot_read(&mut self)->Option<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>{if !self.private_is_empty(){return None;}self.release_snapshot_read()}
 pub fn source_pending(&self)->bool{matches!(self.source,Some(DocumentVectorSource::SnapshotRead(_)))}
 /// 🕊️ Hands the exact source read back while private owners still drain: they own only lifetime-free data and take no document, so the lease must not wait for their size.
 pub fn release_snapshot_read(&mut self)->Option<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>{match self.source.take(){Some(DocumentVectorSource::SnapshotRead(read))=>Some(read),other=>{self.source=other;None}}}
 pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
  if !self.private_is_empty() {
   let poll = self.owner.step(body, effect);
   return close_progress(poll, self.terminal_is_empty());
  }
  let grant = effect.grant();
  let before = effect.performed_work();
  let mut progress = Default::default();
  let result = (|| {
   if grant.maximum_items > 0 && grant.maximum_depth > 0 && matches!(self.source, Some(DocumentVectorSource::Borrowed(_))) {
    if !effect.performed(1)? {
     return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Drawing borrowed source retirement exceeded original work"));
    }
    self.source = None;
    progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, ..Default::default() };
   }
   Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
  })();
  RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.map_err(Into::into), work: effect.performed_work() - before })
 }
 pub fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.private_is_empty(){Ok(RetirementDemand{depth:usize::from(self.source.is_some()),..Default::default()})}else{self.owner.next_demand(body)}
 }
 pub fn next_copy_byte_demand(&self)->Result<usize,ValueError>{self.owner.next_copy_byte_demand()}
 pub fn next_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{self.owner.next_capacity_byte_demand(body)}
 pub fn next_release_byte_demand(&self)->Result<usize,ValueError>{self.owner.next_release_byte_demand()}
 pub fn next_depth_demand(&self)->Result<usize,ValueError>{if self.private_is_empty(){Ok(usize::from(self.source.is_some()))}else{self.owner.next_depth_demand()}}

}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
#[doc(hidden)]
pub struct BorrowedVectorOwners{preparation:Option<DocumentSceneCursor>,traces:Option<DocumentTraceJob>,texts:Option<DocumentTextJob>,algorithms:Option<DocumentBooleanJob>,decorations:Option<DocumentDecorationJob>,output:Option<DocumentScenePlan>,failure:Option<DocumentSceneError>,closing:Option<VectorChildRetirement>,discard:Option<ScenePlanCloseJob>,handoff:Option<DocumentScenePlan>,retired_children:Vec<VectorChildRetirement>,retired_plans:Vec<ScenePlanCloseJob>}
/// 👁️ Actual scene parts are borrowed per turn while every private producer owner stays typed.
pub struct DocumentVectorPreparationJob{job:DocumentVectorJob<'static>}
impl DocumentVectorPreparationJob{
 pub fn new(source:&impl DrawingSceneSource,limits:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits)->Result<Self,DocumentSceneError>{Ok(Self{job:DocumentVectorJob::from_scene_source(source,limits,algorithms)?})}
 pub fn advance(&mut self,source:&impl DrawingSceneSource,grant:usize,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<DocumentVectorProgress,DocumentSceneError>{self.job.advance_scene_source(source,grant,work,effect)}
 pub fn next_work_demand(&self)->RetirementDemand{self.job.next_work_demand()}
 pub fn last_turn_work(&self)->u64{self.job.last_turn_work()}
 pub fn last_turn_semantic_work(&self)->u64{self.job.last_turn_semantic_work()}
 pub fn settlement_pending(&self)->bool{self.job.settlement_pending()}
 pub fn failure_pending(&self)->bool{self.job.failure_pending()}
 pub fn advance_original(&mut self,source:&impl DrawingSceneSource,cx:&mut StepContext<'_>)->Result<DocumentVectorProgress,OriginalWorkFailure<DocumentSceneError>>{
  self.job.last_turn_work=0;self.job.last_turn_semantic_work=0;
  let idle=self.job.progress.clone();
  let turn=advance_original_scene(cx, idle, |work, effect| {
   let result = self.advance(source,1,work, effect);
   SceneUnit::new(result, self.job.last_turn_work, self.job.last_turn_semantic_work, |progress| progress.done)
  });
  turn.settle(&mut self.job.last_turn_work,&mut self.job.last_turn_semantic_work)
 }
 pub fn cancel(&mut self){self.job.cancel();}
 pub fn result(&mut self)->Result<DocumentScenePlan,DocumentSceneError>{self.job.result()}
 pub fn into_retirement(mut self)->(DocumentVectorPreparationRetirement,Option<DocumentScenePlan>){let output=if self.job.progress.done&&!self.job.cancelled&&self.job.failure.is_none(){self.job.output.take()}else{None};self.cancel();(DocumentVectorPreparationRetirement::new(self),output)}
}
impl RetireOwned for DocumentVectorPreparationJob{
 type RetirementCursor=<BorrowedVectorOwners as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{let job=self.job;assert!(job.source.is_none(),"borrowed preparation cannot own a fabricated snapshot source");BorrowedVectorOwners{preparation:job.preparation,traces:job.traces,texts:job.texts,algorithms:job.algorithms,decorations:job.decorations,output:job.output,failure:job.failure,closing:job.closing,discard:job.discard,handoff:job.handoff,retired_children:job.retired_children,retired_plans:job.retired_plans}.retirement_seed()}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{BorrowedVectorOwners::controlled_retirement_supported()}
}
semio_framework_2d::physical_work_retirement!(DocumentVectorPreparationRetirement,DocumentVectorPreparationJob);
/// 📷️ Resolves each raster record after the common document vector producer completes.
/// ✂️ Restricts a raster to selected layers: the viewport follows their painted extent once the scene is resolved.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterSelection{pub ids:Vec<String>,pub width:Option<u32>,pub height:Option<u32>,pub scale:f64}
impl RasterSelection{
 /// 📐️ Pixel size and pixels per unit of one extent, or `None` past the raster bounds.
 pub fn extent(world:[f64;2],width:Option<u32>,height:Option<u32>,scale:f64)->Option<(u32,u32,f64,f64)>{
  if !world.into_iter().all(|n|n.is_finite()&&n>0.0&&n<=1e9){return None;}
  let width=width.unwrap_or((world[0]*scale).ceil()as u32);let height=height.unwrap_or((world[1]*scale).ceil()as u32);
  if !(1..=16384).contains(&width)||!(1..=16384).contains(&height)||u64::from(width)*u64::from(height)>67108864{return None;}
  Some((width,height,f64::from(width)/world[0],f64::from(height)/world[1]))
 }
}
pub struct DocumentRasterJob<'a>{
 selection:Option<RasterSelection>,
 vector:Option<DocumentVectorJob<'a>>,prepared:DocumentVectorProgress,source:VecDeque<DocumentSceneNode>,assets:Vec<RasterSceneAsset>,nodes:Vec<RasterSceneNode>,retired_nodes:Vec<DocumentSceneNode>,retired_paths:Vec<Vec<u16>>,retired_texts:Vec<String>,at:usize,work:u64,phase:&'static str,
 raster:Option<crate::raster::RasterSceneJob>,rendered:Option<crate::raster::RasterSceneProgress>,output:Option<semio_framework_pixels::RasterImage>,failure:Option<DocumentSceneError>,cancelled:bool,viewport:DocumentSceneViewport,max_work:u64,
 vector_retirement:Option<DocumentVectorRetirement<'a>>,raster_retirement:Option<crate::raster::RasterSceneRetirement>,handoff:Option<DocumentScenePlan>,
 pixel_scale:[f64;2],pending:RetirementDemand,last_turn_work:u64,last_turn_semantic_work:u64,step_semantic:bool,step_cpu:bool,
}
impl<'a> DocumentRasterJob<'a>{
 pub fn new(document:&'a DrawingSnapshot,limits:DocumentSceneLimits,viewport:DocumentSceneViewport,resolution_limits:DocumentAlgorithmLimits)->Result<Self,DocumentSceneError>{
  Self::from_vector(DocumentVectorJob::new(document,limits,resolution_limits)?,viewport,resolution_limits.max_work)
 }
 fn from_vector(vector:DocumentVectorJob<'a>,viewport:DocumentSceneViewport,max_work:u64)->Result<Self,DocumentSceneError>{
  crate::raster::validate_scene_input(&viewport.input(Vec::new(),Vec::new())).map_err(DocumentSceneError::from)?;
  Ok(Self{selection:None,vector:Some(vector),prepared:DocumentVectorProgress::default(),source:VecDeque::new(),assets:Vec::new(),nodes:Vec::new(),retired_nodes:Vec::new(),retired_paths:Vec::new(),retired_texts:Vec::new(),at:0,work:0,phase:"preparing",raster:None,rendered:None,output:None,failure:None,cancelled:false,viewport,max_work,vector_retirement:None,raster_retirement:None,handoff:None,pixel_scale:[1.0;2],pending:RetirementDemand{depth:1,..Default::default()},last_turn_work:0,last_turn_semantic_work:0,step_semantic:false,step_cpu:false})
 }
 /// 🔐️ Retains the actual immutable store read through every raster and output handoff.
 pub fn from_snapshot_read(read:store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,limits:DocumentSceneLimits,viewport:DocumentSceneViewport,algorithms:DocumentAlgorithmLimits)->DocumentRasterJob<'static>{
  let failure=crate::raster::validate_scene_input(&viewport.input(Vec::new(),Vec::new())).err().map(DocumentSceneError::from);
  DocumentRasterJob{selection:None,vector:Some(DocumentVectorJob::from_snapshot_read(read,limits,algorithms)),prepared:DocumentVectorProgress::default(),source:VecDeque::new(),assets:Vec::new(),nodes:Vec::new(),retired_nodes:Vec::new(),retired_paths:Vec::new(),retired_texts:Vec::new(),at:0,work:0,phase:"preparing",raster:None,rendered:None,output:None,failure,cancelled:false,viewport,max_work:algorithms.max_work,vector_retirement:None,raster_retirement:None,handoff:None,pixel_scale:[1.0;2],pending:RetirementDemand{depth:1,..Default::default()},last_turn_work:0,last_turn_semantic_work:0,step_semantic:false,step_cpu:false}
 }
 /// ✂️ Rasterizes only the selection; admitted before the first turn.
 pub fn set_selection(&mut self,selection:RasterSelection){if self.work==0{self.selection=Some(selection);}}
 /// 🔍️ Maps the immutable artboard extent to the exact requested pixel extent.
 pub fn set_pixel_scale(&mut self,x:f64,y:f64)->Result<(),DocumentSceneError>{if self.work!=0||![x,y].into_iter().all(|n|n.is_finite()&&n>0.0){return Err(invalid("Invalid document pixel scale"));}self.pixel_scale=[x,y];Ok(())}
 fn step(&mut self,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<(),DocumentSceneError>{
  if self.vector_retirement.is_some(){if self.handoff.is_some(){if !work.can_step(){return Ok(());}let mut plan=self.handoff.take().ok_or_else(DocumentSceneError::held)?;if let Some(selection)=&self.selection{let extent=crate::view::isolate(&mut plan,&selection.ids)?.ok_or_else(||DocumentSceneError::literal("drawing.export.nothing-visible"))?;let(width,height,x,y)=RasterSelection::extent([(extent[2]-extent[0]).max(1.0),(extent[3]-extent[1]).max(1.0)],selection.width,selection.height,selection.scale).ok_or_else(||DocumentSceneError::literal("drawing.export.png-size"))?;self.viewport.width=width;self.viewport.height=height;self.viewport.origin=[extent[0]*x,extent[1]*y];self.pixel_scale=[x,y];}self.source=plan.nodes.into();self.assets=plan.assets;self.step_cpu=true;return Ok(());}}
  
  if self.vector.is_some(){if self.prepared.done{let(close,plan)=self.vector.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.vector_retirement=Some(close);self.handoff=plan;self.phase="resolving";self.step_cpu=true;return Ok(());}let vector=self.vector.as_mut().ok_or_else(DocumentSceneError::held)?;let result=vector.advance(1,work,effect);self.last_turn_work+=vector.last_turn_work();self.last_turn_semantic_work+=vector.last_turn_semantic_work();self.prepared=result?;if !self.prepared.done{self.phase=self.prepared.phase;}return Ok(());}
  match self.phase{
   "resolving"=>{
    if let Some(n)=self.source.front(){
     let hidden=!n.visible||matches!(&n.content,DocumentSceneContent::Group{..});let glyph=matches!(&n.content,DocumentSceneContent::Glyphs{..});
     if hidden{if !vector_slot(&mut self.retired_nodes,work,effect)?{return Ok(());}}
     else{
      if !matches!(&n.content,DocumentSceneContent::Path{..}|DocumentSceneContent::Glyphs{..}|DocumentSceneContent::Image{..}){return Err(DocumentSceneError::literal("Unresolved scene layer"));}
      if !vector_slot(&mut self.retired_paths,work,effect)?{return Ok(());}
      if glyph{if !vector_slot(&mut self.retired_texts,work,effect)?{return Ok(());}}
      if !vector_slot(&mut self.nodes,work,effect)?{return Ok(());}
     }
     let n=self.source.pop_front().ok_or_else(DocumentSceneError::held)?;self.at+=1;
     if hidden{work.vec_push(&mut self.retired_nodes,n).map_err(|_|DocumentSceneError::literal("Raster hidden source authority lost"))?;self.step_semantic=true;self.step_cpu=true;return Ok(());}
     let content=match n.content{DocumentSceneContent::Path{segments,fill_rule,fill,stroke}=>RasterSceneContent::Path{segments,fill_rule,fill,stroke},DocumentSceneContent::Glyphs{content,segments,fill_rule,fill,stroke,..}=>{work.vec_push(&mut self.retired_texts,content).map_err(|_|DocumentSceneError::literal("Raster text archive authority lost"))?;RasterSceneContent::Path{segments,fill_rule,fill,stroke}},DocumentSceneContent::Image{asset,width,height,crop}=>RasterSceneContent::Image{asset,width,height,crop},_=>unreachable!()};
     work.vec_push(&mut self.retired_paths,n.source_path).map_err(|_|DocumentSceneError::literal("Raster source address authority lost"))?;let m=n.transform;let[x,y]=self.pixel_scale;let mut groups=n.groups;for group in &mut groups{if let Some(effect)=&mut group.effect{scale_effect(effect,x,y);}}work.vec_push(&mut self.nodes,RasterSceneNode{id:n.id,groups,transform:[m[0]*x,m[1]*y,m[2]*x,m[3]*y,m[4]*x,m[5]*y],opacity:n.opacity,blend_mode:n.blend_mode,visible:n.visible,content}).map_err(|_|DocumentSceneError::literal("Raster node authority lost"))?;self.step_semantic=true;self.step_cpu=true;
    }else{if !work.can_step(){return Ok(());}self.raster=Some(crate::raster::RasterSceneJob::new(self.viewport.input(std::mem::take(&mut self.assets),std::mem::take(&mut self.nodes))));self.phase="raster";self.step_cpu=true;}
   }
   "raster"=>{if self.rendered.as_ref().is_some_and(|progress|progress.done){let(close,image)=self.raster.take().ok_or_else(DocumentSceneError::held)?.into_retirement();self.output=image;self.raster_retirement=Some(close);self.phase="complete";self.step_cpu=true;return Ok(());}let child=self.raster.as_mut().ok_or_else(DocumentSceneError::held)?;let result=child.advance(1,work,effect);self.last_turn_work+=child.last_turn_work();self.last_turn_semantic_work+=child.last_turn_semantic_work();self.rendered=Some(result.map_err(DocumentSceneError::from)?);}
   _=>{}
  }Ok(())
 }
 pub fn failure_pending(&self)->bool{self.failure.is_some()||self.vector.as_ref().is_some_and(DocumentVectorJob::failure_pending)||self.raster.as_ref().is_some_and(crate::raster::RasterSceneJob::failure_pending)}
 pub fn settlement_pending(&self)->bool{self.phase=="complete"||self.handoff.is_some()||self.phase=="resolving"&&self.source.is_empty()||self.vector.as_ref().is_some_and(DocumentVectorJob::settlement_pending)||self.raster.as_ref().is_some_and(crate::raster::RasterSceneJob::settlement_pending)}
 pub fn next_work_demand(&self)->RetirementDemand{self.pending}
 pub fn last_turn_work(&self)->u64{self.last_turn_work}
 pub fn last_turn_semantic_work(&self)->u64{self.last_turn_semantic_work}
 pub fn progress(&self)->DocumentRasterProgress{DocumentRasterProgress{phase:self.phase,preparation:self.prepared.preparation.clone(),tracing:self.prepared.tracing,resolution:self.prepared.resolution,raster:self.rendered.clone(),nodes:self.at,work:self.work,done:self.phase=="complete"}}
 pub fn advance(&mut self,budget:usize,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<DocumentRasterProgress,DocumentSceneError>{
  self.last_turn_work=0;self.last_turn_semantic_work=0;if budget==0||budget as u128>9_007_199_254_740_991{return Err(DocumentSceneError::literal("Invalid document work grant"));}if self.cancelled{return Err(DocumentSceneError::Cancelled);}if let Some(error)=&self.failure{return Err(error.clone());}
  for _ in 0..budget{
   if self.phase=="complete"||effect.actual().is_some(){break;}let d=self.pending;
   if !work.admits_absolute(d){work.require_absolute(d);break;}
   let settling=self.failure_pending();let before=work.receipt();let before_cpu=self.last_turn_work;let before_semantic=self.last_turn_semantic_work;self.step_semantic=false;self.step_cpu=false;let entered=work.enter();if entered.is_none(){self.pending=work.next_demand();break;}
   let exhausted=self.work>=self.max_work&&!settling&&!self.settlement_pending();let result=if exhausted{Err(DocumentSceneError::literal("Document raster work limit exceeded"))}else{self.step(work,effect)};let child_cpu=self.last_turn_work-before_cpu;let child_semantic=self.last_turn_semantic_work-before_semantic;let actual=child_cpu>0||work.receipt()!=before||self.step_cpu||result.is_err();
   if actual{work.note_source(entered==Some(true));if child_cpu==0{self.last_turn_work+=1;}}if !settling&&!exhausted&&child_semantic==0&&(self.step_semantic||result.is_err()){self.last_turn_semantic_work+=1;}if !settling{self.work+=self.last_turn_semantic_work-before_semantic;}work.exit();self.pending=work.next_demand();if let Err(error)=result{self.failure=Some(error.clone());return Err(error);}if work.blocked()||!actual{break;}
  }Ok(self.progress())
 }
 pub fn advance_original(&mut self,cx:&mut StepContext<'_>)->Result<DocumentRasterProgress,OriginalWorkFailure<DocumentSceneError>>{
  self.last_turn_work=0;self.last_turn_semantic_work=0;
  let idle=self.progress();
  let turn=advance_original_scene(cx, idle, |work, effect| {
   let result = self.advance(1,work, effect);
   SceneUnit::new(result, self.last_turn_work, self.last_turn_semantic_work, |progress| progress.done)
  });
  turn.settle(&mut self.last_turn_work,&mut self.last_turn_semantic_work)
 }
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn result(&mut self)->Result<semio_framework_pixels::RasterImage,DocumentSceneError>{if self.cancelled{return Err(DocumentSceneError::Cancelled);}if let Some(e)=&self.failure{return Err(e.clone());}if self.phase!="complete"{return Err(DocumentSceneError::Incomplete);}self.output.take().ok_or(DocumentSceneError::Incomplete)}
 /// 🛂️ Verifies the actual retained source against the current store event authority.
 pub fn snapshot_authority_matches(&self,generation:u64,revision:[u8;32])->bool{if let Some(vector)=&self.vector{return vector.snapshot_authority_matches(generation,revision);}self.vector_retirement.as_ref().is_some_and(|close|close.snapshot_authority_matches(generation,revision))}
 /// 🧹️ Adopts every real child and source lease before relinquishing private raster ownership.
 pub fn into_retirement(mut self)->(DocumentRasterRetirement<'a>,Option<semio_framework_pixels::RasterImage>){
  let output=if self.phase=="complete"&&!self.cancelled&&self.failure.is_none(){self.output.take()}else{None};self.cancelled=true;
  if let Some(vector)=self.vector.take(){let(close,plan)=vector.into_retirement();self.vector_retirement=Some(close);self.handoff=plan;}
  if let Some(raster)=self.raster.take(){let(close,image)=raster.into_retirement();self.raster_retirement=Some(close);if let Some(image)=image{self.output=Some(image);}}
  let owners=DocumentRasterOwners{selection:self.selection,source:self.source,assets:self.assets,nodes:self.nodes,retired_nodes:self.retired_nodes,retired_paths:self.retired_paths,retired_texts:self.retired_texts,raster:self.raster_retirement,handoff:self.handoff,output:self.output,failure:self.failure};
  (DocumentRasterRetirement{vector:self.vector_retirement,owner:ControlledRetirement::retain(owners)},output)
 }
}
/// 🧺️ Source handback follows actual vector, raster and private candidate retirement.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct DocumentRasterOwners{selection:Option<RasterSelection>,source:VecDeque<DocumentSceneNode>,assets:Vec<RasterSceneAsset>,nodes:Vec<RasterSceneNode>,retired_nodes:Vec<DocumentSceneNode>,retired_paths:Vec<Vec<u16>>,retired_texts:Vec<String>,raster:Option<crate::raster::RasterSceneRetirement>,handoff:Option<DocumentScenePlan>,output:Option<semio_framework_pixels::RasterImage>,failure:Option<DocumentSceneError>}
pub struct DocumentRasterRetirement<'a>{vector:Option<DocumentVectorRetirement<'a>>,owner:ControlledRetirement<DocumentRasterOwners>}
impl DocumentRasterRetirement<'_>{
 pub fn terminal_is_empty(&self)->bool{self.owner.terminal_is_empty()&&self.vector.as_ref().is_none_or(DocumentVectorRetirement::terminal_is_empty)}
 pub fn take_snapshot_read(&mut self)->Option<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>{if !self.owner.terminal_is_empty(){return None;}self.vector.as_mut()?.take_snapshot_read()}
 pub fn snapshot_authority_matches(&self,generation:u64,revision:[u8;32])->bool{self.vector.as_ref().is_some_and(|close|close.snapshot_authority_matches(generation,revision))}
 pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
  let poll = if !self.owner.terminal_is_empty() {
   self.owner.step(body, effect)
  } else if let Some(vector) = &mut self.vector {
   vector.close_step(body, effect)
  } else {
   RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 })
  };
  close_progress(poll, self.terminal_is_empty())
 }
 pub fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.owner.terminal_is_empty(){self.owner.next_demand(body)}else{self.vector.as_ref().map_or(Ok(RetirementDemand::default()),|vector|vector.next_demand(body))}
 }
 pub fn next_copy_byte_demand(&self)->Result<usize,ValueError>{if !self.owner.terminal_is_empty(){self.owner.next_copy_byte_demand()}else{self.vector.as_ref().map_or(Ok(0),DocumentVectorRetirement::next_copy_byte_demand)}}
 pub fn next_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{if !self.owner.terminal_is_empty(){self.owner.next_capacity_byte_demand(body)}else{self.vector.as_ref().map_or(Ok(0),|vector|vector.next_capacity_byte_demand(body))}}
 pub fn next_release_byte_demand(&self)->Result<usize,ValueError>{if !self.owner.terminal_is_empty(){self.owner.next_release_byte_demand()}else{self.vector.as_ref().map_or(Ok(0),DocumentVectorRetirement::next_release_byte_demand)}}
 pub fn next_depth_demand(&self)->Result<usize,ValueError>{if !self.owner.terminal_is_empty(){self.owner.next_depth_demand()}else{self.vector.as_ref().map_or(Ok(0),DocumentVectorRetirement::next_depth_demand)}}

}
