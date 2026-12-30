import assert from "node:assert/strict";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {encodeDocumentArchiveBytes} from "@semio-tech/framework/wire-contracts";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost";
const {helper:heldHelper}=await import("./dwg-original-save-held-draft.mjs");
let helper=heldHelper;
helper=helper.replace('"../../📂️picked-file-opening/🟦️.ts"',JSON.stringify(pathToFileURL(resolve(base,"📂️picked-file-opening/🟦️.ts")).href));
const code=new Bun.Transpiler({loader:"ts"}).transformSync(helper);
const original=await import("data:text/javascript;base64,"+Buffer.from(code).toString("base64"));
const {keepArtifactOpeningV1}=await import(pathToFileURL(resolve(base,"🗂️local-catalog/📥️artifact/💾️opening/🟦️.ts")).href);
const archive={parent_pack:[1,2],parent_spr:[3],members:[]},baseline=encodeDocumentArchiveBytes(archive);
for(const mode of ["success","refused","thrown","cancel"]) {
 const controller=new AbortController(),owner={},source=new Blob(["AC1024sample"]);let closed=false,unlisted=false;
 const run=keepArtifactOpeningV1({name:"x.dwg",schema:"stdio.dwg",surface:{pluginId:"stdio-cad",appId:"editor"},dataDir:"/tmp/virtual",nowMs:1,signal:controller.signal,current:()=>true,progress:()=>{},
 identity:async()=>({parent_document_id:"doc"}),archive:async()=>archive,write:async()=>true,attach:async()=>({runtimeKey:"doc",clientInstanceId:"client"}),record:async()=>true,
 publish:async()=>{let bound=false;try{original.holdOriginalNaturalFileV1(owner,"s.stdio.dwg@ac1024",source,baseline);bound=true;if(mode==="cancel")controller.abort(Error("cancelled"));controller.signal.throwIfAborted();if(mode==="thrown")throw Error("failed");const result=mode!=="refused";if(!result&&bound)original.forgetOriginalNaturalFileV1(owner);return result}catch(error){if(bound)original.forgetOriginalNaturalFileV1(owner);throw error}},
 close:async()=>{closed=true},unlist:async()=>{unlisted=true},report:()=>{}});
 if(mode==="success")assert.equal(await run,true);else{await assert.rejects(run);assert.ok(closed&&unlisted)}
 const selected=await original.findOriginalNaturalFileV1(owner,"s.stdio.dwg@ac1024",baseline,new AbortController().signal);
 assert.equal(selected!==null,mode==="success",mode);
}
console.log("real keep owner + in-memory proposed helper: 4/4 publication/abort discard cases");
const identity={app_instance_id:7,parent_document_id:"doc",base_revision:10n};
for(const [id,before,after,current,expected] of [
 ["same",identity,identity,identity,true],
 ["different-revision",identity,{...identity,base_revision:11n},identity,false],
 ["replaced-after",identity,identity,{...identity,parent_document_id:"other"},false],
 ["wrong-instance",identity,identity,{...identity,app_instance_id:8},false],
 ["missing-document",{...identity,parent_document_id:null},{...identity,parent_document_id:null},{...identity,parent_document_id:null},false]
])assert.equal(original.sameOriginalNaturalRevisionV1(7,before,after,current),expected,id);
console.log("held helper exact revision identity: 5/5 cases");