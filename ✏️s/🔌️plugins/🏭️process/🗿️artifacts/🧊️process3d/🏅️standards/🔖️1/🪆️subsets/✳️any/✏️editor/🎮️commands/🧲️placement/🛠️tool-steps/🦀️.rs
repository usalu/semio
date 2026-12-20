//! 🛠️ Process 3d play app commands — per-capability add / arm step commands.

use semio_s_artifact_process_process3d_inferences::{blocks, evaluate_capability, find_capability, measure_for_capability, outcome_reason, parameter_range_outcomes};
use semio_s_artifact_process_process3d_model::snapshot::{RuleSeverity};
use semio_s_artifact_process_process3d_mutations::{insert_step_index};
use semio_s_artifact_process_process3d_model::{next_step_id};
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation};
use semio_s_artifact_process_process3d_model::{snapshot::Process3dSnapshot, snapshot::ProcessMeasure, snapshot::ProcessStep, snapshot::StepOrigin};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::{insert_step_emit, validate_position};
use crate::add_step;

/// 🛤️ An authored CNC route in world XY coordinates relative to the stock-top position.
pub mod add_routed_pass {
    use super::*;
    use semio_s_artifact_process_process3d_inferences::routed_measure_for_capability;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-routed-pass")]
    pub struct AddRoutedPass { pub machine_id: String, pub capability_id: String, pub position: [f64; 3], pub path: [[f64; 2]; 2] }

    /// ➕️ Validates an authored route against the selected machine and rectangular stock before insertion.
    pub fn handle(payload: &AddRoutedPass, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        let invalid = || Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.capability.stock-limit"), ctx.labels().route_invalid.as_str().to_owned());
        let snapshot = doc.snapshot;
        let (machine, capability) = find_capability(&snapshot.workshop, &payload.machine_id, &payload.capability_id).ok_or_else(|| invalid())?;
        let input = snapshot.stock_id.clone();
        let measure = routed_measure_for_capability(capability, &snapshot.stock_id, &snapshot.stock_payload.solid, &snapshot.stock_pose, &snapshot.stock_id, payload.position, &payload.path).map_err(|_| invalid())?;
        let origin = StepOrigin { machine_id: machine.id.clone(), capability_id: capability.id.clone() };
        let step = ProcessStep { id: next_step_id(doc.operation()?, "0")?, label: capability.label.resolve(ctx.locale()).to_owned(), input, enabled: true, origin: Some(origin), measure };
        insert_step_emit(snapshot, cfg.snapshot, step)
    }
}

/// 🪚️ An exact stopped circular-saw pass on the selected timber member.
pub mod add_plunge_groove {
    use super::*;
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-plunge-groove")]
    pub struct AddPlungeGroove { pub machine_id:String, pub capability_id:String, pub start:[f64;3], pub end:[f64;3] }

    /// ➕️ Validates the selected replay prefix, tool and both world-space picks before one edit.
    pub fn handle(payload:&AddPlungeGroove,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        let snapshot=doc.snapshot;
        let (machine,capability)=find_capability(&snapshot.workshop,&payload.machine_id,&payload.capability_id).ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.plunge.invalid"),ctx.labels().plunge_invalid.as_str().to_owned()))?;
        if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PlungeGroove { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.plunge.invalid"),ctx.labels().plunge_invalid.as_str().to_owned()));}
        let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);
        let measure=measure_for_capability(capability,None);
        let mut step=ProcessStep {id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin {machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};
        let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
        let (measure,_,plan)=semio_s_artifact_process_process3d_inferences::plunge_placement_at(&scene,cursor,&step.input,step.measure,[payload.start,payload.end])
            .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.plunge.invalid"),error.to_string()))?;
        let mut outcomes=parameter_range_outcomes(capability);
        outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::plunge_rule_context(&plan)));
        if blocks(&outcomes) {outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.plunge.stock-limit"),outcome_reason(&outcomes,ctx.locale())));}
        step.measure=measure;
        insert_step_emit(snapshot,cfg.snapshot,step)
    }
}

/// 💎️ Authors one selected-stock diamond wire crosscut.
pub mod add_diamond_wire_crosscut {
    use super::*;
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-diamond-wire-crosscut")]
    pub struct AddDiamondWireCrosscut {pub machine_id:String,pub capability_id:String,pub position:[f64;3]}

