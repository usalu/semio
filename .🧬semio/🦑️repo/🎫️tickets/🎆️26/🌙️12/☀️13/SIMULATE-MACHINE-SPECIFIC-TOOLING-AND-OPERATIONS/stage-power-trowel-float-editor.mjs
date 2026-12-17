import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",out=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,f){const p=root+part;const s=globalThis.powerTrowelPrefix?.get(p)??await Bun.file(p).text();out.push([p,s,f(s)])}
const commands=`
/// 🌀️ Commits a certified floated swath with explicit substrate and readiness witnesses.
pub mod add_power_trowel_float {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-power-trowel-float")]
 pub struct AddPowerTrowelFloat{pub machine_id:String,pub capability_id:String,pub start:[f64;3],pub finish:[f64;3],pub substrate_min:[f64;3],pub substrate_max:[f64;3],pub consolidated:bool,pub surface_ready:bool}
 pub fn handle(p:&AddPowerTrowelFloat,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.power-trowel.invalid"),if ctx.labels().is_de(){"Frischbeton, Verdichtung, Unterlage und Oberflächenbereitschaft prüfen."}else{"Check fresh concrete, consolidation, substrate and surface readiness."});
  if ctx.interaction.ids.len()!=1||!p.consolidated||!p.surface_ready{return Err(invalid())}
  crate::world::validate_position("addPowerTrowelFloat",p.start)?;crate::world::validate_position("addPowerTrowelFloat",p.finish)?;
  if ![p.substrate_min,p.substrate_max].into_iter().flatten().all(f64::is_finite){return Err(invalid())}
  let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::PowerTrowelFloat{..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);
  let ProcessMeasure::PowerTrowelFloat{substrate_min,substrate_max,consolidated,surface_ready,..}=&mut measure else{return Err(invalid())};(*substrate_min,*substrate_max,*consolidated,*surface_ready)=(p.substrate_min,p.substrate_max,p.consolidated,p.surface_ready);
  let mut step=ProcessStep{id:next_step_id(snapshot),label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};
  let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
  let(measure,plan)=semio_s_artifact_process_process3d_inferences::power_trowel_float_placement_at(&scene,cursor,&step.input,step.measure,p.start,p.finish).map_err(|_|invalid())?;
  let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::power_trowel_float_rule_context(&plan)));if blocks(&outcomes){return Err(invalid())}step.measure=measure;insert_step_emit(snapshot,cfg.snapshot,step)
 }
}
/// 🎯️ Arms a witnessed fresh surface and explicit supporting substrate.
pub mod arm_power_trowel_float {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-power-trowel-float")]
 pub struct ArmPowerTrowelFloat{pub machine_id:String,pub capability_id:String,pub substrate:[[f64;3];2],pub consolidated:bool,pub surface_ready:bool}
 pub fn handle(p:&ArmPowerTrowelFloat,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  if ctx.interaction.ids.len()!=1||!p.consolidated||!p.surface_ready||!(0..3).all(|i|p.substrate[0][i].is_finite()&&p.substrate[1][i].is_finite()&&p.substrate[0][i]<p.substrate[1][i])||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,MeasureRecipe::PowerTrowelFloat{..})){return Ok(Emit::default())}
  crate::world::place_capability::handle(&crate::world::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone()},doc,cfg,ctx)
 }
}
`;
await edit("🎮️commands/🪜️step/🦀️.rs",s=>{
 let a=s.split("\n").find(x=>x.includes("MeasureRecipe::ScrewGunDrive")&&x.includes("fixture-required"));assert(a);s=once(s,a,'        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PowerTrowelFloat { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.power-trowel.invalid"),if ctx.labels().is_de(){"Unterlage, Verdichtung und Oberflächenbereitschaft angeben."}else{"Specify substrate, consolidation and surface readiness."}));}\n'+a);
 const clip=s.split("\n").find(x=>x.includes("Floor saw passes require a new slab")&&x.includes("ClipboardError"));assert(clip);s=once(s,clip,clip+'\n        if copied.iter().any(|step|matches!(step.measure,ProcessMeasure::PowerTrowelFloat{..})){return Err(ClipboardError::ParseFailed("Floating requires new fresh-surface readiness".into()));}');
 let ro=" | ProcessMeasure::FloorSawCrosscut { .. }";s=once(s,ro," | ProcessMeasure::PowerTrowelFloat { .. }"+ro);
 return once(s,"/// 🔩️ Commits a certified piloted screw gun",commands+"\n/// 🔩️ Commits a certified piloted screw gun");
});
await edit("🎮️commands/🌍️world/🦀️.rs",s=>{const a="            if matches!(step.measure, ProcessMeasure::ScrewGunDrive { .. }) { return None; }";return once(s,a,a+"\n            if matches!(step.measure, ProcessMeasure::PowerTrowelFloat { .. }) { return None; }")});
await edit("🦀️.rs",s=>{
 s=once(s,"add_screw_gun_drive, arm_screw_gun_drive,","add_power_trowel_float, arm_power_trowel_float, add_screw_gun_drive, arm_screw_gun_drive,");
 let a='        "addScrewGunDrive" as "add-screw-gun-drive" => add_screw_gun_drive::AddScrewGunDrive,';
 s=once(s,a,'        "addPowerTrowelFloat" as "add-power-trowel-float" => add_power_trowel_float::AddPowerTrowelFloat,\n        "armPowerTrowelFloat" as "arm-power-trowel-float" => arm_power_trowel_float::ArmPowerTrowelFloat,\n'+a);
 a='            "addScrewGunDrive" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),';s=once(s,a,'            "addPowerTrowelFloat" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),\n            "armPowerTrowelFloat" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),\n'+a);
 let line=s.split("\n").find(x=>x.includes('.action_with(ActionDefinition::new("armScrewGunDrive"'));assert(line);
 s=once(s,line,line+'\n            .mutation_command("addPowerTrowelFloat", LocalizedLabel::native("Float Concrete Swath", "Betonstreifen glätten"), "document")\n            .action_with(ActionDefinition::new("armPowerTrowelFloat", LocalizedLabel::native("Set Floating Substrate", "Glättungsunterlage setzen"), ActionKind::View, "placement"))');
 const common=['ActionArgDef::text("machineId",LocalizedLabel::native("Machine","Maschine")).required()','ActionArgDef::text("capabilityId",LocalizedLabel::native("Capability","Fähigkeit")).required()','ActionArgDef::vector("substrateMin",LocalizedLabel::native("Substrate Minimum","Unterlage Minimum"),3).required()','ActionArgDef::vector("substrateMax",LocalizedLabel::native("Substrate Maximum","Unterlage Maximum"),3).required()','ActionArgDef::toggle("consolidated",LocalizedLabel::native("Consolidation Confirmed","Verdichtung bestätigt")).required()','ActionArgDef::toggle("surfaceReady",LocalizedLabel::native("Surface Readiness Confirmed","Oberflächenbereitschaft bestätigt")).required()'];
 line=s.split("\n").find(x=>x.includes('.action_args("armScrewGunDrive"'));assert(line);return once(s,line,line+'\n            .command_args("addPowerTrowelFloat", vec!['+[...common,'ActionArgDef::vector("start",LocalizedLabel::native("Start Point","Startpunkt"),3).required()','ActionArgDef::vector("finish",LocalizedLabel::native("Finish Point","Endpunkt"),3).required()'].join(",")+'])\n            .action_args("armPowerTrowelFloat", vec!['+common.join(",")+'])');
});
await edit("🪟️editor-impl/🦀️.rs",s=>{
 const a='            "addScrewGunDrive" => {';
 const block=`
            "addPowerTrowelFloat" | "armPowerTrowelFloat" => {
                let arm=action=="armPowerTrowelFloat";let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite()));
                let substrate=[point("substrateMin"),point("substrateMax")];let witness=|key:&str|field(key).and_then(DslValue::as_bool).unwrap_or(false);
                let machine_id=if arm{string_field("machineId").unwrap_or_default()}else{required_text(&["machineId"])?};let capability_id=if arm{string_field("capabilityId").unwrap_or_default()}else{required_text(&["capabilityId"])?};
                if arm{let valid=substrate.iter().all(Option::is_some);Ok(Process3dCommand::ArmPowerTrowelFloat(arm_power_trowel_float::ArmPowerTrowelFloat{machine_id,capability_id,substrate:[substrate[0].unwrap_or([0.0;3]),substrate[1].unwrap_or([0.0;3])],consolidated:valid&&witness("consolidated"),surface_ready:witness("surfaceReady")}))}
                else{let [Some(substrate_min),Some(substrate_max)]=substrate else{return Err(process3d_action_fault(action,"requires finite substrate corners"))};let (Some(start),Some(finish))=(point("start"),point("finish")) else{return Err(process3d_action_fault(action,"requires two finite points"))};if !witness("consolidated")||!witness("surfaceReady"){return Err(process3d_action_fault(action,"requires both surface witnesses"))}Ok(Process3dCommand::AddPowerTrowelFloat(add_power_trowel_float::AddPowerTrowelFloat{machine_id,capability_id,start,finish,substrate_min,substrate_max,consolidated:true,surface_ready:true}))}
            }
`;
 s=once(s,a,block+a);s=once(s,'| "armScrewGunDrive"','| "armPowerTrowelFloat" | "armScrewGunDrive"');
 const call=s.split("\n").find(x=>x.includes("workpiece::render_with_route_placement(")&&x.includes("view_state.locale"));return once(s,call,call.replace("view_state.locale","hover.trowel_fixture_for(selected_ids,doc,config.resolved_up_to), view_state.locale"));
});
await edit("🫧️transient/👆️placement/🦀️.rs",s=>{
 s=once(s,"    screw_gun_fixture: Option<[[[f64;3];2];2]>,","    trowel_fixture: Option<[[f64;3];2]>,\n    trowel_member: Option<String>,\n    trowel_signature: Option<String>,\n    screw_gun_fixture: Option<[[[f64;3];2];2]>,");
 s=once(s,"screw_gun_fixture, screw_gun_member, screw_gun_signature,","trowel_fixture, trowel_member, trowel_signature, screw_gun_fixture, screw_gun_member, screw_gun_signature,");
 const helper=`
    pub(super) fn trowel_fixture_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<&[[f64;3];2]>{
      let fixtures=self.fixtures.as_deref()?;if ids.len()!=1||fixtures.trowel_member.as_deref()!=ids.first().map(String::as_str){return None}
      let source=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);let(sig,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&source)?;
      let(machine,capability)=self.capability()?;let(_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);let fixture=fixtures.trowel_fixture.as_ref()?;
      if fixtures.trowel_signature.as_deref()!=Some(format!("{sig}:{cursor}:{source}:{settings:?}:{fixture:?}:true:true").as_str()){return None}Some(fixture)
    }
`;s=once(s,"    pub(super) fn screw_gun_fixture_for(",helper+"    pub(super) fn screw_gun_fixture_for(");
 let a=" | Process3dCommand::ArmScrewGunDrive(_)";assert.equal(s.split(a).length,3);s=s.replaceAll(a," | Process3dCommand::ArmPowerTrowelFloat(_)"+a);
 const arm=`
            Process3dCommand::ArmPowerTrowelFloat(target)=>{
              let candidate=(||{
               if !target.consolidated||!target.surface_ready||!(0..3).all(|i|target.substrate[0][i].is_finite()&&target.substrate[1][i].is_finite()&&target.substrate[0][i]<target.substrate[1][i]){return None}
               let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility{utility_id,window_id:addressed} if utility_id==chosen_utility&&addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
               let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();if !armed||ids.len()!=1{return None}
               let(_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id)?;if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PowerTrowelFloat{..}){return None}
               let source=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);let(sig,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&source)?;
               let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);Some(PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{trowel_fixture:Some(target.substrate),trowel_member:Some(ids[0].clone()),trowel_signature:Some(format!("{sig}:{cursor}:{source}:{settings:?}:{:?}:true:true",target.substrate)),..Default::default()})),..Default::default()})
              })();candidate.unwrap_or_else(||{let mut cleared=previous.clone();cleared.fixtures=None;cleared.anchor=None;cleared})
            }
`;s=once(s,"            Process3dCommand::ArmScrewGunDrive(target) => {",arm+"            Process3dCommand::ArmScrewGunDrive(target) => {");
 const pick=`
            Process3dCommand::WorldPointerDown(payload) if utility==chosen_utility && previous.anchor.is_none() && previous.capability().and_then(|(m,c)|semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,m,c)).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PowerTrowelFloat{..}))=>{
                let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();
                if previous.trowel_fixture_for(ids,input.snapshot,input.config.resolved_up_to).is_none()||!payload.position.into_iter().all(f64::is_finite){return Ok(ArtifactCommandWorkStep::Complete(emit))}
                PlacementHover{anchor:Some(payload.position),position:Some(payload.position),..previous.clone()}
            }
`;return once(s,"            Process3dCommand::WorldPointerDown(_) if utility == chosen_utility && emit.artifact_mutations.is_empty() => {",pick+"            Process3dCommand::WorldPointerDown(_) if utility == chosen_utility && emit.artifact_mutations.is_empty() => {");
});
await edit("🧵️retained-commands/🦀️.rs",s=>{
 let a='    "addScrewGunDrive",';s=once(s,a,'    "addPowerTrowelFloat",\n    "armPowerTrowelFloat",\n'+a);
 a=s.split("\n").find(x=>x.includes('tool_id: "armScrewGunDrive"'));s=once(s,a,a+'\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "armPowerTrowelFloat", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "addPowerTrowelFloat", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },');
 a=s.split("\n").find(x=>x.includes("MeasureRecipe::ScrewGunDrive")&&x.includes("find_capability"));
 const b=`
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PowerTrowelFloat { .. })) {
                let Some(substrate)=hover.trowel_fixture_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};
                let Some(start)=hover.anchor() else{return Ok(Emit::default());};
                let command=step::add_power_trowel_float::AddPowerTrowelFloat{machine_id:machine.into(),capability_id:capability.into(),start,finish:payload.position,substrate_min:substrate[0],substrate_max:substrate[1],consolidated:true,surface_ready:true};
                let Ok(mut emit)=step::add_power_trowel_float::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
`;return once(s,a,b+a);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",s=>{
 const call=s.split("\n").find(x=>x.includes("granularity, position, chosen,")&&x.includes(", locale)"));s=once(s,call,call.replace(", locale)",", None, locale)"));
 const sig=s.split("\n").find(x=>x.startsWith("pub fn render_with_route_placement("));s=once(s,sig,sig.replace(", locale: semio_plugin::Locale)",", trowel_fixture: Option<&[[f64;3];2]>, locale: semio_plugin::Locale)"));
 const ghost=`
    let trowel_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PowerTrowelFloat{..})).and_then(|assessment|{
       let Some(substrate)=trowel_fixture else{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None};
       if selected_ids.len()!=1{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;return None}
       let start=anchor?;let finish=position?;let mut measure=assessment.measure.clone();
       let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PowerTrowelFloat{substrate_min,substrate_max,consolidated,surface_ready,..}=&mut measure else{return None};(*substrate_min,*substrate_max,*consolidated,*surface_ready)=(substrate[0],substrate[1],true,true);
       let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);
       let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
       let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
       match semio_s_artifact_process_process3d_inferences::power_trowel_float_placement_at(&scene,cursor,&input,measure,start,finish){
        Ok((measure,plan))=>{assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::power_trowel_float_rule_context(&plan)));let ghost=placement::power_trowel_float_ghost_json(&plan,&measure,assessment.preview.state.slug());assessment.measure=measure;Some(ghost)},
        Err(_)=>{assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;None}
       }
    });
`;s=once(s,"    let screw_gun_ghost=assessment.as_mut().filter(",ghost+"    let screw_gun_ghost=assessment.as_mut().filter(");
 s=once(s,".or(screw_gun_ghost)",".or(trowel_ghost).or(screw_gun_ghost)");
 const z="    let Some(mut message) = active_tool else { return Ok(surface); };";return once(s,z,z+'\n    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PowerTrowelFloat { .. })) { message.push_str(if labels.is_de(){" · Unterlage und Oberflächenbereitschaft bestätigen, dann Start und Ende wählen"}else{" · confirm substrate and readiness, then choose start and finish"}); }');
});
await edit("🎮️commands/🔎️inspector/🦀️.rs",s=>{const a="ProcessMeasure::ScrewGunDrive { .. }";assert(s.includes(a));return s.replaceAll(a,a+" | ProcessMeasure::PowerTrowelFloat { .. }")});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",s=>{for(const kind of ["ProcessMeasure","MeasureRecipe"]){const a=kind+"::ScrewGunDrive { .. }";assert(s.includes(a));s=s.replaceAll(a,a+" | "+kind+"::PowerTrowelFloat { .. }")}return s});
await edit("🧪️tests/🪧️pane-smoke-target/🪜️composition/🦀️.rs",s=>{const a="ProcessMeasure::ScrewGunDrive { .. }";return once(s,a,a+" | ProcessMeasure::PowerTrowelFloat { .. }")});
await edit("🫧️transient/👆️placement/🧬️schema/🔣️.json",s=>{let doc=JSON.parse(s),fields=doc.$defs.PlacementFixtures.properties;for(const k of ["trowelFixture","trowelMember","trowelSignature"])assert(!Object.hasOwn(fields,k),k);fields.trowelFixture={anyOf:[{type:'null'},{$ref:'#/$defs/Span3'}]};fields.trowelMember={type:['string','null']};fields.trowelSignature={type:['string','null']};assert.equal(doc.$defs.PlacementFixtures.additionalProperties,false);return JSON.stringify(doc,null,2)+'\n'});
export const plannedEdits=out;assert(!Bun.argv.includes("--apply"));console.log("Power trowel two-pick, witness, preview and Escape-compatible state staged.");
