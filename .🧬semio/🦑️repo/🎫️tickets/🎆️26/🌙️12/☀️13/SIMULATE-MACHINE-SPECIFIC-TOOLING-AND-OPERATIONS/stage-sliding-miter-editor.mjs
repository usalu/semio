import assert from "node:assert/strict";import {readFile} from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",row=JSON.parse(await readFile(import.meta.dir+"/sliding-miter-cut.json","utf8")).cases[0],fields=Object.keys(row.tool).filter(k=>!["feedStart","feedEnd"].includes(k)).map(k=>k.replace(/[A-Z]/g,c=>"_"+c.toLowerCase())),names=fields.join(","),edits=[],once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};
async function edit(part,fn){let path=root+part,before=await readFile(path,"utf8");edits.push([path,before,fn(before)]);}
const previewPath=root+"🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🪚️sliding-miter-preview/🦀️.rs";assert(!(await Bun.file(previewPath).exists()));let helper=await readFile(import.meta.dir+"/sliding-miter-preview.rs","utf8");helper=once(helper,"use super::{MiterCut,MiterPlan,MiterTool};","use semio_s_artifact_process_process3d_inferences::sliding_miter::{MiterCut,MiterPlan,MiterTool};");edits.push([previewPath,null,helper]);
await edit("🎮️commands/🪜️step/🦀️.rs",t=>{
 const sig="    pub fn handle_on(payload: &AddStep, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx, input: String) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {";
 t=once(t,sig,sig+"\n        handle_on_angle(payload,doc,cfg,ctx,input,None)\n    }\n\n    pub(crate) fn handle_on_angle(payload:&AddStep,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,input:String,angle_override:Option<f64>)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {");
 let a='        let circular = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CircularCrosscut { .. });';
 t=once(t,a,a+'\n        let miter=matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::SlidingMiter { .. });\n        if miter && payload.position.is_none(){return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.sliding-miter.station-required"),ctx.labels().sliding_miter_pick.as_str().to_owned()));}');
 t=once(t,'if !twist && !dado && !horizontal_band && !chain && !wire && !cold_saw && !rip && !circular && !matches!','if !twist && !dado && !horizontal_band && !chain && !wire && !cold_saw && !rip && !circular && !miter && !matches!');
 a='        if rip {\n            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);';
 const branch=`        if miter {
            let angle=angle_override.or_else(||capability.parameters.iter().find(|p|p.id=="miterAngle").map(|p|p.value)).ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.sliding-miter.angle-required"),ctx.labels().sliding_miter_invalid.as_str().to_owned()))?;
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("sliding miter requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::sliding_miter_placement_at(&scene,cursor,&step.input,step.measure,position,angle).map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.sliding-miter.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::sliding_miter_rule_context(&plan);let mut outcomes=parameter_range_outcomes(&capability);outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes){outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.sliding-miter.stock-limit"),outcome_reason(&outcomes,locale)));}
            step.measure=measure;
        }
`;t=once(t,a,branch+a);
 a=" | ProcessMeasure::CircularCrosscut { .. } => None,";t=once(t,a," | ProcessMeasure::CircularCrosscut { .. } | ProcessMeasure::SlidingMiter { .. } => None,");
 const refusal=t.split("\n").find(x=>x.includes("if copied.iter().any")&&x.includes("CircularCrosscut"));t=once(t,refusal,refusal+'\n        if copied.iter().any(|step|matches!(step.measure,ProcessMeasure::SlidingMiter { .. })){return Err(ClipboardError::ParseFailed("Sliding miter cuts must be authored on the selected timber".into()));}');
 a="/// 🪚️ Authors one selected-stock table rip.";if(!t.includes(a))a="pub mod add_table_rip {";
 const direct=`/// 🪚️ Authors an explicit miter angle on the selected timber.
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

`;return once(t,a,direct+a);
});
await edit("🎮️commands/🌍️world/🦀️.rs",t=>{
 t=once(t," | ProcessMeasure::CircularCrosscut { .. }) { return Some(step); }"," | ProcessMeasure::CircularCrosscut { .. } | ProcessMeasure::SlidingMiter { .. }) { return Some(step); }");
 let a="            if matches!(step.measure, ProcessMeasure::TableRip { .. }) {";
 const b=`            if matches!(step.measure,ProcessMeasure::SlidingMiter { .. }){
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,sliding_miter_placement_at,sliding_miter_rule_context};
                let origin=step.origin.as_ref()?;let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let angle=capability.parameters.iter().find(|p|p.id=="miterAngle")?.value;
                let (measure,plan)=sliding_miter_placement_at(&scene,cursor,&step.input,step.measure,payload.position,angle).ok()?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&sliding_miter_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
`;return once(t,a,b+a);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",t=>{
 t=once(t," | ProcessMeasure::CircularCrosscut { .. }) { None } else {"," | ProcessMeasure::CircularCrosscut { .. } | ProcessMeasure::SlidingMiter { .. }) { None } else {");
 t=once(t," | MeasureRecipe::CircularCrosscut { .. }) {"," | MeasureRecipe::CircularCrosscut { .. } | MeasureRecipe::SlidingMiter { .. }) {");
 t=once(t," | ProcessMeasure::CircularCrosscut { .. } => return None,"," | ProcessMeasure::CircularCrosscut { .. } | ProcessMeasure::SlidingMiter { .. } => return None,");
 let a='        ProcessMeasure::CircularCrosscut {radius,kerf,travel,..} =>';let i=t.indexOf(a);assert(i>=0);t=t.slice(0,i)+'        ProcessMeasure::SlidingMiter {radius,kerf,slide_travel,..} => Some([*radius,*kerf,*slide_travel]),\n'+t.slice(i);
 a='#[path = "🪚️circular-preview/🦀️.rs"]';
 const b=`#[path = "🪚️sliding-miter-preview/🦀️.rs"]
mod sliding_miter_preview;

/// 🪚️ Fits the selected live timber at the explicitly configured miter angle.
pub fn selected_sliding_miter(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3],angle:f64)->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::sliding_miter::MiterPlan)>{
 use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
 let scene=process_working_scene_from_snapshot(snapshot);let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
 let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
 semio_s_artifact_process_process3d_inferences::sliding_miter_placement_at(&scene,cursor,&input,measure,position,angle).ok()
}
/// 🖼️ Encodes blade stations and physical fixture motion bounds.
pub fn sliding_miter_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::sliding_miter::MiterPlan,measure:&ProcessMeasure,state:&str)->Option<String>{
 use semio_s_artifact_process_process3d_inferences::sliding_miter::{MiterCut,MiterTool};
 let ProcessMeasure::SlidingMiter {${names},station,fence,angle,feed}=measure else{return None};
 let tool=MiterTool{${fields.map(x=>x+':*'+x).join(',')},feed_start:feed[0],feed_end:feed[1]};let cut=MiterCut{station:*station,fence:*fence,angle:*angle};
 let segments=sliding_miter_preview::miter_preview(plan,tool,cut)?;let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
 let objects=segments.into_iter().map(|segment|DslValue::object([("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(segment.role.into())),("state".into(),DslValue::String(state.into())),("from".into(),point(segment.from)),("to".into(),point(segment.to))])).collect();
 Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}

`;return once(t,a,b+a);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",t=>{const a='    let circular_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CircularCrosscut { .. })).and_then(|assessment| {';
 const b=`    let miter_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SlidingMiter { .. })).and_then(|assessment| {
        let angle=assessment.capability.parameters.iter().find(|p|p.id=="miterAngle").map(|p|p.value)?;
        match placement::selected_sliding_miter(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?,angle) {
            Some((measure,plan)) => {assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::sliding_miter_rule_context(&plan)));let duration=&assessment.capability.duration;assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;assessment.measure=measure;placement::sliding_miter_ghost_json(&plan,&assessment.measure,assessment.preview.state.slug())}
            None => {use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {rule_id:"sliding-miter".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,message:CatalogText::new("Choose a clear miter on certified timber.","Einen freien Gehrungsschnitt auf geprüftem Holz wählen.")});None}
        }
    });
`;t=once(t,a,b+a);return once(t,".or(circular_ghost)",".or(miter_ghost).or(circular_ghost)");});
await edit("🗣️terminology/🦀️.rs",t=>{const a='        circular_crosscut: native_en';let i=t.indexOf(a);assert(i>=0);t=t.slice(0,i)+'        sliding_miter: native_en "Sliding Miter", native_de "Zugkappschnitt", reuse_en "Sliding Miter", reuse_de "Zugkappschnitt";\n        sliding_miter_pick: native_en "Choose a miter station on timber", native_de "Gehrungsstelle auf Holz wählen", reuse_en "Choose a miter station on timber", reuse_de "Gehrungsstelle auf Holz wählen";\n        sliding_miter_invalid: native_en "Choose a clear miter on timber", native_de "Einen freien Gehrungsschnitt auf Holz wählen", reuse_en "Choose a clear miter on timber", reuse_de "Einen freien Gehrungsschnitt auf Holz wählen";\n'+t.slice(i);
 let b='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CircularCrosscut { .. } => "scissors",';t=once(t,b,b+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SlidingMiter { .. } => "scissors",');b='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CircularCrosscut { .. } => labels.circular_crosscut,';return once(t,b,b+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SlidingMiter { .. } => labels.sliding_miter,');});