    /// 🎯️ Uses the same selected-prefix checks as normal pointer placement.
    pub fn handle(payload:&AddDiamondWireCrosscut,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        let (_,capability)=find_capability(&doc.snapshot.workshop,&payload.machine_id,&payload.capability_id)
            .ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wire.invalid"),ctx.labels().wire_invalid.as_str().to_owned()))?;
        if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DiamondWireCrosscut { .. }) {
            return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wire.invalid"),ctx.labels().wire_invalid.as_str().to_owned()));
        }
        let request=add_step::AddStep {machine_id:payload.machine_id.clone(),capability_id:payload.capability_id.clone(),position:Some(payload.position)};
        add_step::handle(&request,doc,cfg,ctx)
    }
}

/// 🪵️ Authors modeled interior sanding with explicit assumed workholding.
pub mod add_orbital_sand {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::{AssumedVacuumHold,MeasureRecipe,StockMaterial,process_working_scene_from_snapshot};
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="add-orbital-sand")]
    pub struct AddOrbitalSand {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub hold:AssumedVacuumHold}
    /// 🎯️ Requires explicit assumptions, a single selected revision and a validated raster.
    pub fn handle(payload:&AddOrbitalSand,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.orbital.invalid"),if ctx.labels().is_de(){"Holz, Raster und angenommene Vakuumspannung prüfen."}else{"Check timber, raster and assumed vacuum holding."});
        if ctx.interaction.ids.len()!=1 {return Err(invalid());}
        crate::validate_position("addOrbitalSand",payload.position)?;let snapshot=doc.snapshot;
        let (machine,capability)=find_capability(&snapshot.workshop,&payload.machine_id,&payload.capability_id).ok_or_else(invalid)?;
        if !matches!(&capability.recipe,MeasureRecipe::OrbitalSand {required_material:StockMaterial::Timber,..}) {return Err(invalid());}
        let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);
        let mut measure=measure_for_capability(capability,None);let ProcessMeasure::OrbitalSand {hold,..}=&mut measure else{return Err(invalid())};*hold=payload.hold.clone();
        let mut step=ProcessStep{id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};
        let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
        let (measure,plan)=semio_s_artifact_process_process3d_inferences::orbital_sand_placement_at(&scene,cursor,&step.input,step.measure,payload.position).map_err(|_|invalid())?;
        let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::orbital_sand_rule_context(plan.stock_bounds)));
        if blocks(&outcomes){return Err(invalid());}step.measure=measure;insert_step_emit(snapshot,cfg.snapshot,step)
    }
}

/// 🪵️ Arms a modeled sanding placement with explicit, unverified holding assumptions.
pub mod arm_orbital_sand {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::{AssumedVacuumHold,MeasureRecipe,StockMaterial};
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="arm-orbital-sand")]
    pub struct ArmOrbitalSand {pub machine_id:String,pub capability_id:String,pub hold:AssumedVacuumHold}
    /// 🎯️ Arms only one selected timber recipe; the pointer later proves the full plan.
    pub fn handle(p:&ArmOrbitalSand,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        if ctx.interaction.ids.len()!=1||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,MeasureRecipe::OrbitalSand{required_material:StockMaterial::Timber,..})){return Ok(Emit::default());}
        crate::place_capability::handle(&crate::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone(),piece_id:None},doc,cfg,ctx)
    }
}

/// 🪵️ Authors a panel cut with explicit assumed rail and supports.
pub mod add_wall_saw_panel {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="add-wall-saw-panel")]
    pub struct AddWallSawPanel {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub measure:ProcessMeasure}
    /// 🎯️ Requires explicit fixture bounds, a selected revision and a validated sweep.
    pub fn handle(payload:&AddWallSawPanel,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wall-saw.invalid"),if ctx.labels().is_de(){"Betonplatte, Schiene und Auflagen prüfen."}else{"Check the concrete panel, rail and support geometry."});
        if ctx.interaction.ids.len()!=1 {return Err(invalid());}
        crate::validate_position("addWallSawPanel",payload.position)?;let snapshot=doc.snapshot;
        let (machine,capability)=find_capability(&snapshot.workshop,&payload.machine_id,&payload.capability_id).ok_or_else(invalid)?;
        if !matches!(&capability.recipe,MeasureRecipe::WallSawPanel {..}) {return Err(invalid());}
        let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);
        let mut measure=measure_for_capability(capability,None);let ProcessMeasure::WallSawPanel {feed,rail,anchors,left_support_min,left_support_max,right_support_min,right_support_max,..}=&mut measure else{return Err(invalid())};let ProcessMeasure::WallSawPanel {feed:f,rail:r,anchors:a,left_support_min:lm,left_support_max:lx,right_support_min:rm,right_support_max:rx,..}=&payload.measure else{return Err(invalid())};*feed=*f;*rail=*r;*anchors=*a;*left_support_min=*lm;*left_support_max=*lx;*right_support_min=*rm;*right_support_max=*rx;
        let mut step=ProcessStep{id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};
        let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
        let (measure,plan)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_placement_at(&scene,cursor,&step.input,step.measure,payload.position).map_err(|_|invalid())?;
        let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::wall_saw_panel_rule_context(&plan)));
        if blocks(&outcomes){return Err(invalid());}step.measure=measure;insert_step_emit(snapshot,cfg.snapshot,step)
    }
}

