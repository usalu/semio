import assert from "node:assert/strict";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {dialectCoordinate,parseDialectCoordinate} from "@semio-tech/framework";
import {encodeDocumentArchiveBytes} from "@semio-tech/framework/wire-contracts";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost";
const load=async path=>import(pathToFileURL(resolve(base,path)).href);
const {routePickedFileV1,openPickedFileV1}=await load("📂️picked-file-opening/🟦️.ts");
const {keepArtifactOpeningV1}=await load("🗂️local-catalog/📥️artifact/💾️opening/🟦️.ts");
const {stageOriginalNaturalFileV1,originalNaturalPrefixMatchesV1,holdOriginalNaturalFileV1,findOriginalNaturalFileV1}=await load("📤️document-transfer-tabs/📥️original-natural-file/🟦️.ts");
const path="/Users/ueli/.l/3f08/c/5e001d52ae6f/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/📜️artifact-definition.json";
const definition=await Bun.file(path).json();
const revisions=definition.representations.map(r=>({kindId:r.standard.split(".").at(-1),...r.sniff}));
const catalog={descriptors:()=>[{kindId:"ac1024",shortId:"dwg",aliases:[],mimes:["image/vnd.dwg"],extensions:[".dwg"]}],artifactRefOf:kind=>"s.stdio.dwg@"+kind+"/*",revisionsOf:()=>revisions};
const route=await routePickedFileV1(catalog,{name:"fixture.dwg",type:"image/vnd.dwg"},async()=>new TextEncoder().encode("AC1024"));
assert.equal(route.kind,"routed");assert.deepEqual(route.confirmedRevision,{artifactRef:"s.stdio.dwg@ac1024/*",prefix:"AC1024"});
assert.equal(dialectCoordinate(parseDialectCoordinate(route.confirmedRevision.artifactRef)),dialectCoordinate({artifactKind:"s.stdio.dwg",standard:"ac1024",subset:"*"}));
const archive={parent_pack:[1,2],parent_spr:[3,4],members:[]}, baseline=encodeDocumentArchiveBytes(archive), source=new Blob(["AC1024sample"]);
for(const mode of ["success","replacement","cancel-attach","refuse-publish"]){
 const controller=new AbortController(), state={attached:false,closed:false,unlisted:false,revision:"one"}, entry={id:mode};
 const staged=await stageOriginalNaturalFileV1(source,controller.signal,()=>{});
 assert.ok(await originalNaturalPrefixMatchesV1(staged,route.confirmedRevision.prefix,controller.signal));
 const task=keepArtifactOpeningV1({name:"fixture.dwg",schema:"stdio.dwg",surface:{pluginId:"stdio-cad",appId:"editor"},dataDir:"/tmp/virtual",nowMs:1,signal:controller.signal,current:()=>true,progress:()=>{},
   identity:async()=>({parent_document_id:"doc"}),archive:async()=>archive,write:async()=>true,
   attach:async()=>{state.attached=true;if(mode==="cancel-attach")controller.abort(Error("cancelled"));return {runtimeKey:"doc",clientInstanceId:"client"}},
   record:async()=>true,
   publish:async()=>{if(mode==="replacement")state.revision="two";if(state.revision==="one")holdOriginalNaturalFileV1(entry,"s.stdio.dwg@ac1024",staged,baseline);return mode!=="refuse-publish"},
   close:async()=>{state.closed=true},unlist:async()=>{state.unlisted=true},report:()=>{}});
 if(mode==="cancel-attach"||mode==="refuse-publish"){
   await assert.rejects(task);assert.ok(state.closed);if(mode==="refuse-publish")assert.ok(state.unlisted);
 }else{
   assert.equal(await task,true);
   const result=await findOriginalNaturalFileV1(entry,"s.stdio.dwg@ac1024",baseline,new AbortController().signal);
   assert.equal(result!==null,mode==="success");
   assert.equal(await findOriginalNaturalFileV1({},"s.stdio.dwg@ac1024",baseline,new AbortController().signal),null);
   const edited=Uint8Array.from(baseline);edited[edited.length-1]^=1;
   assert.equal(await findOriginalNaturalFileV1(entry,"s.stdio.dwg@ac1024",edited,new AbortController().signal),null);
 }
}
console.log("frozen AC1024 route + real keep/retire helper with synthetic owner: 4/4 lifecycle cases");
for(const mode of ["oversize","cancel-stage"]) {
 const controller=new AbortController(), counters={stage:0,imported:0,committed:0,outcome:""};
 const file=new File([new Uint8Array((1<<20)+1)],"fixture.dwg",{type:"image/vnd.dwg"});
 await openPickedFileV1({
   select:async()=>file,claim:()=>true,release:()=>{},
   track:()=>({signal:controller.signal,cancel:()=>controller.abort(Error("cancelled")),finish:()=>{},progress:()=>controller.abort(Error("cancelled"))}),
   route:async()=>route,resolveOwner:async()=>({}),
   admit:()=>mode==="oversize"?"file-too-large":null,
   importInto:async(_owner,picked,task)=>{counters.stage++;await stageOriginalNaturalFileV1(picked,task.signal,task.progress);counters.imported++;return 1},
   commit:async()=>{counters.committed++;return true},destroy:async()=>{},report:()=>{},notify:outcome=>{counters.outcome=outcome.kind}
 });
 assert.equal(counters.outcome,mode==="oversize"?"refused":"cancelled");
 assert.equal(counters.stage,mode==="oversize"?0:1);assert.equal(counters.imported,0);assert.equal(counters.committed,0);
}
console.log("real picked-file lifecycle: oversize refused before staging; staged-page cancellation did not import or commit");const {readOwnedDocumentArchiveV1}=await load("🗄️shell-uri-documents/🔸️open-document/🔏️archive-owner/🟦️.ts");
for (const mode of ["same","replacement","wrong-document","duplicate"]) {
 const entry={documentId:"doc",session:{pluginId:"stdio-cad",instanceId:7},persistence:{writable:true}};
 const map=new Map([["doc",entry]]);
 if(mode==="duplicate")map.set("duplicate",{...entry});
 const port={readAppDocumentIdentity:async()=>({app_instance_id:7,parent_document_id:mode==="wrong-document"?"other":"doc"}),
   readAppDocumentArchive:async()=>{if(mode==="replacement")map.set("doc",{...entry});return archive}};
 const read=await readOwnedDocumentArchiveV1(port,entry,"doc",map);
 if(mode==="same")assert.deepEqual(encodeDocumentArchiveBytes(read),baseline);else assert.equal(read,null);
}
console.log("real archive-owner selector: same encoded baseline, changed owner/document and duplicate refused (4/4)");