/// 🛠️ Commits a certified indexed face-milling pass with explicit vise and travel evidence.
pub mod add_milling_machine_face_mill {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-milling-machine-face-mill")]
 pub struct AddMillingMachineFaceMill {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub fixture:[[[f64;3];2];5],pub jaws_locked:bool,pub coolant_flow:bool,pub chip_guard:bool}
 pub fn apply(measure:&mut ProcessMeasure,fixture:[[[f64;3];2];5],jaws:bool,coolant:bool,guard:bool)->bool{
  let ProcessMeasure::MillingMachineFaceMill{table_min,table_max,support_min,support_max,jaw_low_min,jaw_low_max,jaw_high_min,jaw_high_max,travel_min,travel_max,jaws_locked,coolant_flow,chip_guard,..}=measure else{return false};
  (*table_min,*table_max,*support_min,*support_max,*jaw_low_min,*jaw_low_max,*jaw_high_min,*jaw_high_max,*travel_min,*travel_max,*jaws_locked,*coolant_flow,*chip_guard)=(fixture[0][0],fixture[0][1],fixture[1][0],fixture[1][1],fixture[2][0],fixture[2][1],fixture[3][0],fixture[3][1],fixture[4][0],fixture[4][1],jaws,coolant,guard);true
 }
 pub fn valid(fixture:&[[[f64;3];2];5],jaws:bool,coolant:bool,guard:bool)->bool{jaws&&coolant&&guard&&fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i]))}
 pub fn handle(p:&AddMillingMachineFaceMill,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.face-mill.invalid"),if ctx.labels().is_de(){"Stahl, Spannbacken, Kühlung und Verfahrbereich prüfen."}else{"Check steel, vise jaws, coolant and travel limits."});if ctx.interaction.ids.len()!=1||!valid(&p.fixture,p.jaws_locked,p.coolant_flow,p.chip_guard){return Err(invalid())}crate::world::validate_position("addMillingMachineFaceMill",p.position)?;
  let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::MillingMachineFaceMill{..}){return Err(invalid())}let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);if !apply(&mut measure,p.fixture,p.jaws_locked,p.coolant_flow,p.chip_guard){return Err(invalid())}
  let mut step=ProcessStep{id:next_step_id(snapshot),label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);let(resolved,plan)=semio_s_artifact_process_process3d_inferences::milling_face_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::milling_face_rule_context(&plan)));if blocks(&outcomes){return Err(invalid())}step.measure=resolved;insert_step_emit(snapshot,cfg.snapshot,step)
 }
}
/// 🛠️ Arms indexed face milling only with the authored table, support, jaws and spindle travel.
pub mod arm_milling_machine_face_mill {
 use super::*;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-milling-machine-face-mill")]
 pub struct ArmMillingMachineFaceMill {pub machine_id:String,pub capability_id:String,pub fixture:[[[f64;3];2];5],pub jaws_locked:bool,pub coolant_flow:bool,pub chip_guard:bool}
 impl ArmMillingMachineFaceMill {pub fn valid_witness(&self)->bool{super::add_milling_machine_face_mill::valid(&self.fixture,self.jaws_locked,self.coolant_flow,self.chip_guard)}}
 pub fn handle(p:&ArmMillingMachineFaceMill,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{if ctx.interaction.ids.len()!=1||!p.valid_witness()||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::MillingMachineFaceMill{..})){return Ok(Emit::default())}crate::world::place_capability::handle(&crate::world::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone()},doc,cfg,ctx)}
}