/// 🪵️ Arms a panel cut with explicit unverified support geometry.
pub mod arm_wall_saw_panel {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::{ProcessMeasure,MeasureRecipe};
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="arm-wall-saw-panel")]
    pub struct ArmWallSawPanel {pub machine_id:String,pub capability_id:String,pub measure:ProcessMeasure}
    /// 🎯️ Arms one selected panel recipe; the pointer later proves the full plan.
    pub fn handle(p:&ArmWallSawPanel,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        if ctx.interaction.ids.len()!=1||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,MeasureRecipe::WallSawPanel{..})){return Ok(Emit::default());}
        crate::place_capability::handle(&crate::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone(),piece_id:None},doc,cfg,ctx)
    }
}

/// ⚙️ Commits a certified steel parting after the virtual clamp is explicitly confirmed.
pub mod add_angle_grinder_parting {
 use super::*;
 use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-angle-grinder-parting")]
 pub struct AddAngleGrinderParting {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub clamp_confirmed:bool}
 pub fn handle(p:&AddAngleGrinderParting,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.grinder.invalid"),if ctx.labels().is_de(){"Stahl, virtuelle Spannung und Trennweg prüfen."}else{"Check steel, virtual clamp and cutting path."});
  if !p.clamp_confirmed||ctx.interaction.ids.len()!=1{return Err(invalid())}crate::validate_position("addAngleGrinderParting",p.position)?;let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::AngleGrinderParting {..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let measure=measure_for_capability(capability,None);
  let mut step=ProcessStep{id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
  let(measure,plan)=semio_s_artifact_process_process3d_inferences::angle_grinder_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::angle_grinder_rule_context(&plan)));if blocks(&outcomes){return Err(invalid())}step.measure=measure;insert_step_emit(snapshot,cfg.snapshot,step)
 }
}
/// ⚙️ Arms a grinder only after the user confirms the displayed virtual clamp setup.
pub mod arm_angle_grinder_parting {
 use super::*;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-angle-grinder-parting")]
 pub struct ArmAngleGrinderParting {pub machine_id:String,pub capability_id:String,pub clamp_confirmed:bool}
 pub fn handle(p:&ArmAngleGrinderParting,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  if !p.clamp_confirmed||ctx.interaction.ids.len()!=1||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::AngleGrinderParting{..})){return Ok(Emit::default());}
  crate::place_capability::handle(&crate::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone(),piece_id:None},doc,cfg,ctx)
 }
}

/// 🌫️ Deposits the metered membrane after the ready fresh surface is declared.
pub mod add_curing_compound_spray {
 use super::*;
 use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-curing-compound-spray")]
 pub struct AddCuringCompoundSpray {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub surface_ready:bool}
 pub fn handle(p:&AddCuringCompoundSpray,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.curing-compound.invalid"),if ctx.labels().is_de(){"Frischbeton wählen, die bereite Oberfläche bestätigen und eine passende Sprühbahn wählen."}else{"Select fresh concrete, confirm the ready surface and choose a spray path that fits."});
  if !p.surface_ready||ctx.interaction.ids.len()!=1{return Err(invalid())}crate::validate_position("addCuringCompoundSpray",p.position)?;let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::CuringCompoundSpray {..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);let ProcessMeasure::CuringCompoundSpray {surface_ready,..}=&mut measure else{return Err(invalid())};*surface_ready=p.surface_ready;
  let mut step=ProcessStep{id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
  let(measure,plan)=semio_s_artifact_process_process3d_inferences::curing_compound_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::curing_compound_rule_context(&plan)));if blocks(&outcomes){return Err(invalid())}step.measure=measure;insert_step_emit(snapshot,cfg.snapshot,step)
 }
}
/// 🧴️ Arms the nozzle only after the user confirms the selected surface is ready.
pub mod arm_curing_compound_spray {
 use super::*;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-curing-compound-spray")]
 pub struct ArmCuringCompoundSpray {pub machine_id:String,pub capability_id:String,pub surface_ready:bool}
 pub fn handle(p:&ArmCuringCompoundSpray,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  if !p.surface_ready||ctx.interaction.ids.len()!=1||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CuringCompoundSpray{..})){return Ok(Emit::default());}
  crate::place_capability::handle(&crate::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone(),piece_id:None},doc,cfg,ctx)
 }
}

