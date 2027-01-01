/** 🛠️ Rejects unrecognized earlier IFC worker edit commands before touching history. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,thinHeaderWorkerUpdates} from "./ifc-r408-thin-header-worker.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const root=resolve(dirname(planar),"../../🧪️prototype");
const app=resolve(root,"app.ts"),worker=resolve(root,"edition-worker.ts"),earlier=resolve(root,"edition-worker-earlier.ts");
const workerPin="a85e3850401afe2ce813365c1a47e632ff8bb8e04d0d723557f614fc327ab3c9";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function replace(text:string,anchor:string,result:string){
 assert.equal(text.split(anchor).length,2,anchor);
 return text.replace(anchor,()=>result);
}

/** 🚦 Retains explicit Undo and Redo actions behind the original revision check. */
export async function guardedEditionWorkerUpdates(){
 const {base,delta:previous}=await thinHeaderWorkerUpdates();
 let handler=previous.get(earlier)!;
 handler=replace(handler,'  const owner=editor.owner;\n  const control:PropertyWorkControl=',`  if(!edit||typeof edit!=="object"||Array.isArray(edit)||typeof edit.kind!=="string")throw Error("ifc.worker.edit-kind");
  const owner=editor.owner;
  const control:PropertyWorkControl=`);
 handler=replace(handler,'  return edit.kind === "undo" ? await owner.undoControlled(revision,control) : await owner.redoControlled(revision,control);',
  `  if(edit.kind==="undo")return await owner.undoControlled(revision,control);
  if(edit.kind==="redo")return await owner.redoControlled(revision,control);
  throw Error("ifc.worker.edit-kind");`);
 return {base,delta:new Map([[earlier,handler],[worker,previous.get(worker)!]])};
}

if(import.meta.main){
 const {base,delta}=await guardedEditionWorkerUpdates();
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-guarded-edition-worker",updates:new Map([...base,...delta]),
  plan:[...delta].map(([file,source])=>({file:relative(process.cwd(),file),before:file===earlier?null:workerPin,
   after:hash(source),bytes:Buffer.byteLength(source)})),planFile:"ifc-standalone-r409-plan.json"});
}
