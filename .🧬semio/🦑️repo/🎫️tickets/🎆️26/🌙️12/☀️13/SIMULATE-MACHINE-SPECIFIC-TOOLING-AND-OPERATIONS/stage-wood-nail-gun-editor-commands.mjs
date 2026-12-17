export const commands = `
/// 🔨️ Commits a certified contact nail using two explicit timber revisions and witnessed fixtures.
pub mod add_nail_gun_contact {
 use super::*;
 use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-nail-gun-contact")]
 pub struct AddNailGunContact {pub machine_id:String,pub capability_id:String,pub backing_input:String,pub position:[f64;3],pub table_min:[f64;3],pub table_max:[f64;3],pub clamp_min:[f64;3],pub clamp_max:[f64;3],pub contact_depressed:bool,pub trigger_intent:bool}
 pub fn handle(p:&AddNailGunContact,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.nail-gun.invalid"),if ctx.labels().is_de(){"Holz, Unterlage, Spannvorrichtung und Auslösung prüfen."}else{"Check timber, backing, fixtures and trigger."});
  if ctx.interaction.ids.len()!=1||p.backing_input.is_empty()||!p.contact_depressed||!p.trigger_intent{return Err(invalid())}
  crate::world::validate_position("addNailGunContact",p.position)?;
  if ![p.table_min,p.table_max,p.clamp_min,p.clamp_max].into_iter().flatten().all(f64::is_finite){return Err(invalid())}
  let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::NailGunContact {..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);
  let ProcessMeasure::NailGunContact{backing_input,datum,table_min,table_max,clamp_min,clamp_max,contact_depressed,trigger_intent,..}=&mut measure else{return Err(invalid())};
  *backing_input=p.backing_input.clone();*datum=p.position;*table_min=p.table_min;*table_max=p.table_max;*clamp_min=p.clamp_min;*clamp_max=p.clamp_max;*contact_depressed=p.contact_depressed;*trigger_intent=p.trigger_intent;
  let mut step=ProcessStep{id:next_step_id(snapshot),label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};
  let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
  let(measure,_plan)=semio_s_artifact_process_process3d_inferences::nail_gun_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;
  step.measure=measure;if blocks(&parameter_range_outcomes(capability)){return Err(invalid())}insert_step_emit(snapshot,cfg.snapshot,step)
 }
}
/// 🎯️ Arms a contact nailer with an explicit backing and virtual fixture witness.
pub mod arm_nail_gun_contact {
 use super::*;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-nail-gun-contact")]
 pub struct ArmNailGunContact {pub machine_id:String,pub capability_id:String,pub backing_input:String,pub fixture:[[[f64;3];2];2],pub contact_depressed:bool,pub trigger_intent:bool}
 pub fn handle(p:&ArmNailGunContact,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  if ctx.interaction.ids.len()!=1||p.backing_input.is_empty()||!p.contact_depressed||!p.trigger_intent||!p.fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i]))||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::NailGunContact{..})){return Ok(Emit::default());}
  crate::world::place_capability::handle(&crate::world::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone()},doc,cfg,ctx)
 }
}
`;