/// 🔩️ Commits a certified piloted counterbore with an explicitly authored fixture.
pub mod add_pillar_counterbore {
 use super::*;
 use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-pillar-counterbore")]
 pub struct AddPillarCounterbore {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub table_min:[f64;3],pub table_max:[f64;3],pub clamp_min:[f64;3],pub clamp_max:[f64;3]}
 pub fn handle(p:&AddPillarCounterbore,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.counterbore.invalid"),if ctx.labels().is_de(){"Stahl, Durchgangsbohrung und Spannvorrichtung prüfen."}else{"Check steel, through pilot and fixture."});
  if ctx.interaction.ids.len()!=1{return Err(invalid())}crate::validate_position("addPillarCounterbore",p.position)?;
  if ![p.table_min,p.table_max,p.clamp_min,p.clamp_max].into_iter().flatten().all(f64::is_finite){return Err(invalid())}
  let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::PillarCounterbore {..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);
  let ProcessMeasure::PillarCounterbore{station,table_min,table_max,clamp_min,clamp_max,..}=&mut measure else{return Err(invalid())};*station=p.position;*table_min=p.table_min;*table_max=p.table_max;*clamp_min=p.clamp_min;*clamp_max=p.clamp_max;
  let mut step=ProcessStep{id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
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
  crate::place_capability::handle(&crate::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone(),piece_id:None},doc,cfg,ctx)
 }
}

/// 🪵️ Commits a certified mortise with explicitly authored virtual table, fence and clamp.
pub mod add_hollow_chisel_mortise {
 use super::*;
 use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-hollow-chisel-mortise")]
 pub struct AddHollowChiselMortise {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub table_min:[f64;3],pub table_max:[f64;3],pub fence_min:[f64;3],pub fence_max:[f64;3],pub clamp_min:[f64;3],pub clamp_max:[f64;3]}
 pub fn handle(p:&AddHollowChiselMortise,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.mortiser.invalid"),if ctx.labels().is_de(){"Holz, virtuelle Auflagen und Fräsweg prüfen."}else{"Check timber, virtual fixtures and mortise path."});
  if ctx.interaction.ids.len()!=1{return Err(invalid())}crate::validate_position("addHollowChiselMortise",p.position)?;
  if ![p.table_min,p.table_max,p.fence_min,p.fence_max,p.clamp_min,p.clamp_max].into_iter().flatten().all(f64::is_finite){return Err(invalid())}
  let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::HollowChiselMortise {..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);
  let ProcessMeasure::HollowChiselMortise{datum,table_min,table_max,fence_min,fence_max,clamp_min,clamp_max,..}=&mut measure else{return Err(invalid())};*datum=p.position;*table_min=p.table_min;*table_max=p.table_max;*fence_min=p.fence_min;*fence_max=p.fence_max;*clamp_min=p.clamp_min;*clamp_max=p.clamp_max;
  let mut step=ProcessStep{id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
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
  crate::place_capability::handle(&crate::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone(),piece_id:None},doc,cfg,ctx)
 }
}

