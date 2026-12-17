/// 🪵️ Commits a certified mortise with explicitly authored virtual table, fence and clamp.
pub mod add_hollow_chisel_mortise {
 use super::*;
 use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-hollow-chisel-mortise")]
 pub struct AddHollowChiselMortise {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub table_min:[f64;3],pub table_max:[f64;3],pub fence_min:[f64;3],pub fence_max:[f64;3],pub clamp_min:[f64;3],pub clamp_max:[f64;3]}
 pub fn handle(p:&AddHollowChiselMortise,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.mortiser.invalid"),if ctx.labels().is_de(){"Holz, virtuelle Auflagen und Fräsweg prüfen."}else{"Check timber, virtual fixtures and mortise path."}.into());
  if ctx.interaction.ids.len()!=1{return Err(invalid())}crate::world::validate_position("addHollowChiselMortise",p.position)?;
  if ![p.table_min,p.table_max,p.fence_min,p.fence_max,p.clamp_min,p.clamp_max].into_iter().flatten().all(f64::is_finite){return Err(invalid())}
  let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::HollowChiselMortise {..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);
  let ProcessMeasure::HollowChiselMortise{datum,table_min,table_max,fence_min,fence_max,clamp_min,clamp_max,..}=&mut measure else{return Err(invalid())};*datum=p.position;*table_min=p.table_min;*table_max=p.table_max;*fence_min=p.fence_min;*fence_max=p.fence_max;*clamp_min=p.clamp_min;*clamp_max=p.clamp_max;
  let mut step=ProcessStep{id:next_step_id(snapshot),label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
  let(measure,plan)=semio_s_artifact_process_process3d_inferences::hollow_chisel_mortise_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;step.measure=measure;
  let datum=match &step.measure {ProcessMeasure::HollowChiselMortise{datum,..}=>*datum,_=>unreachable!()};let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::hollow_chisel_mortise_rule_context(&plan,datum)));if blocks(&outcomes){return Err(invalid())}insert_step_emit(snapshot,cfg.snapshot,step)
 }
}
/// 🎯️ Arms placement with explicit virtual table, fence and clamp bounds.
pub mod arm_hollow_chisel_mortise {
 use super::*;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-hollow-chisel-mortise")]
 pub struct ArmHollowChiselMortise {pub machine_id:String,pub capability_id:String,pub fixture:[[[f64;3];2];3]}
 pub fn handle(p:&ArmHollowChiselMortise,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  if ctx.interaction.ids.len()!=1||!p.fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i]))||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::HollowChiselMortise{..})){return Ok(Emit::default());}
  crate::world::place_capability::handle(&crate::world::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone()},doc,cfg,ctx)
 }
}
