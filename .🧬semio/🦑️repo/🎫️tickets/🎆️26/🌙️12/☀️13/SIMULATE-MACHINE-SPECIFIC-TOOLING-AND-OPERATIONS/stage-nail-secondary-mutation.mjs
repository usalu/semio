import assert from "node:assert/strict";
const p="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🪜️steps/🦀️.rs",before=await Bun.file(p).text(),start=before.indexOf("pub fn step_read_fault("),end=before.indexOf("\n#[cfg(test)]",start);assert(start>=0&&end>start);let block=before.slice(start,end);
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
block=once(block,"    let mut consumed = std::collections::HashMap::with_capacity(steps.len());","    let mut consumed = std::collections::HashMap::with_capacity(steps.len());\n    let mut paired_consumed = std::collections::HashMap::new();");
block=once(block,"    for step in steps {\n        if let Some(lower_input)","    for step in steps {\n        if let Some(consumer)=paired_consumed.get(step.input.as_str()){return Some((\"mutation.read-consumed\",format!(\"Piece was already consumed by paired step {consumer}.\")))}\n        if let Some(lower_input)");
block=once(block,"        produced.insert(step.id.as_str(), step.enabled);","        if step.enabled {\n            if let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::NailGunContact{backing_input,..}=&step.measure {\n                consumed.insert(backing_input.as_str(),step.id.as_str());paired_consumed.insert(backing_input.as_str(),step.id.as_str());\n            }\n        }\n        produced.insert(step.id.as_str(), step.enabled);");
let after=before.slice(0,start)+block+before.slice(end);
const fixture=await Bun.file(import.meta.dir+"/wood-nail-gun-contact.json").json(),snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase()),sample={...fixture.nail,...fixture.machine},fields=Object.keys(sample).map(k=>snake(k)+":"+(Array.isArray(sample[k])?"[0.0;3]":"1.0")).concat(["backing_input:second.into()","datum:[0.0;3]","table_min:[0.0;3]","table_max:[0.0;3]","clamp_min:[0.0;3]","clamp_max:[0.0;3]","contact_depressed:true","trigger_intent:true"]).join(",");
after+=`
#[cfg(test)]
mod nail_backing_revision_tests {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::{piece_id,Pose,ProcessMeasure};
 fn step(id:&str,input:&str,measure:ProcessMeasure)->ProcessStep{ProcessStep{id:id.into(),label:String::new(),input:input.into(),enabled:true,origin:None,measure}}
 fn drill()->ProcessMeasure{ProcessMeasure::Drill{radius:1.0,depth:1.0,pose:Pose::default()}}
 fn nail(second:&str)->ProcessMeasure{ProcessMeasure::NailGunContact {`+fields+`}}
 #[test]
 fn nail_backing_is_a_consuming_revision_only_when_enabled(){
  let left=piece_id("left",0);let right=piece_id("right",0);let a=step("left","stock",drill());let b=step("right","stock",drill());let n=step("nail",&left,nail(&right));
  assert!(step_read_fault(&[a.clone(),b.clone(),n.clone()],"stock").is_none());
  assert_eq!(step_read_fault(&[a.clone(),b.clone(),n.clone(),step("later",&right,drill())],"stock").unwrap().0,"mutation.read-consumed");
  assert_eq!(step_read_fault(&[a.clone(),b.clone(),step("later",&right,drill()),n.clone()],"stock").unwrap().0,"mutation.read-consumed");
  assert_eq!(step_read_fault(&[a.clone(),n.clone()],"stock").unwrap().0,"mutation.read-producer-missing");
  let mut disabled=n;disabled.enabled=false;assert!(step_read_fault(&[a,b,disabled,step("later",&right,drill())],"stock").is_none());
 }
}
`;
const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,r.stderr.toString());export const plannedEdits=[[p,before,after]];console.log("Live Nail consuming secondary revision mutation correction staged.");