/// 🪵️ Cuts a routed slot using an explicitly confirmed vacuum fixture.
pub mod add_cnc_router_slot_route {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-cnc-router-slot-route")]
 pub struct AddCncRouterSlotRoute{pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub bed_min:[f64;3],pub bed_max:[f64;3],pub cup_one:[f64;2],pub cup_two:[f64;2],pub cup_three:[f64;2],pub vacuum_confirmed:bool}
 pub fn handle(p:&AddCncRouterSlotRoute,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.cnc-router.invalid"),if ctx.labels().is_de(){"Holz, Vakuumspannung und Fräsweg prüfen."}else{"Check timber, vacuum hold and router path."});
  if ctx.interaction.ids.len()!=1||!p.vacuum_confirmed{return Err(invalid())}crate::validate_position("addCncRouterSlotRoute",p.position)?;let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::CncRouterSlotRoute{..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);let ProcessMeasure::CncRouterSlotRoute{bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed,..}=&mut measure else{return Err(invalid())};(*bed_min,*bed_max,*cup_one,*cup_two,*cup_three,*vacuum_confirmed)=(p.bed_min,p.bed_max,p.cup_one,p.cup_two,p.cup_three,p.vacuum_confirmed);
  let mut step=ProcessStep{id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);let(measure,plan)=semio_s_artifact_process_process3d_inferences::cnc_router_slot_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::cnc_router_slot_rule_context(&plan)));if blocks(&outcomes){return Err(invalid())}step.measure=measure;insert_step_emit(snapshot,cfg.snapshot,step)
 }
}
/// 🪵️ Arms a routed slot for the selected member and confirmed vacuum fixture.
pub mod arm_cnc_router_slot_route {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-cnc-router-slot-route")]
 pub struct ArmCncRouterSlotRoute{pub machine_id:String,pub capability_id:String,pub bed_min:[f64;3],pub bed_max:[f64;3],pub cup_one:[f64;2],pub cup_two:[f64;2],pub cup_three:[f64;2],pub vacuum_confirmed:bool}
 pub fn handle(p:&ArmCncRouterSlotRoute,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{if ctx.interaction.ids.len()!=1||!p.vacuum_confirmed||!(0..3).all(|i|p.bed_min[i].is_finite()&&p.bed_max[i].is_finite()&&p.bed_min[i]<p.bed_max[i])||![p.cup_one,p.cup_two,p.cup_three].iter().flatten().all(|n|n.is_finite())||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,MeasureRecipe::CncRouterSlotRoute{..})){return Ok(Emit::default())}crate::place_capability::handle(&crate::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone(),piece_id:None},doc,cfg,ctx)}
}
/// 🪵️ Drills a stopped anchor bore with explicit support and extraction.
pub mod add_rotary_hammer_anchor_bore {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-rotary-hammer-anchor-bore")]
 pub struct AddRotaryHammerAnchorBore{pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub table_min:[f64;3],pub table_max:[f64;3],pub clamp_min:[f64;3],pub clamp_max:[f64;3],pub dust_extraction_confirmed:bool}
 pub fn handle(p:&AddRotaryHammerAnchorBore,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.rotary-hammer.invalid"),if ctx.labels().is_de(){"Beton, Aufspannung und Staubabsaugung prüfen."}else{"Check concrete, support and dust extraction."});
  if ctx.interaction.ids.len()!=1||!p.dust_extraction_confirmed{return Err(invalid())}crate::validate_position("addRotaryHammerAnchorBore",p.position)?;let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::RotaryHammerAnchorBore{..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);let ProcessMeasure::RotaryHammerAnchorBore{table_min,table_max,clamp_min,clamp_max,dust_extraction_confirmed,..}=&mut measure else{return Err(invalid())};(*table_min,*table_max,*clamp_min,*clamp_max,*dust_extraction_confirmed)=(p.table_min,p.table_max,p.clamp_min,p.clamp_max,p.dust_extraction_confirmed);
  let mut step=ProcessStep{id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);let(measure,plan)=semio_s_artifact_process_process3d_inferences::rotary_hammer_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::rotary_hammer_rule_context(&plan)));if blocks(&outcomes){return Err(invalid())}step.measure=measure;insert_step_emit(snapshot,cfg.snapshot,step)
 }
}
/// 🪵️ Arms the percussion hammer for the selected cured slab and confirmed extraction.
pub mod arm_rotary_hammer_anchor_bore {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-rotary-hammer-anchor-bore")]
 pub struct ArmRotaryHammerAnchorBore{pub machine_id:String,pub capability_id:String,pub table_min:[f64;3],pub table_max:[f64;3],pub clamp_min:[f64;3],pub clamp_max:[f64;3],pub dust_extraction_confirmed:bool}
 pub fn handle(p:&ArmRotaryHammerAnchorBore,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{if ctx.interaction.ids.len()!=1||!p.dust_extraction_confirmed||!(0..3).all(|i|p.table_min[i].is_finite()&&p.table_max[i].is_finite()&&p.table_min[i]<p.table_max[i])||!(0..3).all(|i|p.clamp_min[i].is_finite()&&p.clamp_max[i].is_finite()&&p.clamp_min[i]<p.clamp_max[i])||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,MeasureRecipe::RotaryHammerAnchorBore{..})){return Ok(Emit::default())}crate::place_capability::handle(&crate::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone(),piece_id:None},doc,cfg,ctx)}
}
/// 🛞️ Commits a full-depth pass with two explicitly assumed wheel-support strips.
pub mod add_floor_saw_crosscut {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-floor-saw-crosscut")]
 pub struct AddFloorSawCrosscut{pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub supports:[[[f64;2];2];2]}
 pub fn handle(p:&AddFloorSawCrosscut,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.floor-saw.invalid"),if ctx.labels().is_de(){"Betonplatte, angenommene Radauflagen und Fahrweg prüfen."}else{"Check the concrete slab, assumed wheel supports and travel."});
  if ctx.interaction.ids.len()!=1{return Err(invalid())}crate::validate_position("addFloorSawCrosscut",p.position)?;let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::FloorSawCrosscut {..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);let ProcessMeasure::FloorSawCrosscut{support_left_min,support_left_max,support_right_min,support_right_max,..}=&mut measure else{return Err(invalid())};[*support_left_min,*support_left_max]=p.supports[0];[*support_right_min,*support_right_max]=p.supports[1];
  let mut step=ProcessStep{id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);let(measure,plan)=semio_s_artifact_process_process3d_inferences::floor_saw_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::floor_saw_rule_context(&plan)));if blocks(&outcomes){return Err(invalid())}step.measure=measure;insert_step_emit(snapshot,cfg.snapshot,step)
 }
}
/// 🛞️ Arms only one selected slab with explicitly assumed support strips.
pub mod arm_floor_saw_crosscut {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-floor-saw-crosscut")]
 pub struct ArmFloorSawCrosscut{pub machine_id:String,pub capability_id:String,pub supports:[[[f64;2];2];2]}
 pub fn handle(p:&ArmFloorSawCrosscut,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{if ctx.interaction.ids.len()!=1||!p.supports.iter().all(|[a,b]|(0..2).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i]))||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,MeasureRecipe::FloorSawCrosscut{..})){return Ok(Emit::default())}crate::place_capability::handle(&crate::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone(),piece_id:None},doc,cfg,ctx)}
}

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
  crate::validate_position("addNailGunContact",p.position)?;
  if ![p.table_min,p.table_max,p.clamp_min,p.clamp_max].into_iter().flatten().all(f64::is_finite){return Err(invalid())}
  let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::NailGunContact {..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);
  let ProcessMeasure::NailGunContact{backing_input,datum,table_min,table_max,clamp_min,clamp_max,contact_depressed,trigger_intent,..}=&mut measure else{return Err(invalid())};
  *backing_input=p.backing_input.clone();*datum=p.position;*table_min=p.table_min;*table_max=p.table_max;*clamp_min=p.clamp_min;*clamp_max=p.clamp_max;*contact_depressed=p.contact_depressed;*trigger_intent=p.trigger_intent;
  let mut step=ProcessStep{id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};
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
  crate::place_capability::handle(&crate::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone(),piece_id:None},doc,cfg,ctx)
 }
}

