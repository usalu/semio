/** 🛠️ Lets the dedicated worker detect STEP headers before loading native geometry. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,deferredEditionWorkerUpdates} from "./ifc-r407-deferred-edition-worker.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const root=resolve(dirname(planar),"../../🧪️prototype");
const app=resolve(root,"app.ts"),worker=resolve(root,"edition-worker.ts"),earlier=resolve(root,"edition-worker-earlier.ts");
const workerPin="a85e3850401afe2ce813365c1a47e632ff8bb8e04d0d723557f614fc327ab3c9";
const r407Worker="c71c8f5b1625eafe51aa239826c10271a22a80f624f357aef5563c51d68aa302";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function replace(text:string,anchor:string,result:string){
 assert.equal(text.split(anchor).length,2,anchor);
 return text.replace(anchor,()=>result);
}

/** 🚚 Defers both worker evaluators while retaining one header dispatcher. */
export async function thinHeaderWorkerUpdates(){
 const {base,delta:previous}=await deferredEditionWorkerUpdates(),boot=previous.get(worker)!;
 assert.equal(hash(boot),r407Worker);
 let updated=replace(boot,'import {readIfc4x3StepWorkerPreview} from "../🚪️io/geometry.ts";\n',"");
 updated=replace(updated,'        const source=data.source,result=await readIfc4x3StepWorkerPreview(source),',
  '        const {readIfc4x3StepWorkerPreview}=await import("../🚪️io/geometry.ts");\n        const source=data.source,result=await readIfc4x3StepWorkerPreview(source),');
 return {base,delta:new Map([[earlier,previous.get(earlier)!],[worker,updated]])};
}

if(import.meta.main){
 const {base,delta}=await thinHeaderWorkerUpdates();
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-thin-header-worker",updates:new Map([...base,...delta]),
  plan:[...delta].map(([file,source])=>({file:relative(process.cwd(),file),before:file===earlier?null:workerPin,
   after:hash(source),bytes:Buffer.byteLength(source)})),planFile:"ifc-standalone-r408-plan.json"});
}
