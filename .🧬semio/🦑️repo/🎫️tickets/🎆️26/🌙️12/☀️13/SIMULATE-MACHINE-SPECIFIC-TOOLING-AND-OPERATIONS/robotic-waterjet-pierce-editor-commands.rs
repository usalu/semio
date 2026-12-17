/// 💧️ Admits a calibrated stationary pierce of a selected supported steel member.
pub mod add_robotic_waterjet_pierce {
 use super::*;
 use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-robotic-waterjet-pierce")]
 pub struct AddRoboticWaterjetPierce {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub bed_min:[f64;3],pub bed_max:[f64;3],pub catcher_min:[f64;3],pub catcher_max:[f64;3],pub left_support_min:[f64;3],pub left_support_max:[f64;3],pub right_support_min:[f64;3],pub right_support_max:[f64;3],pub water_level:f64,pub caught:bool,pub abrasive_ready:bool,pub breakthrough_observed:bool}
 pub fn handle(p:&AddRoboticWaterjetPierce,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.waterjet-pierce.invalid"),if ctx.labels().is_de(){"Stahlplatte, Auffangbecken, Auflagen und Durchbruch prüfen."}else{"Check steel, catch bed, supports and breakthrough."});
  if ctx.interaction.ids.len()!=1||!p.caught||!p.abrasive_ready||!p.breakthrough_observed{return Err(invalid())}
  crate::world::validate_position("addRoboticWaterjetPierce",p.position)?;let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::RoboticWaterjetPierce{..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);
  let ProcessMeasure::RoboticWaterjetPierce{axis,bed_min,bed_max,catcher_min,catcher_max,left_support_min,left_support_max,right_support_min,right_support_max,water_level,caught,abrasive_ready,breakthrough_observed,..}=&mut measure else{return Err(invalid())};
  (*axis,*bed_min,*bed_max,*catcher_min,*catcher_max,*left_support_min,*left_support_max,*right_support_min,*right_support_max,*water_level,*caught,*abrasive_ready,*breakthrough_observed)=([0.,0.,-1.],p.bed_min,p.bed_max,p.catcher_min,p.catcher_max,p.left_support_min,p.left_support_max,p.right_support_min,p.right_support_max,p.water_level,p.caught,p.abrasive_ready,p.breakthrough_observed);
  let mut step=ProcessStep{id:next_step_id(snapshot),label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
  let(resolved,plan,stock)=semio_s_artifact_process_process3d_inferences::waterjet_pierce_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::waterjet_pierce_rule_context(&plan,stock)));if blocks(&outcomes){return Err(invalid())}step.measure=resolved;insert_step_emit(snapshot,cfg.snapshot,step)
 }
}
/// 🚿️ Binds the witnessed catch setup and downward axis to the selected stock.
pub mod arm_robotic_waterjet_pierce {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-robotic-waterjet-pierce")]
 pub struct ArmRoboticWaterjetPierce {pub machine_id:String,pub capability_id:String,pub bed_min:[f64;3],pub bed_max:[f64;3],pub catcher_min:[f64;3],pub catcher_max:[f64;3],pub left_support_min:[f64;3],pub left_support_max:[f64;3],pub right_support_min:[f64;3],pub right_support_max:[f64;3],pub water_level:f64,pub caught:bool,pub abrasive_ready:bool,pub breakthrough_observed:bool}
 impl ArmRoboticWaterjetPierce {pub fn valid_witness(&self)->bool {self.caught&&self.abrasive_ready&&self.breakthrough_observed&&self.water_level.is_finite()&&[(self.bed_min,self.bed_max),(self.catcher_min,self.catcher_max),(self.left_support_min,self.left_support_max),(self.right_support_min,self.right_support_max)].into_iter().all(|(lo,hi)|(0..3).all(|i|lo[i].is_finite()&&hi[i].is_finite()&&lo[i]<hi[i]))}}
 pub fn handle(p:&ArmRoboticWaterjetPierce,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{if ctx.interaction.ids.len()!=1||!p.valid_witness()||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,cap)|matches!(cap.recipe,MeasureRecipe::RoboticWaterjetPierce{..})){return Ok(Emit::default())}crate::world::place_capability::handle(&crate::world::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone()},doc,cfg,ctx)}
}
