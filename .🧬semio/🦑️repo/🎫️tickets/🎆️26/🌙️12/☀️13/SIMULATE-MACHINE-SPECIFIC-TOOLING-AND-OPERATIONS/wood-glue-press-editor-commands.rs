/// 🪵️ Commits a certified two-panel press with explicit adhesive and support witnesses.
pub mod add_glue_press_lamination {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-glue-press-lamination")]
 pub struct AddGluePressLamination {pub machine_id:String,pub capability_id:String,pub lower_input:String,pub position:[f64;3],pub platen_min:[f64;3],pub platen_max:[f64;3],pub wood_glue_confirmed:bool,pub spread_confirmed:bool}
 pub fn handle(p:&AddGluePressLamination,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.glue-press.invalid"),if ctx.labels().is_de(){"Holzplatten, Leim und Pressenauflage prüfen."}else{"Check timber panels, adhesive and press support."});
  if ctx.interaction.ids.len()!=1||p.lower_input.trim().is_empty()||!p.wood_glue_confirmed||!p.spread_confirmed||!(0..3).all(|i|p.platen_min[i].is_finite()&&p.platen_max[i].is_finite()&&p.platen_min[i]<p.platen_max[i]){return Err(invalid())}
  crate::world::validate_position("addGluePressLamination",p.position)?;let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::GluePressLamination{..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);let ProcessMeasure::GluePressLamination{lower_input,lower_platen_min,lower_platen_max,wood_glue_confirmed,spread_confirmed,..}=&mut measure else{return Err(invalid())};(*lower_input,*lower_platen_min,*lower_platen_max,*wood_glue_confirmed,*spread_confirmed)=(p.lower_input.clone(),p.platen_min,p.platen_max,p.wood_glue_confirmed,p.spread_confirmed);
  let step=ProcessStep{id:next_step_id(snapshot),label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);semio_s_artifact_process_process3d_inferences::glue_press_placement_at(&scene,cursor,&step.input,&step.measure,p.position).map_err(|_|invalid())?;if blocks(&parameter_range_outcomes(capability)){return Err(invalid())}insert_step_emit(snapshot,cfg.snapshot,step)
 }
}
/// 🪵️ Arms a press only after explicit support and adhesive confirmation.
pub mod arm_glue_press_lamination {
 use super::*;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-glue-press-lamination")]
 pub struct ArmGluePressLamination {pub machine_id:String,pub capability_id:String,pub lower_input:String,pub platen:[[f64;3];2],pub wood_glue_confirmed:bool,pub spread_confirmed:bool}
 pub fn handle(p:&ArmGluePressLamination,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  if ctx.interaction.ids.len()!=1||p.lower_input.trim().is_empty()||!p.wood_glue_confirmed||!p.spread_confirmed||!(0..3).all(|i|p.platen[0][i].is_finite()&&p.platen[1][i].is_finite()&&p.platen[0][i]<p.platen[1][i])||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::GluePressLamination{..})){return Ok(Emit::default())}crate::world::place_capability::handle(&crate::world::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone()},doc,cfg,ctx)
 }
}