/// 🔩️ Commits a certified piloted screw gun with an explicitly authored fixture.
pub mod add_screw_gun_drive {
 use super::*;
 use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-screw-gun-drive")]
 pub struct AddScrewGunDrive {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub table_min:[f64;3],pub table_max:[f64;3],pub clamp_min:[f64;3],pub clamp_max:[f64;3]}
 pub fn handle(p:&AddScrewGunDrive,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.screw-gun.invalid"),if ctx.labels().is_de(){"Holz, Sackloch und Spannvorrichtung prüfen."}else{"Check timber, blind pilot and fixture."});
  if ctx.interaction.ids.len()!=1{return Err(invalid())}crate::validate_position("addScrewGunDrive",p.position)?;
  if ![p.table_min,p.table_max,p.clamp_min,p.clamp_max].into_iter().flatten().all(f64::is_finite){return Err(invalid())}
  let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::ScrewGunDrive {..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);
  let ProcessMeasure::ScrewGunDrive{datum,table_min,table_max,clamp_min,clamp_max,..}=&mut measure else{return Err(invalid())};*datum=p.position;*table_min=p.table_min;*table_max=p.table_max;*clamp_min=p.clamp_min;*clamp_max=p.clamp_max;
  let mut step=ProcessStep{id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
  let(measure,plan)=semio_s_artifact_process_process3d_inferences::wood_screw_gun_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;step.measure=measure;let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::wood_screw_gun_rule_context(&plan,match &step.measure {ProcessMeasure::ScrewGunDrive{datum,..}=>*datum,_=>unreachable!()})));if blocks(&outcomes){return Err(invalid())}insert_step_emit(snapshot,cfg.snapshot,step)
 }
}

/// 🎯️ Arms screw gun placement with explicitly authored virtual table and clamp bounds.
pub mod arm_screw_gun_drive {
 use super::*;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-screw-gun-drive")]
 pub struct ArmScrewGunDrive {pub machine_id:String,pub capability_id:String,pub fixture:[[[f64;3];2];2]}
 pub fn handle(p:&ArmScrewGunDrive,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  if ctx.interaction.ids.len()!=1||!p.fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i]))||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ScrewGunDrive{..})){return Ok(Emit::default());}
  crate::place_capability::handle(&crate::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone(),piece_id:None},doc,cfg,ctx)
 }
}

