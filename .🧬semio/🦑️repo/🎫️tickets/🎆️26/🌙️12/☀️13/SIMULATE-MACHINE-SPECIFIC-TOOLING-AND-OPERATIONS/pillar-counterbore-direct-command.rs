/// 🔩️ Commits a certified piloted counterbore with an explicitly authored fixture.
pub mod add_pillar_counterbore {
 use super::*;
 use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-pillar-counterbore")]
 pub struct AddPillarCounterbore {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub table_min:[f64;3],pub table_max:[f64;3],pub clamp_min:[f64;3],pub clamp_max:[f64;3]}
 pub fn handle(p:&AddPillarCounterbore,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.counterbore.invalid"),if ctx.labels().is_de(){"Stahl, Durchgangsbohrung und Spannvorrichtung prüfen."}else{"Check steel, through pilot and fixture."}.into());
  if ctx.interaction.ids.len()!=1{return Err(invalid())}crate::world::validate_position("addPillarCounterbore",p.position)?;
  if ![p.table_min,p.table_max,p.clamp_min,p.clamp_max].into_iter().flatten().all(f64::is_finite){return Err(invalid())}
  let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::PillarCounterbore {..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);
  let ProcessMeasure::PillarCounterbore{station,table_min,table_max,clamp_min,clamp_max,..}=&mut measure else{return Err(invalid())};*station=p.position;*table_min=p.table_min;*table_max=p.table_max;*clamp_min=p.clamp_min;*clamp_max=p.clamp_max;
  let mut step=ProcessStep{id:next_step_id(snapshot),label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
  let(measure,plan)=semio_s_artifact_process_process3d_inferences::pillar_counterbore_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;step.measure=measure;let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::pillar_counterbore_rule_context(&plan,match &step.measure {ProcessMeasure::PillarCounterbore{station,..}=>*station,_=>unreachable!()})));if blocks(&outcomes){return Err(invalid())}insert_step_emit(snapshot,cfg.snapshot,step)
 }
}

/// 🎯️ Arms counterbore placement with explicitly authored table and clamp bounds.
pub mod arm_pillar_counterbore {
 use super::*;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-pillar-counterbore")]
 pub struct ArmPillarCounterbore {pub machine_id:String,pub capability_id:String,pub fixture:[[[f64;3];2];2]}
 pub fn handle(p:&ArmPillarCounterbore,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  if ctx.interaction.ids.len()!=1||!p.fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i]))||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PillarCounterbore{..})){return Ok(Emit::default());}
  crate::world::place_capability::handle(&crate::world::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone()},doc,cfg,ctx)
 }
}
