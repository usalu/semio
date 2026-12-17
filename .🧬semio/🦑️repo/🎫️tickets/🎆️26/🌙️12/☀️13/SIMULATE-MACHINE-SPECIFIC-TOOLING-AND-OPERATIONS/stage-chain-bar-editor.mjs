import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
export const plannedEdits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};
async function edit(part,fn){const file=root+part,before=await readFile(file,"utf8"),after=fn(before);assert.notEqual(before,after);plannedEdits.push([file,before,after]);}
const helperPath=root+"🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/⛓️chain-preview/🦀️.rs";
assert(!(await Bun.file(helperPath).exists()));
let helper=await readFile(import.meta.dir+"/chain-saw-preview.rs","utf8");
helper=once(helper,"use super::{ChainFamily, ChainPlan, ChainTool};","use semio_s_artifact_process_process3d_inferences::chain_bar::{ChainFamily, ChainPlan, ChainTool};");
plannedEdits.push([helperPath,null,helper]);
await edit("🎮️commands/🪜️step/🦀️.rs",t=>{
 const a='        let horizontal_band = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::HorizontalBandCrosscut { .. });';
 t=once(t,a,a+'\n        let chain = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ChainBarCrosscut { .. });\n        if chain && payload.position.is_none() {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.chain.station-required"),ctx.labels().chain_pick.as_str().to_owned()));}');
 t=once(t,'if !twist && !dado && !horizontal_band && !matches!', 'if !twist && !dado && !horizontal_band && !chain && !matches!');
 const pos='        if horizontal_band {\n            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);';
 const branch=`        if chain {
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("chain crosscut requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::chain_crosscut_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.chain.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::chain_crosscut_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);
            outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.chain.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
`;
 t=once(t,pos,branch+pos);
 t=once(t,' | ProcessMeasure::HorizontalBandCrosscut { .. } => None,',' | ProcessMeasure::HorizontalBandCrosscut { .. } | ProcessMeasure::ChainBarCrosscut { .. } => None,');
 const refusal='        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::HorizontalBandCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Band saw crosscuts must be authored on the selected metal bar".into())); }';
 return once(t,refusal,refusal+'\n        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::ChainBarCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Chain crosscuts must be authored on the selected stock".into())); }');
});
await edit("🎮️commands/🌍️world/🦀️.rs",t=>{
 const a=' | ProcessMeasure::DadoCut { .. } | ProcessMeasure::HorizontalBandCrosscut { .. }) { return Some(step); }';
 t=once(t,a,' | ProcessMeasure::DadoCut { .. } | ProcessMeasure::HorizontalBandCrosscut { .. } | ProcessMeasure::ChainBarCrosscut { .. }) { return Some(step); }');
 const pos='            if matches!(step.measure, ProcessMeasure::HorizontalBandCrosscut { .. }) {';
 const branch=`            if matches!(step.measure, ProcessMeasure::ChainBarCrosscut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,chain_crosscut_placement_at,chain_crosscut_rule_context};
                let (measure,plan)=chain_crosscut_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);
                outcomes.extend(evaluate_capability(capability,&chain_crosscut_rule_context(&plan)));
                step.measure=measure;
                return (!blocks(&outcomes)).then_some(step);
            }
`;
 return once(t,pos,branch+pos);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",t=>{
 t=once(t,' | ProcessMeasure::HorizontalBandCrosscut { .. }) { None } else {',' | ProcessMeasure::HorizontalBandCrosscut { .. } | ProcessMeasure::ChainBarCrosscut { .. }) { None } else {');
 t=once(t,' | MeasureRecipe::HorizontalBandCrosscut { .. }) {',' | MeasureRecipe::HorizontalBandCrosscut { .. } | MeasureRecipe::ChainBarCrosscut { .. }) {');
 const dim='        ProcessMeasure::HorizontalBandCrosscut { kerf,blade_width,throat_depth,max_cut_height,minimum_clamp_length,minimum_offcut_length,approach_clearance,.. } =>';
 let i=t.indexOf(dim);assert(i>=0);
 t=t.slice(0,i)+`        ProcessMeasure::ChainBarCrosscut {kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle,..} => [*kerf,*bar_length,*max_cut_depth,*bar_width,*nose_radius,*upper_clearance,*lower_clearance].into_iter().chain(*housing).chain(*handle).all(|v|v.is_finite()&&v>0.0).then_some([*bar_length,*bar_width,*kerf]),
`+t.slice(i);
 t=once(t,' | ProcessMeasure::HorizontalBandCrosscut { .. } => return None,',' | ProcessMeasure::HorizontalBandCrosscut { .. } | ProcessMeasure::ChainBarCrosscut { .. } => return None,');
 const a='/// 🪚️ Fits the selected live bar at the window replay cursor.';
 const b=`#[path = "⛓️chain-preview/🦀️.rs"]
mod chain_preview;

/// ⛓️ Fits the physical chain and housing against the selected live revision.
pub fn selected_chain_crosscut(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::chain_bar::ChainPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene=process_working_scene_from_snapshot(snapshot);
    let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
    let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::chain_crosscut_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 🖼️ Encodes the actual guide, chassis and their clearance envelopes.
pub fn chain_crosscut_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::chain_bar::ChainPlan,measure:&ProcessMeasure,state:&str)->Option<String> {
    use semio_s_artifact_process_process3d_inferences::chain_bar::{ChainFamily,ChainTool};
    use semio_s_artifact_process_process3d_model::snapshot::ChainBarFamily;
    let ProcessMeasure::ChainBarCrosscut {family,kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle,station,feed}=measure else{return None;};
    let family=match family {ChainBarFamily::Timber=>ChainFamily::Timber,ChainBarFamily::DiamondConcrete=>ChainFamily::Diamond};
    let tool=ChainTool {family,kerf:*kerf,bar_length:*bar_length,max_cut_depth:*max_cut_depth,bar_width:*bar_width,nose_radius:*nose_radius,upper_clearance:*upper_clearance,lower_clearance:*lower_clearance,housing:*housing,handle:*handle};
    let segments=chain_preview::chain_saw_preview_segments(plan,tool,*station,*feed)?;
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
 const a='    let horizontal_band_ghost=assessment.as_mut().and_then(|assessment| {';
 const b=`    let chain_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. })).and_then(|assessment| {
        match placement::selected_chain_crosscut(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::chain_crosscut_rule_context(&plan)));
                let duration=&assessment.capability.duration;
                assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;
                assessment.measure=measure;
                placement::chain_crosscut_ghost_json(&plan,&assessment.measure,assessment.preview.state.slug())
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"chain-crosscut".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear crosscut on stock matching the installed chain.","Eine freie Trennstelle auf dem zur Kette passenden Rohling wählen."),
                });
                None
            }
        }
    });
