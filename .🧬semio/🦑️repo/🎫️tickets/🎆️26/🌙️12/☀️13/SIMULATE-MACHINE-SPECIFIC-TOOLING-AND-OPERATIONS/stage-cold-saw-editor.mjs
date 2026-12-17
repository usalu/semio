import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
export const plannedEdits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};
async function edit(part,fn){const file=root+part,before=await readFile(file,"utf8"),after=fn(before);assert.notEqual(before,after);plannedEdits.push([file,before,after]);}
const helperPath=root+"🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🪚️cold-preview/🦀️.rs";assert(!(await Bun.file(helperPath).exists()));
let helper=await readFile(import.meta.dir+"/cold-saw-preview.rs","utf8");
helper=once(helper,"use super::ColdSawPlan;","use semio_s_artifact_process_process3d_inferences::cold_saw::ColdSawPlan;");plannedEdits.push([helperPath,null,helper]);
await edit("🎮️commands/🪜️step/🦀️.rs",t=>{
 const a='        let chain = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ChainBarCrosscut { .. });';
 t=once(t,a,a+'\n        let cold_saw = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ColdSawCrosscut { .. });\n        if cold_saw && payload.position.is_none() {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.cold-saw.station-required"),ctx.labels().cold_saw_pick.as_str().to_owned()));}');
 t=once(t,'if !twist && !dado && !horizontal_band && !chain && !wire && !matches!', 'if !twist && !dado && !horizontal_band && !chain && !wire && !cold_saw && !matches!');
 const pos='        if chain {\n            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);';
 const branch=`        if cold_saw {
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("cold saw requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::cold_saw_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.cold-saw.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::cold_saw_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.cold-saw.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
`;
 t=once(t,pos,branch+pos);
 t=once(t,' | ProcessMeasure::DiamondWireCrosscut { .. } => None,',' | ProcessMeasure::DiamondWireCrosscut { .. } | ProcessMeasure::ColdSawCrosscut { .. } => None,');
 const refusal='        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::ChainBarCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Chain crosscuts must be authored on the selected stock".into())); }';
 return once(t,refusal,refusal+'\n        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::ColdSawCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Cold saw crosscuts must be authored on the selected steel stock".into())); }');
});
await edit("🎮️commands/🌍️world/🦀️.rs",t=>{
 t=once(t,' | ProcessMeasure::DiamondWireCrosscut { .. }) { return Some(step); }',' | ProcessMeasure::DiamondWireCrosscut { .. } | ProcessMeasure::ColdSawCrosscut { .. }) { return Some(step); }');
 const pos='            if matches!(step.measure, ProcessMeasure::ChainBarCrosscut { .. }) {';
 const branch=`            if matches!(step.measure, ProcessMeasure::ColdSawCrosscut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,cold_saw_placement_at,cold_saw_rule_context};
                let (measure,plan)=cold_saw_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&cold_saw_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
`;
 return once(t,pos,branch+pos);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",t=>{
 t=once(t,' | ProcessMeasure::DiamondWireCrosscut { .. }) { None } else {',' | ProcessMeasure::DiamondWireCrosscut { .. } | ProcessMeasure::ColdSawCrosscut { .. }) { None } else {');
 t=once(t,' | MeasureRecipe::DiamondWireCrosscut { .. }) {',' | MeasureRecipe::DiamondWireCrosscut { .. } | MeasureRecipe::ColdSawCrosscut { .. }) {');
 const dim='        ProcessMeasure::ChainBarCrosscut {kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle,..} =>';let i=t.indexOf(dim);assert(i>=0);
 t=t.slice(0,i)+`        ProcessMeasure::ColdSawCrosscut {blade_radius,kerf,arm_length,..} => Some([*blade_radius,*kerf,*arm_length]),
`+t.slice(i);
 t=once(t,' | ProcessMeasure::DiamondWireCrosscut { .. } => return None,',' | ProcessMeasure::DiamondWireCrosscut { .. } | ProcessMeasure::ColdSawCrosscut { .. } => return None,');
 const a='#[path = "⛓️chain-preview/🦀️.rs"]';
 const b=`#[path = "🪚️cold-preview/🦀️.rs"]
mod cold_preview;

/// 🪚️ Fits the installed pivoting saw to the selected live bar.
pub fn selected_cold_saw(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::cold_saw::ColdSawPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene=process_working_scene_from_snapshot(snapshot);
    let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
    let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::cold_saw_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 🖼️ Encodes the pivoting blade and separate safeguarded machine bounds.
pub fn cold_saw_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::cold_saw::ColdSawPlan,measure:&ProcessMeasure,state:&str)->Option<String> {
    let ProcessMeasure::ColdSawCrosscut {blade_radius,kerf,..}=measure else{return None;};
    let segments=cold_preview::cold_saw_preview_segments(plan,*blade_radius,*kerf)?;
    let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|segment|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(segment.role.into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(segment.from)),("to".into(),point(segment.to)),
    ])).collect();
    Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}

`;
 return once(t,a,b+a);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",t=>{
 const a='    let chain_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. })).and_then(|assessment| {';
 const b=`    let cold_saw_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ColdSawCrosscut { .. })).and_then(|assessment| {
        match placement::selected_cold_saw(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::cold_saw_rule_context(&plan)));
                let duration=&assessment.capability.duration;assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;
                assessment.measure=measure;placement::cold_saw_ghost_json(&plan,&assessment.measure,assessment.preview.state.slug())
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"cold-saw-crosscut".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear square cut on a clamped mild-steel bar.","Eine freie rechtwinklige Trennstelle auf einem gespannten Baustahlprofil wählen."),
                });
                None
            }
        }
    });
`;
 t=once(t,a,b+a);return once(t,'.or(chain_ghost).or(horizontal_band_ghost)','.or(cold_saw_ghost).or(chain_ghost).or(horizontal_band_ghost)');
});
await edit("🗣️terminology/🦀️.rs",t=>{
 const a='        chain_crosscut: native_en';let i=t.indexOf(a);assert(i>=0);
 t=t.slice(0,i)+`        cold_saw_crosscut: native_en "Cold Saw Crosscut", native_de "Kaltkreissägetrennschnitt", reuse_en "Cold Saw Crosscut", reuse_de "Kaltkreissägetrennschnitt";
        cold_saw_pick: native_en "Choose a square cut station on mild steel", native_de "Rechtwinklige Trennstelle auf Baustahl wählen", reuse_en "Choose a square cut station on mild steel", reuse_de "Rechtwinklige Trennstelle auf Baustahl wählen";
`+t.slice(i);
 let b='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. } => "scissors",';
 t=once(t,b,b+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ColdSawCrosscut { .. } => "scissors",');
 b='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. } => labels.chain_crosscut,';
 return once(t,b,b+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ColdSawCrosscut { .. } => labels.cold_saw_crosscut,');
});
for(const [path,,after] of plannedEdits){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
console.log("Cold saw editor, selected station and physical preview staged across "+plannedEdits.length+" files; no production writes.");
