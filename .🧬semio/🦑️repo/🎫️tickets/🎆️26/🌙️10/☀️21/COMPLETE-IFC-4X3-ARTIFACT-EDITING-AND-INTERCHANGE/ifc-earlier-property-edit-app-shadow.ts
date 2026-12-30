import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
export const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const input=readFileSync(path,"utf8");
export const preimage="3f0bef27ee79e02784e56c4baaed458e3ebd81357fba2e5c2de58cc4637c5c4d";
if(createHash("sha256").update(input).digest("hex")!==preimage)throw Error("R158 app changed");
const replace=(s:string,before:string,after:string)=>{if(s.split(before).length!==2)throw Error("edit app anchor: "+before.slice(0,100));return s.replace(before,after);};
let source=replace(input,`  readProperties:(product,requestId,control)=>session.readProperties(product,requestId,control),
  editPropertyAtRevision:async()=>{throw Error("Property editing is not enabled");}
 };
},()=>{},4096,false);`,`  readProperties:(product,requestId,control)=>session.readProperties(product,requestId,control),
  checkPrivateLabel:(revision,tuple,requestId,control)=>session.checkPrivateLabel(revision,tuple,requestId,control),
  editPropertyAtRevision:async(revision,edit,control)=>{
   const current=model;
   if(!current||current.source.edition==="IFC4X3_ADD2"||current.source.session!==session)throw Error("ifc.label.stale");
   let entered=false,result:Extract<EditionChange,{kind:"property"}>|undefined,failure:unknown;
   await operate("applying",async owned=>{
    entered=true;const active=operation?.controller;
    const cancel=()=>{if(operation?.controller===active)active?.abort(control.signal.reason);};
    control.signal.addEventListener("abort",cancel,{once:true});if(control.signal.aborted)cancel();
    try{const applied=await session.editPropertyAtRevision(revision,edit,owned);if(!("kind" in applied)||applied.kind!=="property")throw Error("ifc.label.stale");result=applied;showEditionEdit(current,applied,edit);}
    catch(error){failure=error;throw error;}
    finally{control.signal.removeEventListener("abort",cancel);}
   });
   if(!entered)throw Error("ifc.label.busy");
   if(failure!==undefined)throw failure;
   if(!result)throw Error("ifc.label.stale");
   return result;
  }
 };
},()=>{},4096,true);`);
source=replace(source,'  if(model===current)earlierProperties.invalidate();\n  if (model === current) { updateAcceptedEdits(true); editIdentity = {}; }','  if(model===current&&!(\"kind\" in change&&change.kind===\"property\"&&command.kind===\"setPrivateLabel\"))earlierProperties.invalidate();\n  if (model === current) { updateAcceptedEdits(true); editIdentity = {}; }');
source=replace(source,'  rememberAcceptedCommand(current, command);\n  if ("kind" in change) {','  rememberAcceptedCommand(current, command);\n  if ("kind" in change && change.kind==="property") { if(model===current)updateControls(); return; }\n  if ("kind" in change) {');
export {source};
export const postimage=createHash("sha256").update(source).digest("hex");
