import assert from "node:assert/strict";
import { readFileSync, writeFileSync, existsSync, unlinkSync } from "node:fs";
import { createHash } from "node:crypto";
import { join } from "node:path";
const workspace = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc";
const root = join(workspace,"🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🏷️templates");
const apply = join(root,"✍️apply");
const originals = new Map<string,string>(), writes = new Map<string,string>();
function read(path:string) {
 const text = readFileSync(path,"utf8");
 originals.set(path,text);
 return text;
}
function replace(text:string, before:string, after:string) {
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}
function change(path:string,before:string,after:string) {
 writes.set(path,replace(writes.get(path) ?? read(path),before,after));
}
const domainPath=join(apply,"domain.rs");
assert.ok(!existsSync(domainPath));
const facadePath=join(apply,"🦀️.rs");
const source=read(facadePath), boundary='#[path = "receive.rs"]';
assert.equal(source.split(boundary).length,2);
const [domain,live] = source.split(boundary) as [string,string];
const receivePath=join(apply,"receive.rs"), receive=read(receivePath);
const invalid="pub(crate) fn invalid(message: &'static str) -> ValueError {\n    ValueError::literal(ValueRefusalKind::InvalidValue, message)\n}\n";
const fixed="pub(crate) fn fixed(copy_bytes: usize) -> RetirementDemand {\n    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }\n}\n";
const domainOut=replace(replace(domain,"use crate::validation::metadata","use semio_s_artifact_stdio_ifc4x3_express::metadata"),"pub(crate) fn key_matches","pub fn key_matches");
writes.set(domainPath,domainOut+"use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};\n\n"+
 "/// 🧮️ Quotes the fixed retained-copy work for one template planning turn.\n"+fixed.replace("pub(crate)","pub")+"\n"+
 "/// 🚫️ Refuses malformed inputs to a retained template turn.\n"+invalid.replace("pub(crate)","pub")+"\n"+
 "/// ↩️ Checks the source preimages needed for an independently invertible mutation batch.\n"+
 "pub fn check_inverse_preimages(snapshot: &IfcSnapshot, order: &[usize], mutations: &[IfcMutation]) -> TemplateResult<()> {\n    independent_batch(&Reader { snapshot, order }, mutations)\n}\n\n"+
 '#[path = "plan.rs"]\nmod plan;\npub use plan::Planner;\n');
writes.set(facadePath,"//! ✍️ Native retained execution for a released IFC property or quantity template.\n\n"+
 "pub use semio_s_artifact_stdio_ifc4x3_templates::application::{APPLY_TEMPLATE_ACTION, APPLICATION_SCHEMA, COMMAND_SCHEMA, IfcTemplateApplication, IfcTemplateError, IfcTemplateForm, IfcTemplateIdentity, IfcTemplatePerformance, IfcTemplateQuantityKind, IfcTemplateSelection, MAXIMUM_ENTRIES, MAXIMUM_IDENTITIES, TemplateResult};\n"+
 "use semio_s_artifact_stdio_ifc4x3_templates::{IfcTemplateEntryKind as Kind, application::{check_inverse_preimages, key_matches}};\n"+
 "use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{IfcSnapshot, IfcValue};\n"+
 "use semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::schema::mutations::IfcMutation;\n\n"+boundary+live);
const planPath=join(apply,"plan.rs");
change(planPath,"use super::super::receive::{fixed, invalid};\nuse super::super::*;","use super::*;");
change(planPath,"pub(crate) struct Planner","pub struct Planner");
writes.set(receivePath,replace(replace(receive,invalid,"pub(crate) use semio_s_artifact_stdio_ifc4x3_templates::application::{fixed, invalid};\n"),fixed,""));
const workPath=join(apply,"work.rs");
change(workPath,'#[path = "plan.rs"]\nmod plan;\nuse plan::Planner;',"use semio_s_artifact_stdio_ifc4x3_templates::application::Planner;");
change(workPath,"independent_batch(&Reader { snapshot: input.snapshot, order: self.planner.order.as_deref().unwrap() }, self.planner.mutations.as_deref().unwrap())","check_inverse_preimages(input.snapshot, self.planner.order.as_deref().unwrap(), self.planner.mutations.as_deref().unwrap())");
change(workPath,"independent_batch(&Reader { snapshot, order: planner.order.as_deref().unwrap() }, planner.mutations.as_deref().unwrap())","check_inverse_preimages(snapshot, planner.order.as_deref().unwrap(), planner.mutations.as_deref().unwrap())");
const testsPath=join(apply,"tests.rs");
change(testsPath,"use super::*;","use super::*;\nuse semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{IfcEntity, IfcTypedValue};\nuse semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::schema::mutations::{insert_entity::InsertEntity, set_entity_arg::SetEntityArg};\nuse semio_s_artifact_stdio_ifc4x3_express::metadata;");
change(testsPath,"independent_batch(&Reader { snapshot: &source, order: &[0] }, &mutations)","check_inverse_preimages(&source, &[0], &mutations)");
change(testsPath,"attributes(&relation.name).unwrap().iter()","metadata::entity(&relation.name).unwrap().all_attributes.iter()");
change(join(root,"🦀️.rs"),"//! 🏷️ Immutable released IFC property and quantity metadata.\n","//! 🏷️ Immutable released IFC property and quantity metadata.\n\n#[path = \"✍️apply/domain.rs\"]\npub mod application;\n");
change(join(root,"📦️packages/🦀️rust/Cargo.toml"),"[dependencies]\n","[dependencies]\nsemio-framework-value = { workspace = true }\nsemio-s-artifact-stdio-ifc-4-model = { workspace = true }\nsemio-s-artifact-stdio-ifc-4-mutations = { workspace = true }\n");
change(join(workspace,"Cargo.lock"),'name = "semio-s-artifact-stdio-ifc4x3-templates"\nversion = "0.1.0"\ndependencies = [\n "semio-framework-async-macros",\n','name = "semio-s-artifact-stdio-ifc4x3-templates"\nversion = "0.1.0"\ndependencies = [\n "semio-framework-async-macros",\n "semio-framework-value",\n "semio-s-artifact-stdio-ifc-4-model",\n "semio-s-artifact-stdio-ifc-4-mutations",\n');
const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
const plan=Array.from(writes,([path,bytes])=>({path,preimage:originals.has(path)?digest(originals.get(path)!):null,result:digest(bytes)}));
if (process.argv[2] === "--apply") {
 assert.equal(process.argv[3],digest(JSON.stringify(plan)));
 for (const [path,preimage] of originals) assert.equal(readFileSync(path,"utf8"),preimage,path);
 assert.ok(!existsSync(domainPath));
 const installed:string[]=[];
 try {
  for (const [path,text] of writes) {
   writeFileSync(path,text,{flag:originals.has(path)?"w":"wx"});
   installed.push(path);
  }
 } catch (error) {
  for (const path of installed.reverse()) if (originals.has(path)) writeFileSync(path,originals.get(path)!); else unlinkSync(path);
  throw error;
 }
}
console.log(JSON.stringify({planSha256:digest(JSON.stringify(plan)),plan,installed:process.argv[2]==="--apply"}));
