/** 📦 Plans the larger IFC source and shared ownership release over R400. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,bodyOwnerIndexUpdates} from "./ifc-r402-body-owner-index.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const geometry=dirname(planar),app=resolve(geometry,"../../🧪️prototype/app.ts");
const root=resolve("."),priorPlan=resolve(import.meta.dirname,"🗑️generated/ifc-standalone-r401-plan.json");
const priorPin="066363f465ec0f23c925680e2569dba3728637a6eff35ce51fc00dbc4f118077";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");

async function releasePlan(){
 const bytes=await Bun.file(priorPlan).text();
 assert.equal(hash(bytes),priorPin);
 const plan=JSON.parse(bytes) as {files:{file:string;before:string|null;after:string;bytes:number}[]};
 assert.equal(plan.files.length,8);
 return plan.files;
}

/** 🪢 Selects the exact eight-file delta against the installed single-pass source. */
export async function largerBodyReleaseUpdates(){
 const [updates,plan]=await Promise.all([bodyOwnerIndexUpdates(),releasePlan()]);
 return new Map(plan.map(row=>{
  const target=resolve(root,row.file),source=updates.get(target);
  assert.ok(source,target);
  return [target,source];
 }));
}

if(import.meta.main){
 const [updates,plan]=await Promise.all([bodyOwnerIndexUpdates(),releasePlan()]);
 await standaloneReleaseCommand({app,html:resolve(dirname(app),"index.html"),build:resolve(dirname(app),"build.ts"),
  scope:"ifc-standalone-larger-body-owners",updates,plan:plan.map(row=>{
   const source=updates.get(resolve(root,row.file))!;
   return {file:relative(root,resolve(root,row.file)),before:row.before,after:hash(source),bytes:Buffer.byteLength(source)};
  }),planFile:"ifc-standalone-r402-plan.json"});
}
