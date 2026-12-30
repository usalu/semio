import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
export const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
export const preimage="cdb61354bbdeaca680fad480987786b69186e6cdc712092d620ac7d47cd12b0b";
const input=readFileSync(path,"utf8");if(createHash("sha256").update(input).digest("hex")!==preimage)throw Error("R159 app preimage changed");
const replace=(s:string,before:string,after:string)=>{if(s.split(before).length!==2)throw Error("scalar app anchor: "+before.slice(0,100));return s.replace(before,after);};
let source=replace(input,'  checkPrivateLabel:(revision,tuple,requestId,control)=>session.checkPrivateLabel(revision,tuple,requestId,control),','  checkPrivateLabel:(revision,tuple,requestId,control)=>session.checkPrivateLabel(revision,tuple,requestId,control),\n  checkPrivateScalar:(revision,tuple,requestId,type,control)=>session.checkPrivateScalar(revision,tuple,requestId,type,control),');
source=replace(source,`   return result;
  }
 };
},()=>{},4096,true);`,`   return result;
  },
  editPrivateScalarAtRevision:async(revision,edit,control)=>{
   const current=model;
   if(!current||current.source.edition==="IFC4X3_ADD2"||current.source.session!==session)throw Error("ifc.scalar.stale");
   let entered=false,result:Extract<EditionChange,{kind:"property-scalar"}>|undefined,failure:unknown;
   await operate("applying",async owned=>{
    entered=true;const active=operation?.controller;
    const cancel=()=>{if(operation?.controller===active)active?.abort(control.signal.reason);};
    control.signal.addEventListener("abort",cancel,{once:true});if(control.signal.aborted)cancel();
    try{const applied=await session.editPrivateScalarAtRevision(revision,edit,owned);if(!("kind" in applied)||applied.kind!=="property-scalar")throw Error("ifc.scalar.stale");result=applied;showEditionEdit(current,applied,edit);}
    catch(error){failure=error;throw error;}
    finally{control.signal.removeEventListener("abort",cancel);}
   });
   if(!entered)throw Error("ifc.scalar.busy");
   if(failure!==undefined)throw failure;
   if(!result)throw Error("ifc.scalar.stale");
   return result;
  }
 };
},()=>{},4096,true);`);
source=replace(source,'if(model===current&&!("kind" in change&&change.kind==="property"&&command.kind==="setPrivateLabel"))earlierProperties.invalidate();','if(model===current&&!("kind" in change&&((change.kind==="property"&&command.kind==="setPrivateLabel")||(change.kind==="property-scalar"&&command.kind==="setPrivateScalar"))))earlierProperties.invalidate();');
source=replace(source,'if ("kind" in change && change.kind==="property") { if(model===current)updateControls(); return; }','if ("kind" in change && (change.kind==="property"||change.kind==="property-scalar")) { if(model===current)updateControls(); return; }');
source=replace(source,'      else if (failure instanceof Error && (failure.message === "ifc.name.exchange-length"','      else if (failure instanceof Error && ["ifc.scalar.input","ifc.scalar.range","ifc.scalar.type"].includes(failure.message)) setStatus("error", locale === "de" ? "Der Wert ist ungültig oder außerhalb des Bereichs." : "The value is invalid or outside the supported range.");\n      else if (failure instanceof Error && (failure.message === "ifc.name.exchange-length"');
export {source};
export const postimage=createHash("sha256").update(source).digest("hex");