`;
 t=once(t,a,b+a);
 return once(t,'.or(horizontal_band_ghost).or(dado_ghost)','.or(chain_ghost).or(horizontal_band_ghost).or(dado_ghost)');
});
await edit("🗣️terminology/🦀️.rs",t=>{
 const a='        horizontal_band: native_en';
 let i=t.indexOf(a);assert(i>=0);t=t.slice(0,i)+`        chain_crosscut: native_en "Chain Crosscut", native_de "Kettentrennschnitt", reuse_en "Chain Crosscut", reuse_de "Kettentrennschnitt";
        chain_pick: native_en "Choose a clear crosscut station", native_de "Eine freie Trennstelle wählen", reuse_en "Choose a clear crosscut station", reuse_de "Eine freie Trennstelle wählen";
`+t.slice(i);
 let b='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::HorizontalBandCrosscut { .. } => "scissors",';
 t=once(t,b,b+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. } => "scissors",');
 b='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::HorizontalBandCrosscut { .. } => labels.horizontal_band,';
 return once(t,b,b+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ChainBarCrosscut { .. } => labels.chain_crosscut,');
});
for(const [path,,after] of plannedEdits){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
console.log("Chain crosscut editor command, world pointer, clipboard and preview staged across "+plannedEdits.length+" files; no production writes.");
