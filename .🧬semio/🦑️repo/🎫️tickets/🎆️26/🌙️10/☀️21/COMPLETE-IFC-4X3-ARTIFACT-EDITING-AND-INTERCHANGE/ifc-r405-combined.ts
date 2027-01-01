/** 📦 Plans the private rotation and Type source-demand release against staged R403. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,typeSourceDemandUpdates} from "./ifc-r405-type-source-demand.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const geometry=dirname(planar),prototype=resolve(geometry,"../../🧪️prototype");
const app=resolve(prototype,"app.ts"),edits=resolve(prototype,"source-edits.ts");
const type=resolve(geometry,"certified-type-solid.ts");
const preimages=new Map([
 [edits,"db32f9536904de7d6fb0138d58d3adbc605536083bd3459f25bc3fbb4d633112"],
 [type,"a5ee882da63819b2dd06c71cee136bede2235919d8d7a7234d90723bde956bbe"],
 [app,"11d2e85194a56a11543b80fd416d62f4f3188b177c74e0fb3754088686459e08"],
]);
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");

/** 🧬 Selects the exact three-file release delta in journal order. */
export async function combinedRotationDemandUpdates(){
 const {upstream,delta}=await typeSourceDemandUpdates(),all=new Map([...upstream,...delta]);
 const updates=new Map<string,string>();
 for(const file of preimages.keys()){
  const source=all.get(file);
  assert.ok(source,file);
  updates.set(file,source);
 }
 return {all,updates};
}

if(import.meta.main){
 const {all,updates}=await combinedRotationDemandUpdates();
 const plan=[...updates].map(([file,source])=>({file:relative(process.cwd(),file),before:preimages.get(file)!,after:hash(source),bytes:Buffer.byteLength(source)}));
 await standaloneReleaseCommand({app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-private-rotation-and-type-demand",updates:all,plan,planFile:"ifc-standalone-r405-plan.json"});
}