/// 💎️ Full concrete crosscut with two explicitly authored live supports.
pub mod add_diamond_power_crosscut {
 use super::*;
 use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-diamond-power-crosscut")]
 pub struct AddDiamondPowerCrosscut {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub supports:[[[f64;3];2];2]}
 /// 🪚️ Revalidates the selected member and both authored support bounds.
 pub fn handle(p:&AddDiamondPowerCrosscut,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.diamond-power.invalid"),if ctx.labels().is_de(){"Beton, Auflagen und Trennweg prüfen."}else{"Check concrete, supports and cutting path."});
  if ctx.interaction.ids.len()!=1{return Err(invalid())}crate::validate_position("addDiamondPowerCrosscut",p.position)?;let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::DiamondPowerCrosscut {..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);let ProcessMeasure::DiamondPowerCrosscut {supports,..}=&mut measure else{return Err(invalid())};*supports=p.supports;
  let mut step=ProcessStep{id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
  let(measure,plan)=semio_s_artifact_process_process3d_inferences::diamond_power_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::diamond_power_rule_context(plan.stock_bounds)));if blocks(&outcomes){return Err(invalid())}step.measure=measure;insert_step_emit(snapshot,cfg.snapshot,step)
 }
}

/// 🪵️ Arms a diamond power cut with explicit unverified support geometry.
pub mod arm_diamond_power_crosscut {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::{ProcessMeasure,MeasureRecipe};
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="arm-diamond-power-crosscut")]
    pub struct ArmDiamondPowerCrosscut {pub machine_id:String,pub capability_id:String,pub supports:[[[f64;3];2];2]}
    /// 🎯️ Arms one selected diamond power recipe; the pointer later proves the full plan.
    pub fn handle(p:&ArmDiamondPowerCrosscut,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        if ctx.interaction.ids.len()!=1||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,MeasureRecipe::DiamondPowerCrosscut{..})){return Ok(Emit::default());}
        crate::place_capability::handle(&crate::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone(),piece_id:None},doc,cfg,ctx)
    }
}

/// 📦️ Authors one supported live layer transfer.
pub mod add_palletize_layer {
 use super::*;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-palletize-layer")]
 pub struct AddPalletizeLayer {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub measure:ProcessMeasure}
 /// 🎯️ Requires explicit live members and a clear complete route.
 pub fn handle(p:&AddPalletizeLayer,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.palletizer.invalid"),if ctx.labels().is_de(){"Drei lebende Bauteile, Nutzlast und Fahrweg prüfen."}else{"Check the three live members, payload mass and route."});
  if ctx.interaction.ids.len()!=1{return Err(invalid())}crate::validate_position("addPalletizeLayer",p.position)?;let snapshot=doc.snapshot;let (machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PalletizeLayer {..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);
  let ProcessMeasure::PalletizeLayer{pickup_bed,destination_pallet,payload_mass,lift_z,workcell_origin,..}=&mut measure else{return Err(invalid())};let ProcessMeasure::PalletizeLayer{pickup_bed:bed,destination_pallet:pallet,payload_mass:mass,lift_z:lift,workcell_origin:origin,..}=&p.measure else{return Err(invalid())};*pickup_bed=bed.clone();*destination_pallet=pallet.clone();*payload_mass=*mass;*lift_z=*lift;*workcell_origin=*origin;
  let mut step=ProcessStep{id:next_step_id(doc.operation()?, "0")?,label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);let (measure,_plan)=semio_s_artifact_process_process3d_inferences::palletizer_target_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;if blocks(&parameter_range_outcomes(capability)){return Err(invalid())}step.measure=measure;insert_step_emit(snapshot,cfg.snapshot,step)
 }
}

/// 📦️ Arms one layer transfer with explicit support members.
pub mod arm_palletize_layer {
 use super::*;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-palletize-layer")]
 pub struct ArmPalletizeLayer{pub machine_id:String,pub capability_id:String,pub measure:ProcessMeasure}
 /// 🎯️ Requires one selected source and an installed palletizer.
 pub fn handle(p:&ArmPalletizeLayer,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{if ctx.interaction.ids.len()!=1||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PalletizeLayer{..})){return Ok(Emit::default())}crate::place_capability::handle(&crate::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone(),piece_id:None},doc,cfg,ctx)}
}

