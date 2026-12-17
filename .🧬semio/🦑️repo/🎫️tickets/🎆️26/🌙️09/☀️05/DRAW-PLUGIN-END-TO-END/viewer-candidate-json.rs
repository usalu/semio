//! 🧮 Candidate-owned bindings and borrowed JSON writer.
use super::{scene_bindings::{SceneBinding,SceneBindings},scene_json_source::{RasterText,SceneJsonSource,SceneFrame},scene_json_turn::advance_scene_json};
use semio_s_artifact_draw_drawing_scene::{identity::SceneIdentity,preparation::DocumentScenePlan};
use semio_framework_job::{StepContext,OriginalTurnFailure,receive_original_retained_work};
use semio_framework_pack_json::JsonBorrowedWriteCursor;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,ValueRefusalKind,RetainedAllocationEffect,retirement::controlled::ControlledRetirement};
use semio_plugin::{PluginLifecycleFailure,app::{plugin_pay_unit,plugin_settle_poll}};
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"drawing.candidate-json-invalid")}
/// 🪢 Holds all partial owners until completion or controlled cancellation.
pub struct CandidateJson{source:SceneIdentity,build:u64,plan:usize,spare:Option<Vec<SceneBinding>>,binder:Option<SceneBindings>,rows:Option<Vec<SceneBinding>>,cursor:Option<JsonBorrowedWriteCursor>,output:Option<String>,closing:bool,retire_spare:Option<ControlledRetirement<Vec<SceneBinding>>>,retire_binder:Option<ControlledRetirement<SceneBindings>>,retire_rows:Option<ControlledRetirement<Vec<SceneBinding>>>,retire_cursor:Option<ControlledRetirement<JsonBorrowedWriteCursor>>,retire_output:Option<ControlledRetirement<String>>}
impl CandidateJson{
 pub fn new(source:SceneIdentity,build:u64,plan:&DocumentScenePlan)->Self{Self{source,build,plan:std::ptr::from_ref(plan) as usize,spare:Some(Vec::new()),binder:None,rows:None,cursor:None,output:None,closing:false,retire_spare:None,retire_binder:None,retire_rows:None,retire_cursor:None,retire_output:None}}
 fn valid(&self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan)->bool{!self.closing&&self.source.matches(source)&&self.build==build&&build!=0&&self.plan==std::ptr::from_ref(plan) as usize}
 pub fn ready(&self)->bool{!self.closing&&self.output.is_some()}
 pub fn advance(&mut self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan,images:&[RasterText],frame:&SceneFrame,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.valid(source,build,plan){return Err(invalid().into())}if self.ready(){return Ok(true)}if cx.should_yield()||cx.fuel_remaining()==0{return Ok(false)}
  if let Some(spare)=self.spare.as_mut(){
   if spare.capacity()<plan.nodes.len(){let g=cx.retained_grant();let capacity=plan.nodes.len().checked_mul(std::mem::size_of::<SceneBinding>()).ok_or_else(invalid)?;if g.maximum_items==0||g.maximum_depth==0||g.maximum_capacity_bytes<capacity||cx.fuel_remaining()==0{return Ok(false)}let result=spare.try_reserve_exact(plan.nodes.len());let p=RetainedCloneProgress{copied_items:1,retained_capacity_bytes:spare.capacity()*std::mem::size_of::<SceneBinding>(),..Default::default()};cx.consume_retained(p)?;cx.consume_fuel(1);if result.is_err(){return Err(invalid().into())}return Ok(false)}
   let grant=cx.retained_grant();let overhead=std::mem::size_of::<Option<SceneBindings>>()+std::mem::size_of::<Option<Vec<SceneBinding>>>();if grant.maximum_items<2||grant.maximum_depth==0||grant.maximum_copy_bytes<overhead||cx.fuel_remaining()<2{return Ok(false)}
   let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-overhead,..grant};let rows=self.spare.take().ok_or_else(invalid)?;match SceneBindings::admit(source,build,plan,rows,child){Ok((binder,mut p))=>{self.binder=Some(binder);p.copied_items+=1;p.copied_bytes+=overhead;cx.consume_retained(p)?;cx.consume_fuel(2);return Ok(false)},Err(rows)=>{self.spare=Some(rows);return Ok(false)}}
  }
  if self.rows.is_none(){let binder=self.binder.as_mut().ok_or_else(invalid)?;
   if !binder.ready(){let turn=binder.step(source,build,plan,images,cx.retained_grant());receive_original_retained_work(cx,turn)?;return Ok(false)}
   let grant=cx.retained_grant();let overhead=std::mem::size_of::<Option<Vec<SceneBinding>>>();if grant.maximum_items<2||grant.maximum_depth==0||grant.maximum_copy_bytes<overhead||cx.fuel_remaining()<2{return Ok(false)}let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-overhead,..grant};
   let Some((rows,mut p))=binder.take(source,build,plan,images,child)else{return Ok(false)};self.rows=Some(rows);p.copied_items+=1;p.copied_bytes+=overhead;cx.consume_retained(p)?;cx.consume_fuel(2);return Ok(false)
  }
  if self.cursor.is_none(){let grant=cx.retained_grant();let bytes=std::mem::size_of::<Option<JsonBorrowedWriteCursor>>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||cx.fuel_remaining()==0{return Ok(false)}self.cursor=Some(JsonBorrowedWriteCursor::new());cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
  let rows=self.rows.as_deref().ok_or_else(invalid)?;let input=SceneJsonSource{plan,rows,images,frame};advance_scene_json(&input,self.cursor.as_mut().ok_or_else(invalid)?,&mut self.output,cx)?;Ok(self.ready())
 }
 pub fn take(&mut self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan,grant:RetainedCloneGrant)->Option<(String,RetainedCloneProgress)>{let bytes=2*std::mem::size_of::<Option<String>>();if !self.valid(source,build,plan)||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return None}Some((self.output.take()?,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))}
 pub fn cancel(&mut self){self.closing=true}
 pub fn terminal_is_empty(&self)->bool{self.spare.is_none()&&self.binder.is_none()&&self.rows.is_none()&&self.cursor.is_none()&&self.output.is_none()&&self.retire_spare.is_none()&&self.retire_binder.is_none()&&self.retire_rows.is_none()&&self.retire_cursor.is_none()&&self.retire_output.is_none()}
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{macro_rules! quote{($x:expr)=>{if let Some(x)=$x{return if x.terminal_is_empty(){Ok(RetirementDemand{depth:1,..Default::default()})}else{x.next_demand(body)}}}}quote!(&self.retire_spare);quote!(&self.retire_binder);quote!(&self.retire_rows);quote!(&self.retire_cursor);quote!(&self.retire_output);Ok(RetirementDemand{depth:1,..Default::default()})}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,PluginLifecycleFailure>{
  if !self.closing{return Err(invalid().into())}
  macro_rules! close{($owned:ident,$retire:ident)=>{if let Some(x)=self.$retire.as_mut(){if !x.terminal_is_empty(){return plugin_settle_poll(x.step(body,effect))}plugin_pay_unit(effect)?;self.$retire=None;return Ok(RetainedCloneStep::Progress(Default::default()))}if self.$owned.is_some(){plugin_pay_unit(effect)?;self.$retire=Some(ControlledRetirement::retain(self.$owned.take().unwrap()));return Ok(RetainedCloneStep::Progress(Default::default()))}}}
  close!(spare,retire_spare);close!(binder,retire_binder);close!(rows,retire_rows);close!(cursor,retire_cursor);close!(output,retire_output);Ok(RetainedCloneStep::Complete(Default::default()))
 }
}
