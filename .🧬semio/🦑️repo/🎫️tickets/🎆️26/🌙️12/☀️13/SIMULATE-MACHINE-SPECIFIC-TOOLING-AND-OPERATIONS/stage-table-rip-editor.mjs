import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",edits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};
const clone=(s,start,end,convert)=>{let i=s.indexOf(start),j=s.indexOf(end,i+start.length);assert(i>=0&&j>i,start);return s.slice(0,i)+convert(s.slice(i,j))+s.slice(i)};
async function edit(part,fn){let file=root+part,before=await readFile(file,"utf8");edits.push([file,before,fn(before)]);}
const previewPath=root+"🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🪚️rip-preview/🦀️.rs";assert(!(await Bun.file(previewPath).exists()));edits.push([previewPath,null,await readFile(import.meta.dir+"/table-rip-preview.rs","utf8")]);
const conv=t=>t.replaceAll("DiamondWireCrosscut","TableRip").replaceAll("diamond_wire_crosscut","table_rip").replaceAll("diamond_wire","table_rip").replaceAll("Diamond Wire Crosscut","Table Rip").replaceAll("Diamantseiltrennschnitt","Tischsägen-Längsschnitt").replaceAll("wire_crosscut","table_rip").replaceAll("wire_pick","table_rip_pick").replaceAll("wire_invalid","table_rip_invalid").replaceAll("process3d.wire.","process3d.table-rip.").replaceAll("wire crosscut","table rip").replaceAll("Wire crosscuts","Table rips").replaceAll("selected concrete stock","selected timber stock").replaceAll("diamond-wire-crosscut","table-rip").replaceAll("certified concrete","certified timber").replaceAll("geprüftem Beton","geprüftem Holz").replaceAll("geprüftes Betonbauteil","geprüftes Holzbauteil").replaceAll("concrete crosscut","timber rip").replaceAll("Betontrennstelle","Holz-Längsschnitt").replaceAll("diamond wire rig","table saw").replaceAll("Diamantseilanlage","Tischkreissäge");
await edit("🎮️commands/🪜️step/🦀️.rs",t=>{
 const line='        let wire = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DiamondWireCrosscut { .. });';
 t=once(t,line,line+'\n        let rip = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::TableRip { .. });\n        if rip && payload.position.is_none() {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.table-rip.station-required"),ctx.labels().table_rip_pick.as_str().to_owned()));}');
 t=once(t,'if !twist && !dado && !horizontal_band && !chain && !wire && !cold_saw && !matches!','if !twist && !dado && !horizontal_band && !chain && !wire && !cold_saw && !rip && !matches!');
 t=clone(t,'        if wire {\n            let scene=', '        if chain {\n            let scene=',v=>conv(v).replace('if wire {','if rip {')+v);
 t=once(t,' | ProcessMeasure::ColdSawCrosscut { .. } => None,',' | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::TableRip { .. } => None,');
 let c=t.split('\n').find(l=>l.includes('if copied.iter().any')&&l.includes('DiamondWireCrosscut'));t=once(t,c,c+'\n'+conv(c));
 return clone(t,'/// 💎️ Authors one selected-stock diamond wire crosscut.','/// 🏗️ Introduces a separate rectangular blank',v=>v+conv(v).replace('add-diamond-wire-crosscut','add-table-rip'));
});
await edit("🎮️commands/🌍️world/🦀️.rs",t=>{
 t=once(t,' | ProcessMeasure::ColdSawCrosscut { .. }) { return Some(step); }',' | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::TableRip { .. }) { return Some(step); }');
 return clone(t,'            if matches!(step.measure, ProcessMeasure::DiamondWireCrosscut { .. }) {','            if matches!(step.measure, ProcessMeasure::ChainBarCrosscut { .. }) {',v=>conv(v)+v);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",t=>{
 t=once(t,' | ProcessMeasure::ColdSawCrosscut { .. }) { None } else {',' | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::TableRip { .. }) { None } else {');
 t=once(t,' | MeasureRecipe::ColdSawCrosscut { .. }) {',' | MeasureRecipe::ColdSawCrosscut { .. } | MeasureRecipe::TableRip { .. }) {');
 const dim='        ProcessMeasure::DiamondWireCrosscut {wire_diameter,wire_span,max_section,';
 let i=t.indexOf(dim);assert(i>=0);t=t.slice(0,i)+'        ProcessMeasure::TableRip {radius,kerf,exposure,..} => [*radius,*kerf,*exposure].into_iter().all(|v|v.is_finite()&&v>0.0).then_some([*radius*2.0,*kerf,*exposure]),\n'+t.slice(i);
 t=once(t,' | ProcessMeasure::ColdSawCrosscut { .. } => return None,',' | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::TableRip { .. } => return None,');
 const marker='#[path = "💎️wire-preview/🦀️.rs"]';
 const helper=`#[path = "🪚️rip-preview/🦀️.rs"]
mod rip_preview;

/// 🪚️ Fits one table rip to the selected certified live member.
pub fn selected_table_rip(snapshot:&Process3dSnapshot,cursor:Option<usize>,selected:&[String],measure:ProcessMeasure,position:[f64;3])->Option<(ProcessMeasure,semio_s_artifact_process_process3d_inferences::table_rip::RipPlan)> {
    use semio_s_artifact_process_process3d_model::snapshot::{piece_producer,process_working_scene_from_snapshot};
    let scene=process_working_scene_from_snapshot(snapshot);
    let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected);
    let producer=piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
    let cursor=cursor.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    semio_s_artifact_process_process3d_inferences::table_rip_placement_at(&scene,cursor,&input,measure,position).ok()
}

/// 🖼️ Encodes the blade, knife, guard and fence certified by the planner.
pub fn table_rip_ghost_json(plan:&semio_s_artifact_process_process3d_inferences::table_rip::RipPlan,measure:&ProcessMeasure,state:&str)->Option<String> {
    let ProcessMeasure::TableRip {radius,kerf,..}=measure else{return None};
    let segments=rip_preview::rip_preview(plan,*radius,*kerf)?;
    let point=|p:[f64;3]|DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|segment|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String(segment.role.into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(segment.from)),("to".into(),point(segment.to)),
    ])).collect();
    Some(semio_framework_pack_json::to_json_string(&DslValue::Array(objects)))
}

`;
 return once(t,marker,helper+marker);
});
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs",t=>{
 const a='    let wire_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondWireCrosscut { .. })).and_then(|assessment| {';
 const b=`    let rip_ghost=assessment.as_mut().filter(|a|matches!(a.measure,semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TableRip { .. })).and_then(|assessment| {
        match placement::selected_table_rip(snapshot,config.resolved_up_to,selected_ids,assessment.measure.clone(),position?) {
            Some((measure,plan)) => {
                assessment.preview=semio_s_artifact_process_process3d_panels::preview::assess(&assessment.capability,Some(&semio_s_artifact_process_process3d_inferences::table_rip_rule_context(&plan)));
                let duration=&assessment.capability.duration;assessment.preview.duration_seconds=duration.setup_seconds+duration.seconds_per_cubic_meter*plan.removed_volume;
                assessment.measure=measure;placement::table_rip_ghost_json(&plan,&assessment.measure,assessment.preview.state.slug())
            }
            None => {
                use semio_s_artifact_process_process3d_model::snapshot::{CatalogText,Comparison,ParameterUnit,RuleSeverity};
                assessment.preview.state=semio_s_artifact_process_process3d_panels::preview::PreviewState::Blocked;
                assessment.preview.outcomes.push(semio_s_artifact_process_process3d_inferences::RuleOutcome {
                    rule_id:"table-rip".into(),severity:RuleSeverity::Error,passed:false,has_comparison:false,
                    actual:0.0,required:0.0,comparison:Comparison::AtLeast,unit:ParameterUnit::Length,
                    message:CatalogText::new("Choose a clear rip on certified timber.","Einen freien Längsschnitt auf geprüftem Holz wählen."),
                });None
            }
        }
    });
`;
 t=once(t,a,b+a);return once(t,'.or(wire_ghost).or(cold_saw_ghost).or(chain_ghost)','.or(rip_ghost).or(wire_ghost).or(cold_saw_ghost).or(chain_ghost)');
});
await edit("🗣️terminology/🦀️.rs",t=>{
 let a='        wire_crosscut: native_en';let i=t.indexOf(a);assert(i>=0);
 t=t.slice(0,i)+'        table_rip: native_en "Table Rip", native_de "Tischsägen-Längsschnitt", reuse_en "Table Rip", reuse_de "Tischsägen-Längsschnitt";\n        table_rip_pick: native_en "Choose a clear rip station on timber", native_de "Eine freie Längsschnittstelle auf Holz wählen", reuse_en "Choose a clear rip station on timber", reuse_de "Eine freie Längsschnittstelle auf Holz wählen";\n        table_rip_invalid: native_en "Choose a clear timber rip", native_de "Einen freien Holz-Längsschnitt wählen", reuse_en "Choose a clear timber rip", reuse_de "Einen freien Holz-Längsschnitt wählen";\n'+t.slice(i);
 a='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondWireCrosscut { .. } => "scissors",';t=once(t,a,a+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TableRip { .. } => "scissors",');
 a='        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondWireCrosscut { .. } => labels.wire_crosscut,';return once(t,a,a+'\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::TableRip { .. } => labels.table_rip,');
});
await edit("🦀️.rs",t=>{
 t=once(t,'use step::{add_diamond_wire_crosscut,','use step::{add_table_rip, add_diamond_wire_crosscut,');
 for(const a of [
 '        "addDiamondWireCrosscut" as "add-diamond-wire-crosscut" => add_diamond_wire_crosscut::AddDiamondWireCrosscut,',
 '            "addDiamondWireCrosscut" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),',
 '            .command(internal_command("addDiamondWireCrosscut", LocalizedLabel::native("Add Diamond Wire Crosscut", "Diamantseiltrennschnitt hinzufügen"), "document", ActionKind::Mutation))',
 '            .action_describe("addDiamondWireCrosscut", LocalizedLabel::native("Cuts a certified concrete member with an installed diamond wire rig.", "Trennt ein geprüftes Betonbauteil mit einer installierten Diamantseilanlage."))'
 ])t=once(t,a,a+'\n'+conv(a).replaceAll("addTableRip","addTableRip"));
 let a='            .command_args("addDiamondWireCrosscut", vec![';let i=t.indexOf(a),j=t.indexOf('            ])',i)+15;assert(i>=0&&j>i);let piece=t.slice(i,j);return t.slice(0,j)+'\n'+conv(piece)+t.slice(j);
});
await edit("🧵️retained-commands/🦀️.rs",t=>{let a='    "addDiamondWireCrosscut",';t=once(t,a,a+'\n    "addTableRip",');a=t.split('\n').find(l=>l.includes('ArtifactToolPublicationContract { tool_id: "addDiamondWireCrosscut"'));return once(t,a,a+'\n'+conv(a));});
await edit("🪟️editor-impl/🦀️.rs",t=>clone(t,'            "addDiamondWireCrosscut" => Ok(', '            "addPlungeGroove" => {',v=>v+conv(v)));
for(const [path,,after] of edits){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
assert(!Bun.argv.includes("--apply"));export const plannedEdits=edits;console.log("Table rip pointer, command and physical preview staged.");