/// 💎️ Authors one selected-stock diamond table rip.
/// 🪚️ Authors an explicit miter angle on the selected timber.
pub mod add_sliding_miter {
 use super::*;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-sliding-miter")]
 pub struct AddSlidingMiter {pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub angle:f64}
 /// 🎯️ Uses the same selected-prefix physical admission as pointer placement.
 pub fn handle(payload:&AddSlidingMiter,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let (_,capability)=find_capability(&doc.snapshot.workshop,&payload.machine_id,&payload.capability_id).ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.sliding-miter.invalid"),ctx.labels().sliding_miter_invalid.as_str().to_owned()))?;
  if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::SlidingMiter {..}){return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.sliding-miter.invalid"),ctx.labels().sliding_miter_invalid.as_str().to_owned()))}
  let request=add_step::AddStep{machine_id:payload.machine_id.clone(),capability_id:payload.capability_id.clone(),position:Some(payload.position)};
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(doc.snapshot,&ctx.interaction.ids);
  add_step::handle_on_angle(&request,doc,cfg,ctx,input,Some(payload.angle))
 }
}

pub mod add_table_rip {
    use super::*;
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-table-rip")]
    pub struct AddTableRip {pub machine_id:String,pub capability_id:String,pub position:[f64;3]}

    /// 🎯️ Uses the same selected-prefix checks as normal pointer placement.
    pub fn handle(payload:&AddTableRip,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        let (_,capability)=find_capability(&doc.snapshot.workshop,&payload.machine_id,&payload.capability_id)
            .ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.table-rip.invalid"),ctx.labels().table_rip_invalid.as_str().to_owned()))?;
        if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::TableRip { .. }) {
            return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.table-rip.invalid"),ctx.labels().table_rip_invalid.as_str().to_owned()));
        }
        let request=add_step::AddStep {machine_id:payload.machine_id.clone(),capability_id:payload.capability_id.clone(),position:Some(payload.position)};
        add_step::handle(&request,doc,cfg,ctx)
    }
}

/// 🏗️ Introduces a separate rectangular blank without fusing it to the active member.
pub mod place_member {
    use super::*;
    use semio_s_artifact_process_process3d_inferences::validate_member_placement_at;
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot, Pose, StockMaterial};

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "place-member")]
    pub struct PlaceMember { pub dimensions: [f64; 3], pub position: [f64; 3], pub material: StockMaterial }

    /// 📦️ Validates available space before committing an independent blank at the replay cursor.
    pub fn handle(payload: &PlaceMember, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        let snapshot = doc.snapshot;
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, &ctx.interaction.ids);
        let [width, depth, height] = payload.dimensions;
        let measure = ProcessMeasure::PlaceMember {
            width, depth, height, material: payload.material, pose: Pose { position: payload.position, ..Pose::default() },
        };
        let step = ProcessStep { id: next_step_id(doc.operation()?, "0")?, label: ctx.labels().place_member.as_str().to_owned(),
            input, enabled: true, origin: None, measure };
        let index = insert_step_index(snapshot, &step, cfg.snapshot.resolved_up_to);
        validate_member_placement_at(&process_working_scene_from_snapshot(snapshot), index, &step.input, &step.measure)
            .map_err(|_| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.member.placement"), ctx.labels().member_placement_invalid.as_str().to_owned()))?;
        insert_step_emit(snapshot, cfg.snapshot, step)
    }
}

/// 🚚️ Moves exactly one selected live member by a world-axis offset.
pub mod move_member {
    use super::*;
    use semio_s_artifact_process_process3d_inferences::move_member_bounds_at;
    use semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "move-member")]
    pub struct MoveMember { pub offset: [f64; 3] }

    /// 🎯️ Checks the selected revision and its translated bounds before inserting the step.
    pub fn handle(payload: &MoveMember, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        use semio_s_artifact_process_process3d_kit::piece_actions::{is_piece, target_object};
        let invalid = || Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.member.move"), ctx.labels().member_move_invalid.as_str().to_owned());
        let [selected] = ctx.interaction.ids.as_slice() else { return Err(invalid()); };
        let input = target_object(selected);
        if !is_piece(doc.snapshot, input) { return Err(invalid()); }
        let step = ProcessStep { id: next_step_id(doc.operation()?, "0")?, label: ctx.labels().move_member.as_str().to_owned(), input: input.to_owned(),
            enabled: true, origin: None, measure: ProcessMeasure::MoveMember { offset: payload.offset } };
        let cursor = insert_step_index(doc.snapshot, &step, cfg.snapshot.resolved_up_to);
        let scene = process_working_scene_from_snapshot(doc.snapshot);
        move_member_bounds_at(&scene, cursor, &step.input, payload.offset).map_err(|_| invalid())?;
        insert_step_emit(doc.snapshot, cfg.snapshot, step)
    }
}
