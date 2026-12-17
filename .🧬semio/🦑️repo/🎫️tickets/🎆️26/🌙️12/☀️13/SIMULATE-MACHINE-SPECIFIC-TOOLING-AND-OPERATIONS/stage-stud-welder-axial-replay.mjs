import assert from "node:assert/strict";import {readFile as disk} from "node:fs/promises";import {resolve} from "node:path";
import {helpers} from "./stage-stud-welder-axial-adapter.mjs";import {placement} from "./stage-stud-welder-axial-preview.mjs";import {nativeLaw} from "./stage-stud-welder-axial-native-law.mjs";import {replayLaw} from "./stage-stud-welder-axial-replay-law.mjs";
const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/",base=artifact+"🏅️standards/🔖️1/🪆️subsets/✳️any/",inf=base+"🧬️schema/💡️inferences/",cut=artifact+"🔨️modules/🪚️cut-planning/",planning=inf+"🛠️machine-planning/",out=[];
const read=async p=>globalThis.studWelderPrefix?.get(p)??disk(p,"utf8").catch(e=>{if(e.code==="ENOENT")return null;throw e});
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(path,fn){const before=await read(path),after=await fn(before);assert.notDeepEqual(before,after,path);out.push([path,before,after])}
await edit(cut+"🦀️.rs",s=>s+'\n#[path = "🔩️stud-welder/🦀️.rs"]\npub mod stud_welder_axial;\n');
await edit(cut+"🔩️stud-welder/🦀️.rs",async s=>{assert.equal(s,null);return await disk(import.meta.dir+"/stud-welder-axial-planner.rs","utf8")});
await edit(planning+"🦀️.rs",s=>{const line=s.split("\n").find(x=>x.startsWith("pub use process3d_cut_plans::")&&x.includes("wood_screw_gun"));assert(line);return once(s,line,line+"\npub use process3d_cut_plans::stud_welder_axial;")});
await edit(inf+"🌳tree/🦀️.rs",s=>once(s,"    FloorSawCrosscut,","    FloorSawCrosscut,\n    StudWelderAxial,"));
await edit(inf+"🦀️.rs",s=>{
 s=once(s,"pub use semio_s_artifact_process_process3d_machine_planning::{","pub use semio_s_artifact_process_process3d_machine_planning::{stud_welder_axial,");
 s=once(s,"pub use evaluation::{","pub use evaluation::{stud_welder_placement_at,StudJoint,");
 return once(s,"//#endregion 🔖️CapabilityValidation",`/// 📏️ Applies workshop edge and stock rules to the certified axial weld.
pub fn stud_welder_rule_context(plan:&stud_welder_axial::Plan)->ValidationContext{
 let [minimum,maximum]=plan.stock;
 ValidationContext{stock_width:maximum[0]-minimum[0],stock_depth:maximum[1]-minimum[1],stock_height:maximum[2]-minimum[2],placement:Some(PlacementContext{edge_distance:plan.edge_clearance})}
}
//#endregion 🔖️CapabilityValidation`);
});
await edit(inf+"🌳tree/🧮️evaluation/🦀️.rs",s=>{
 s=once(s,"fn rivet_result(",`/// 🔗️ An authored fusion witness connecting the base to its generated stud.
#[derive(Clone,Debug)]
pub struct StudJoint {
 pub step_id:String,pub base_member:Arc<str>,pub stud_member:String,pub datum:[f64;3],
 pub fusion_bounds:[[f64;3];2],pub fusion_volume:f64,pub verified:bool,
 base_signature:u64,stud_signature:u64,
}
`+helpers+"\nfn rivet_result(");
 s=once(s,"    pub rivet_joints: Vec<RivetJoint>,","    pub rivet_joints: Vec<RivetJoint>,\n    pub stud_joints: Vec<StudJoint>,");
 s=once(s,"        ProcessMeasure::FloorSawCrosscut { .. } => TreeMeasureKind::FloorSawCrosscut,","        ProcessMeasure::FloorSawCrosscut { .. } => TreeMeasureKind::FloorSawCrosscut,\n        ProcessMeasure::StudWelderAxial { .. } => TreeMeasureKind::StudWelderAxial,");
 s=once(s,"let mut rivet_joints = Vec::new();","let mut rivet_joints = Vec::new();\n    let mut stud_joints = Vec::new();");
 s=once(s,"fn joined_member(member: &str, spot: &[SpotJoint], rivet: &[RivetJoint]) -> bool {","fn joined_member(member: &str, spot: &[SpotJoint], rivet: &[RivetJoint], stud: &[StudJoint]) -> bool {");
 const j="        || rivet.iter().any(|joint| member == joint.lower_member.as_ref() || member == joint.upper_member.as_ref() || member == joint.sleeve_member)";
 s=once(s,j,j+"\n        || stud.iter().any(|joint| member == joint.base_member.as_ref() || member == joint.stud_member)");
 s=s.replaceAll("&spot_joints,&rivet_joints)","&spot_joints,&rivet_joints,&stud_joints)").replaceAll("&spot_joints, &rivet_joints)","&spot_joints, &rivet_joints, &stud_joints)").replaceAll("&tree.spot_joints,&tree.rivet_joints)","&tree.spot_joints,&tree.rivet_joints,&tree.stud_joints)").replaceAll("&tree.spot_joints, &tree.rivet_joints)","&tree.spot_joints, &tree.rivet_joints, &tree.stud_joints)");
 const expected=s.split("\n").find(x=>x.includes("let expected = if step.enabled")&&x.includes("ScrewGunDrive"));assert(expected);
 s=once(s,expected,expected.replace("ProcessMeasure::ScrewGunDrive { .. }","ProcessMeasure::ScrewGunDrive { .. } | ProcessMeasure::StudWelderAxial { .. }"));
 const val=s.split("\n").find(x=>x.includes("let validation=validation.and_then")&&x.includes("ProcessMeasure::FloorSawCrosscut"));assert(val);
 s=once(s,val,`            let stud_plan=if matches!(step.measure,ProcessMeasure::StudWelderAxial{..}) {
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().enumerate().filter(|(i,slot)|*i!=input&&slot.consumer.is_none()).map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_stud_welder(stock,&step.measure,occupied).map(Some)
            }else{Ok(None)};
            let validation=validation.and_then(|()|stud_plan.as_ref().map(|_|()).map_err(|reason|*reason));
`+val);
 const exec="                        let executed = if ";
 s=once(s,exec,`                        let executed = if let Ok(Some(plan))=&stud_plan {
                            if !step.origin.as_ref().is_some_and(|origin|origin.machine_id=="studWelder"&&origin.capability_id=="stud"){Err(BrepError::InvalidInput("stud welding requires the installed stud welder".into()))}
                            else{stud_welder_result(session.kernel_mut(),&input_record,&step.measure,plan)}
                        } else if `);
 const failure="            if let Some(error) = &result.failure {";
 s=once(s,failure,`            if result.failure.is_none(){if let Ok(Some(plan))=&stud_plan{
                let base=assembly.slots[input].member_id.clone().ok_or_else(||BrepError::InvalidInput("stud base has no member identity".into()))?;
                stud_joints.push(StudJoint{step_id:step.id.clone(),base_member:base,stud_member:piece_id(&step.id,1),datum:plan.datum,fusion_bounds:plan.fusion_bounds,fusion_volume:plan.fusion_volume,verified:true,base_signature:output_signature(step_signature,0),stud_signature:output_signature(step_signature,1)});
            }}
`+failure);
 let failed=s.split("\n").find(x=>x.includes("if state==StepState::Failed")&&x.includes("CuringCompoundSpray")&&x.includes("consumer=None"));assert(failed);s=once(s,failed,failed.replace("ProcessMeasure::CuringCompoundSpray { .. }","ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::StudWelderAxial { .. }"));
 let carry=s.split("\n").find(x=>x.includes("let carries_member")&&x.includes("ScrewGunDrive"));assert(carry);s=once(s,carry,carry.replace("ProcessMeasure::ScrewGunDrive { .. }","ProcessMeasure::ScrewGunDrive { .. } | ProcessMeasure::StudWelderAxial { .. }"));
 const ret="    Ok(ProcessTreeReplay { tree: ProcessTree { root, leaves, detached }, pieces: assembly.pieces, failures, machine_tools, spot_joints, rivet_joints })";
 s=once(s,ret,`    for joint in &mut stud_joints {
        let present=|id:&str,signature:u64|assembly.pieces.iter().any(|piece|!piece.attachment&&piece.member_id()==Some(id)&&piece.signature==signature);
        joint.verified=present(&joint.base_member,joint.base_signature)&&present(&joint.stud_member,joint.stud_signature);
    }
    Ok(ProcessTreeReplay { tree: ProcessTree { root, leaves, detached }, pieces: assembly.pieces, failures, machine_tools, spot_joints, rivet_joints, stud_joints })`);
 return once(s,"pub fn wood_screw_gun_placement_at(",placement+"\npub fn wood_screw_gun_placement_at(");
});
await edit(inf+"🧪️tests/🧫️cases/stud-welder-axial-contact.json",async s=>{assert.equal(s,null);return await disk(import.meta.dir+"/stud-welder-axial-contact.json","utf8")});
await edit(inf+"🧪️tests/🔬️unit/🔩️stud-welder/🦀️.rs",s=>{assert.equal(s,null);return '//! 🔩️ Native stud contact boundary and replay laws.\n'+nativeLaw+"\n"+replayLaw});
await edit(inf+"🧪️tests/🔬️machine-replay/🪚️machining/🦀️.rs",s=>s+'\n#[path = "../../🔬️unit/🔩️stud-welder/🦀️.rs"]\nmod stud_welder_replay;\n');
for(const [path,,value] of out){assert(Buffer.byteLength(resolve(path))<=256,path);if(path.endsWith(".rs")){const f=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});assert.equal(f.exitCode,0,path+" "+f.stderr.toString())}}
export const plannedEdits=out;assert(!Bun.argv.includes("--apply"));console.log("Stud axial replay and native contact law staged across "+out.length+" paths.");