await edit("🦀️.rs",t=>{t=once(t,"use step::{add_table_rip,","use step::{add_sliding_miter, add_table_rip,");
 let a='        "addTableRip" as "add-table-rip" => add_table_rip::AddTableRip,';t=once(t,a,a+'\n        "addSlidingMiter" as "add-sliding-miter" => add_sliding_miter::AddSlidingMiter,');
 a='            "addTableRip" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),';t=once(t,a,a+'\n            "addSlidingMiter" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),');
 a='            .command(internal_command("addTableRip", LocalizedLabel::native("Add Table Rip", "Tischsägen-Längsschnitt hinzufügen"), "document", ActionKind::Mutation))';t=once(t,a,a+'\n            .command(internal_command("addSlidingMiter", LocalizedLabel::native("Add Sliding Miter", "Zugkappschnitt hinzufügen"), "document", ActionKind::Mutation))');
 a='            .command_args("addTableRip", vec![';t=once(t,a,`            .command_args("addSlidingMiter", vec![
                ActionArgDef::text("machineId",LocalizedLabel::native("Machine","Maschine")).required(),
                ActionArgDef::text("capabilityId",LocalizedLabel::native("Capability","Fähigkeit")).required(),
                ActionArgDef::vector("position",LocalizedLabel::native("Cut Station","Trennstelle"),3).required(),
                ActionArgDef::number("angle",LocalizedLabel::native("Miter Angle","Gehrungswinkel")).required(),
            ])
`+a);
 a='            .action_describe("addTableRip",';return once(t,a,'            .action_describe("addSlidingMiter", LocalizedLabel::native("Crosscuts certified timber at the selected miter angle.","Trennt geprüftes Holz im gewählten Gehrungswinkel."))\n'+a);});
await edit("🧵️retained-commands/🦀️.rs",t=>{let a='    "addTableRip",';t=once(t,a,a+'\n    "addSlidingMiter",');a=t.split("\n").find(l=>l.includes('ArtifactToolPublicationContract { tool_id: "addTableRip"'));return once(t,a,a+'\n'+a.replaceAll("addTableRip","addSlidingMiter"));});
await edit("🪟️editor-impl/🦀️.rs",t=>{const a='            "addTableRip" => Ok(';let i=t.indexOf(a);assert(i>=0);return t.slice(0,i)+'            "addSlidingMiter" => Ok(Process3dCommand::AddSlidingMiter(add_sliding_miter::AddSlidingMiter {machine_id:required_text(&["machineId"])?,capability_id:required_text(&["capabilityId"])?,position:position()?,angle:required_number("angle")?})),\n'+t.slice(i);});
for(const [path,,after] of edits){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
assert(!Bun.argv.includes("--apply"));export const plannedEdits=edits;console.log("Sliding miter angle entry, pointer and physical ghost staged.");
