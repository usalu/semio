import assert from "node:assert/strict";
import {settings,measure,snake,tool,arrays,booleans,authored} from "./wood-dowel-jig-mating-contract.mjs";
const p="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🪜️steps/🦀️.rs",before=globalThis.dowelJigPrefix?.get(p)??await Bun.file(p).text(),start=before.indexOf("pub fn step_read_fault("),end=before.indexOf("\n#[cfg(test)]",start);assert(start>=0&&end>start);let block=before.slice(start,end);
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
block=once(block,"    let mut paired_consumed = std::collections::HashMap::new();","    let mut paired_consumed = std::collections::HashMap::new();\n    let mut dowel_outputs = std::collections::HashSet::new();");
block=once(block,"        if let Some(lower_input) = step.measure.lower_input() {","        if dowel_outputs.contains(step.input.as_str()){return Some((\"mutation.read-consumed\",\"Dowel-connected members cannot be processed independently.\".into()))}\n        if let Some(lower_input) = step.measure.lower_input() {\n            if dowel_outputs.contains(lower_input){return Some((\"mutation.read-consumed\",\"Dowel-connected members cannot be processed independently.\".into()))}");
block=once(block,"        produced.insert(step.id.as_str(), step.enabled);","        if step.enabled {\n            if let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DowelJigMating{second_input,..}=&step.measure {\n                consumed.insert(second_input.as_str(),step.id.as_str());paired_consumed.insert(second_input.as_str(),step.id.as_str());\n                for index in 0..3{dowel_outputs.insert(semio_s_artifact_process_process3d_model::snapshot::piece_id(&step.id,index));}\n            }\n        }\n        produced.insert(step.id.as_str(), step.enabled);");
let after=before.slice(0,start)+block+before.slice(end);
const fields=[...tool,...authored].map(k=>snake(k)+":"+(k==="secondInput"?"second.into()":booleans.has(k)?"true":arrays[k]?"[0.0;3]":"1.0")).join(",");
const law=`
#[cfg(test)]
mod dowel_revision_tests {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::{piece_id,Pose,ProcessMeasure};
 fn step(id:&str,input:&str,measure:ProcessMeasure)->ProcessStep{ProcessStep{id:id.into(),label:String::new(),input:input.into(),enabled:true,origin:None,measure}}
 fn drill()->ProcessMeasure{ProcessMeasure::Drill{radius:1.0,depth:1.0,pose:Pose::default()}}
 fn dowel(second:&str)->ProcessMeasure{ProcessMeasure::DowelJigMating {`+fields+`}}
 #[test]
 fn secondary_revision_and_assembled_outputs_cannot_be_consumed_independently(){
  let left=piece_id("left",0);let right=piece_id("right",0);let a=step("left","stock",drill());let b=step("right","stock",drill());let pair=step("pair",&left,dowel(&right));
  assert!(step_read_fault(&[a.clone(),b.clone(),pair.clone()],"stock").is_none());
  assert_eq!(step_read_fault(&[a.clone(),b.clone(),pair.clone(),step("later",&right,drill())],"stock").unwrap().0,"mutation.read-consumed");
  assert_eq!(step_read_fault(&[a.clone(),b.clone(),step("later",&right,drill()),pair.clone()],"stock").unwrap().0,"mutation.read-consumed");
  for i in 0..3 {assert_eq!(step_read_fault(&[a.clone(),b.clone(),pair.clone(),step("later",&piece_id("pair",i),drill())],"stock").unwrap().0,"mutation.read-consumed");}
  assert_eq!(step_read_fault(&[a.clone(),pair.clone()],"stock").unwrap().0,"mutation.read-producer-missing");
  let mut disabled=pair;disabled.enabled=false;assert!(step_read_fault(&[a,b,disabled,step("later",&right,drill())],"stock").is_none());
 }
}
`;
after+=law;const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,r.stderr.toString());export const plannedEdits=[[p,before,after]];console.log("Dowel secondary-consumption and coupled-output mutation law staged over live Nail.");
