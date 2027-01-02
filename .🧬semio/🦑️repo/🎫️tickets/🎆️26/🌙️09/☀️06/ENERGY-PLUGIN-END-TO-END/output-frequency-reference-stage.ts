import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {createHash} from "node:crypto";
import {createTwoFilesPatch} from "diff";
import {resolve} from "node:path";
import pin from "./output-frequency-reference-pin.json";

type Change={before:string;after:string};
export function build():Map<string,Change>{
 const out=new Map<string,Change>();
 for(const file of pin.files){const before=readFileSync(file.path,"utf8");const sha=createHash("sha256").update(before).digest("hex");if(sha!==file.sha256)throw Error("preimage changed: "+file.path);out.set(file.path,{before,after:before});}
 const get=(suffix:string)=>{const matches=[...out.keys()].filter(p=>p.endsWith(suffix));if(matches.length!==1)throw Error("ambiguous path: "+suffix);return matches[0]!};
 const edit=(suffix:string,fn:(s:string)=>string)=>{const p=get(suffix),c=out.get(p)!;const after=fn(c.after);if(after===c.after)throw Error("no edit: "+suffix);c.after=after};
 const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor: "+a);return s.replace(a,b)};
 const pair="spec.name == payload.name && spec.key == payload.key";
 const triple=pair+" && spec.reporting_frequency == payload.reporting_frequency";
 for(const suffix of ["📊️add-output-variable/🔺️diff/🦀️.rs","📊️add-output-variable/↩️inverse/🦀️.rs","📉️remove-output-variable/🔺️diff/🦀️.rs","📉️remove-output-variable/↩️inverse/🦀️.rs"]){
  edit(suffix,s=>{const n=s.split(pair).length-1;if(n!==(suffix.includes("remove-output-variable/🔺️diff")?2:1))throw Error("identity count "+suffix);return s.replaceAll(pair,triple)});
 }
 edit("📊️add-output-variable/🦀️.rs",s=>s.replaceAll("(name, key)","(name, key, reporting frequency)"));
 edit("📉️remove-output-variable/🦀️.rs",s=>{
  s=s.replaceAll("(name, key)","(name, key, reporting frequency)");
  s=replace(s,"    pub key: String,\n}","    pub key: String,\n    pub reporting_frequency: crate::model::OutputReportFrequency,\n}");
  s=replace(s,"(name: String, key: String) -> Op {\n    RemoveOutputVariable { name, key }.into()","(name: String, key: String, reporting_frequency: crate::model::OutputReportFrequency) -> Op {\n    RemoveOutputVariable { name, key, reporting_frequency }.into()");
  return s;
 });
 edit("📊️add-output-variable/↩️inverse/🦀️.rs",s=>replace(s,"remove_output_variable(payload.name.clone(), payload.key.clone())","remove_output_variable(payload.name.clone(), payload.key.clone(), payload.reporting_frequency)"));
 edit("🔋️model/🟦️.ts",s=>replace(s,'export interface RemoveOutputVariable {\n  readonly mutation: "removeOutputVariable";\n  readonly name: string;\n  readonly key: string;\n}', 'export interface RemoveOutputVariable {\n  readonly mutation: "removeOutputVariable";\n  readonly name: string;\n  readonly key: string;\n  readonly reportingFrequency: "Timestep" | "Hourly" | "Daily" | "Monthly" | "RunPeriod";\n}'));
 const addSchema=JSON.parse(out.get(get("📊️add-output-variable/🧬️schema/🔣️.json"))!.after);
 for(const suffix of ["📊️add-output-variable/🧬️schema/🔣️.json","📉️remove-output-variable/🧬️schema/🔣️.json"]){
  edit(suffix,s=>{const doc=JSON.parse(s);if(JSON.stringify(doc["x-semio-energy-operation"].identity)!==JSON.stringify(["name","key"]))throw Error("identity schema");
   doc["x-semio-energy-operation"].identity.push("reporting_frequency");
   if(suffix.includes("remove-output-variable")){doc.required.push("reportingFrequency");doc.properties.reportingFrequency=addSchema.properties.reportingFrequency;}
   return JSON.stringify(doc,null,2)+"\n";
  });
 }
 edit("📊️add-output-variable/🧪️tests/⛔️refuses/🦀️.rs",s=>replace(s,'super::add_output_variable("Zone Mean Air Temperature".into(), "ZONE ONE".into(), crate::model::OutputReportFrequency::Daily, None)','super::add_output_variable("Zone Mean Air Temperature".into(), "ZONE ONE".into(), crate::model::OutputReportFrequency::Hourly, None)'));
 for(const suffix of ["📉️remove-output-variable/🧪️tests/⛔️refuses/🦀️.rs","📉️remove-output-variable/🧪️tests/✅️drops/🦀️.rs"]){
  edit(suffix,s=>replace(s,'super::remove_output_variable("Zone Mean Air Temperature".into(), "ZONE ONE".into())','super::remove_output_variable("Zone Mean Air Temperature".into(), "ZONE ONE".into(), crate::model::OutputReportFrequency::Hourly)'));
 }
 edit("🧪️tests/🔬️fixtures/🧵️probe-corpus/🦀️.rs",s=>replace(s,'remove_output_variable("Zone Mean Air Temperature".to_string(), "ZONE ONE".to_string())','remove_output_variable("Zone Mean Air Temperature".to_string(), "ZONE ONE".to_string(), crate::model::OutputReportFrequency::Hourly)'));
 edit("🧪️tests/🔬️middle-row-laws/🦀️.rs",s=>{
  s=replace(s,'remove_output_variable("VARIABLE 2".to_string(), "KEY".to_string())','remove_output_variable("VARIABLE 2".to_string(), "KEY".to_string(), crate::model::OutputReportFrequency::Hourly)');
  return s+'\n#[semio_framework_async_macros::async_test]\nasync fn same_key_distinct_output_frequencies_restore_exactly() {\n    holds(seed(), |m| m.output_variables = vec![crate::model::OutputVariableSpec { name: "Temperature".into(), key: "Zone".into(), reporting_frequency: crate::model::OutputReportFrequency::Hourly }], crate::model_simulation_mutations::add_output_variable("Temperature".into(), "Zone".into(), crate::model::OutputReportFrequency::Daily, None)).await;\n}\n';
 });
 edit("🧪️tests/🔬️middle-row-laws/🦀️.rs",s=>s+'\n#[semio_framework_async_macros::async_test]\nasync fn removing_one_frequency_restores_only_that_registration() {\n    for frequency in [crate::model::OutputReportFrequency::Hourly, crate::model::OutputReportFrequency::Daily] {\n        holds(seed(), |m| m.output_variables = [crate::model::OutputReportFrequency::Hourly, crate::model::OutputReportFrequency::Daily].into_iter().map(|reporting_frequency| crate::model::OutputVariableSpec { name: "Temperature".into(), key: "Zone".into(), reporting_frequency }).collect(), crate::model_simulation_mutations::remove_output_variable("Temperature".into(), "Zone".into(), frequency)).await;\n    }\n}\n');

 for(const suffix of ["📊️add-output-variable/⛔️refuses/🦠️mutation/🔣️.json","📉️remove-output-variable/⛔️refuses/🦠️mutation/🔣️.json","📉️remove-output-variable/✅️drops/🦠️mutation/🔣️.json"]){
  edit(suffix,s=>{const v=JSON.parse(s);v.reportingFrequency="Hourly";return JSON.stringify(v,null,2)+"\n"});
 }
 for(const [p,c] of out){if(c.before===c.after)throw Error("unchanged "+p);if(p.endsWith(".json"))JSON.parse(c.after);}
 return out;
}
if(import.meta.main){const out=build(),dir=resolve(import.meta.dirname,"🗑️generated/output-frequency-reference");mkdirSync(dir,{recursive:true});
 let patch="";const files=[];for(const [p,c] of out){patch+=createTwoFilesPatch(p,p,c.before,c.after,"","",{context:3});files.push({path:p,preimage:createHash("sha256").update(c.before).digest("hex"),postimage:createHash("sha256").update(c.after).digest("hex")})}
 writeFileSync(resolve(dir,"changes.patch"),patch);writeFileSync(resolve(dir,"stage.json"),JSON.stringify({version:1,files},null,2)+"\n");console.log(JSON.stringify({files:files.length,patchSha256:createHash("sha256").update(patch).digest("hex")}));
}
