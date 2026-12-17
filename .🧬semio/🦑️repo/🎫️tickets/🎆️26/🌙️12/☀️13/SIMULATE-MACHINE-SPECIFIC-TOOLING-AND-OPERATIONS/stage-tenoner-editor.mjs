import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",edits=[],pairs=["bed","fence","clamp","guard","headOne","headTwo","headThree","headFour"],snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
async function edit(part,fn){let p=root+part,b=globalThis.tenonerCenteredPrefix?.get(p)??await Bun.file(p).text();edits.push([p,b,fn(b)])}
const assignments=pairs.map((n,i)=>"(*"+snake(n)+"_min,*"+snake(n)+"_max)=(p.fixture["+i+"][0],p.fixture["+i+"][1]);").join("");
const pattern=pairs.flatMap(n=>[snake(n)+"_min",snake(n)+"_max"]).join(",");
const commands=`
/// 🪚️ Commits a certified centered tenon with an explicit guarded machine setup.
pub mod add_tenoner_centered {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe,process_working_scene_from_snapshot};
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="add-tenoner-centered")]
 pub struct AddTenonerCentered{pub machine_id:String,pub capability_id:String,pub position:[f64;3],pub feed:f64,pub fixture:Box<[[[f64;3];2];8]>}
 pub fn handle(p:&AddTenonerCentered,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  let invalid=||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.tenoner.invalid"),if ctx.labels().is_de(){"Holz, vier Fräsköpfe, Schutz und Aufspannung prüfen."}else{"Check timber, four cutter heads, guard and fixture."});
  if ctx.interaction.ids.len()!=1||!p.feed.is_finite()||p.feed<=0.0||!p.fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i])){return Err(invalid())}
  crate::world::validate_position("addTenonerCentered",p.position)?;
  let snapshot=doc.snapshot;let(machine,capability)=find_capability(&snapshot.workshop,&p.machine_id,&p.capability_id).ok_or_else(invalid)?;if !matches!(capability.recipe,MeasureRecipe::TenonerCentered{..}){return Err(invalid())}
  let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,&ctx.interaction.ids);let mut measure=measure_for_capability(capability,None);
  let ProcessMeasure::TenonerCentered{feed,${pattern},..}=&mut measure else{return Err(invalid())};*feed=p.feed;${assignments}
  let mut step=ProcessStep{id:next_step_id(snapshot),label:capability.label.resolve(ctx.locale()).to_owned(),input,enabled:true,origin:Some(StepOrigin{machine_id:machine.id.clone(),capability_id:capability.id.clone()}),measure};
  let scene=process_working_scene_from_snapshot(snapshot);let cursor=insert_step_index(snapshot,&step,cfg.snapshot.resolved_up_to);
  let(measure,plan)=semio_s_artifact_process_process3d_inferences::tenoner_placement_at(&scene,cursor,&step.input,step.measure,p.position).map_err(|_|invalid())?;
  let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&semio_s_artifact_process_process3d_inferences::tenoner_rule_context(&plan)));if blocks(&outcomes){return Err(invalid())}step.measure=measure;insert_step_emit(snapshot,cfg.snapshot,step)
 }
}
/// 🎯️ Arms a witnessed tenoner fixture on the selected timber.
pub mod arm_tenoner_centered {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe;
 #[derive(Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
 #[dsl(keyword="arm-tenoner-centered")]
 pub struct ArmTenonerCentered{pub machine_id:String,pub capability_id:String,pub feed:f64,pub fixture:Box<[[[f64;3];2];8]>}
 pub fn handle(p:&ArmTenonerCentered,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault>{
  if ctx.interaction.ids.len()!=1||!p.feed.is_finite()||p.feed<=0.0||!p.fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i]))||!find_capability(&doc.snapshot.workshop,&p.machine_id,&p.capability_id).is_some_and(|(_,c)|matches!(c.recipe,MeasureRecipe::TenonerCentered{..})){return Ok(Emit::default())}
  crate::world::place_capability::handle(&crate::world::place_capability::PlaceCapability{machine_id:p.machine_id.clone(),capability_id:p.capability_id.clone()},doc,cfg,ctx)
 }
}
`;
await edit("🎮️commands/🪜️step/🦀️.rs",s=>{let line=s.split("\n").find(x=>x.includes("MeasureRecipe::ScrewGunDrive")&&x.includes("fixture-required"));s=once(s,line,'        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::TenonerCentered { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.tenoner.invalid"),if ctx.labels().is_de(){"Fräsköpfe, Schutz und Aufspannung angeben."}else{"Specify cutter heads, guard and fixture."}));}\n'+line);
let clip=s.split("\n").find(x=>x.includes("Floor saw passes require a new slab")&&x.includes("ClipboardError"));s=once(s,clip,clip+'\n        if copied.iter().any(|step|matches!(step.measure,ProcessMeasure::TenonerCentered{..})){return Err(ClipboardError::ParseFailed("Tenoner requires a new timber and fixture".into()));}');
s=once(s," | ProcessMeasure::FloorSawCrosscut { .. }"," | ProcessMeasure::TenonerCentered { .. } | ProcessMeasure::FloorSawCrosscut { .. }");return once(s,"/// 🔩️ Commits a certified piloted screw gun",commands+"\n/// 🔩️ Commits a certified piloted screw gun")});
await edit("🎮️commands/🌍️world/🦀️.rs",s=>{let a="            if matches!(step.measure, ProcessMeasure::ScrewGunDrive { .. }) { return None; }";return once(s,a,a+"\n            if matches!(step.measure, ProcessMeasure::TenonerCentered { .. }) { return None; }")});
await edit("🎮️commands/🔎️inspector/🦀️.rs",s=>{let a=" | ProcessMeasure::PocketJigDrill { .. }";assert.equal(s.split(a).length,4);return s.replaceAll(a,a+" | ProcessMeasure::TenonerCentered { .. }")});
await edit("🦀️.rs",s=>{
 s=once(s,"add_screw_gun_drive, arm_screw_gun_drive,","add_tenoner_centered, arm_tenoner_centered, add_screw_gun_drive, arm_screw_gun_drive,");
 let a='        "addScrewGunDrive" as "add-screw-gun-drive" => add_screw_gun_drive::AddScrewGunDrive,';
 s=once(s,a,'        "addTenonerCentered" as "add-tenoner-centered" => add_tenoner_centered::AddTenonerCentered,\n        "armTenonerCentered" as "arm-tenoner-centered" => arm_tenoner_centered::ArmTenonerCentered,\n'+a);
 a='            "addScrewGunDrive" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),';s=once(s,a,'            "addTenonerCentered" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),\n            "armTenonerCentered" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),\n'+a);
 let line=s.split("\n").find(x=>x.includes('.action_with(ActionDefinition::new("armScrewGunDrive"'));s=once(s,line,line+'\n            .mutation_command("addTenonerCentered", LocalizedLabel::native("Cut Centered Tenon", "Mittigen Zapfen schneiden"), "document")\n            .action_with(ActionDefinition::new("armTenonerCentered", LocalizedLabel::native("Set Tenoner Fixture", "Zapfenfräsvorrichtung setzen"), ActionKind::View, "placement"))');
 const common=['ActionArgDef::text("machineId",LocalizedLabel::native("Machine","Maschine")).required()','ActionArgDef::text("capabilityId",LocalizedLabel::native("Capability","Fähigkeit")).required()','ActionArgDef::number("feed",LocalizedLabel::native("Feed","Vorschub")).required()',...pairs.flatMap((n,i)=>["Min","Max"].map(k=>'ActionArgDef::vector("'+n+k+'",LocalizedLabel::native("'+["Bed","Fence","Clamp","Guard","Cutter head one","Cutter head two","Cutter head three","Cutter head four"][i]+' '+(k==="Min"?"minimum":"maximum")+'","'+["Bett","Anschlag","Spannung","Schutz","Fräskopf eins","Fräskopf zwei","Fräskopf drei","Fräskopf vier"][i]+' '+(k==="Min"?"Minimum":"Maximum")+'"),3).required()'))];
 line=s.split("\n").find(x=>x.includes('.action_args("armScrewGunDrive"'));return once(s,line,line+'\n            .command_args("addTenonerCentered", vec!['+[...common,'ActionArgDef::vector("position",LocalizedLabel::native("Selected Timber End","Gewähltes Holzende"),3).required()'].join(",")+'])\n            .action_args("armTenonerCentered", vec!['+common.join(",")+'])');
});
await edit("🪟️editor-impl/🦀️.rs",s=>{
 let a='            "addScrewGunDrive" => {';
 let decl=pairs.flatMap(n=>["Min","Max"].map(k=>'point("'+n+k+'")')).join(",");
 let rows=pairs.map((n,i)=>'[fixture['+(2*i)+'].unwrap_or([0.0;3]),fixture['+(2*i+1)+'].unwrap_or([0.0;3])]').join(",");
 let block=`
            "addTenonerCentered" | "armTenonerCentered" => {
              let arm=action=="armTenonerCentered";let point=|key:&str|vec3_field(key).filter(|p|p.iter().all(|v|v.is_finite()));let fixture=[${decl}];
              let machine_id=if arm{string_field("machineId").unwrap_or_default()}else{required_text(&["machineId"])?};let capability_id=if arm{string_field("capabilityId").unwrap_or_default()}else{required_text(&["capabilityId"])?};
              let feed=field("feed").and_then(DslValue::as_f64).unwrap_or(0.0);let valid=fixture.iter().all(Option::is_some)&&feed.is_finite()&&feed>0.0;
              if !arm&&!valid{return Err(process3d_action_fault(action,"requires finite feed and all fixture corners"))}
              let fixture=[${rows}];
              if arm{Ok(Process3dCommand::ArmTenonerCentered(arm_tenoner_centered::ArmTenonerCentered{machine_id,capability_id,feed:if valid{feed}else{0.0},fixture:Box::new(fixture)}))}
              else{Ok(Process3dCommand::AddTenonerCentered(add_tenoner_centered::AddTenonerCentered{machine_id,capability_id,position:position()?,feed,fixture:Box::new(fixture)}))}
            }
`;
 s=once(s,a,block+a);return once(s,'| "armScrewGunDrive"','| "armTenonerCentered" | "armScrewGunDrive"');
});
export const plannedEdits=edits;console.log("Tenoner explicit machine actions and strict direct command staged.");
