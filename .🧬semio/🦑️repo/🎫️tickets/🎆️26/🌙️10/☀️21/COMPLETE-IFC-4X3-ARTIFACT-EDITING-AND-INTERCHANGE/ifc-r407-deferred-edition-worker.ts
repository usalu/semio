/** 🛠️ Defers the earlier IFC edit engine until an earlier-edition request arrives. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,texturedTypeCacheUpdates} from "./ifc-r406-textured-type-cache.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const root=resolve(dirname(planar),"../../🧪️prototype");
const app=resolve(root,"app.ts"),worker=resolve(root,"edition-worker.ts"),earlier=resolve(root,"edition-worker-earlier.ts");
const workerPin="a85e3850401afe2ce813365c1a47e632ff8bb8e04d0d723557f614fc327ab3c9";
const appPin="561eeb2e952dae75d7fbbe589d97ea5609603bbca65a24139b8f15451ee21d24";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function replace(text:string,anchor:string,result:string){
 assert.equal(text.split(anchor).length,2,anchor);
 return text.replace(anchor,()=>result);
}

/** 🚚 Splits bootstrap dispatch and earlier-edition state while sharing one request gate. */
export async function deferredEditionWorkerUpdates(){
 const liveApp=await Bun.file(app).text(),base=new Map<string,string>();
 if(hash(liveApp)!==appPin){
  const overlay=await texturedTypeCacheUpdates();
  for(const [file,source] of [...overlay.base,...overlay.delta])base.set(file,source);
 }
 assert.equal(hash(base.get(app)??liveApp),appPin);
 const source=await Bun.file(worker).text();
 assert.equal(hash(source),workerPin);
 assert.equal(await Bun.file(earlier).exists(),false);
 const body=source.indexOf("type PreviewLength="),listener=source.indexOf("worker.onmessage = async");
 const selected=source.indexOf('    if(data.kind==="selected-source"){',listener);
 const finish=source.indexOf("\n  }\n  catch (failure)",selected);
 assert.ok(body>0&&listener>body&&selected>listener&&finish>selected);
 const imports=source.slice(0,body).trimEnd().split("\n");
 const bootstrapIds=["ifcSourceIdentity","planSnapshotBatches","readIfc4x3StepWorkerPreview","IfcStepError","hostContinuations",
  "detectIfcEdition","IfcUtf8Error","EditionMessage"];
 const bootImports=imports.filter(line=>bootstrapIds.some(id=>line.includes(id)))
  .map(line=>line.startsWith("import type { ForkChange")?'import type { EditionMessage, EditionRequest } from "./edition.ts";':
   line.includes("IfcUtf8Error")?line.replace("IfcUtf8Error, readIfcUtf8","IfcUtf8Error"):line);
 assert.equal(bootImports.length,8);
 const earlierImports=imports.filter(line=>!["ifcSourceIdentity","planSnapshotBatches","readIfc4x3StepWorkerPreview","IfcStepError"].some(id=>line.includes(id)))
  .map(line=>line.includes("ifcEditionFailureReason")?line.replace("detectIfcEdition, probeIfcEdition, ifcEditionFailureReason","detectIfcEdition"):
   line.includes("IfcUtf8Error")?line.replace("IfcUtf8Error, readIfcUtf8","readIfcUtf8"):line);
 let earlierBody=source.slice(body,listener);
 const ack=earlierBody.indexOf("let snapshotAck:"),workerDecl=earlierBody.indexOf("type PropertyWorkControl",ack);
 assert.ok(ack>0&&workerDecl>ack);
 earlierBody=earlierBody.slice(0,ack)+'const worker = globalThis as unknown as {postMessage: (message: EditionMessage) => void};\n\n'+earlierBody.slice(workerDecl);
 earlierBody=replace(earlierBody,"let busy = false;\n","");
 const dispatch=source.slice(selected,finish).replace(/^  /gmu,"");
 const earlierSource=earlierImports.join("\n")+"\n\n"+earlierBody+`type EarlierRequest=Exclude<EditionRequest,{kind:"detect-ready"|"detect"|"ifc4x3-ack"|"ifc4x3-preview"}>;

/** 🧬 Handles an earlier-edition request from the owning dedicated worker. */
export async function handleEarlierEditionRequest(data:EarlierRequest):Promise<void>{
  latest = -Infinity;
`+dispatch+"\n}\n";
 const beginDecl=source.indexOf("let snapshotAck:"),endDecl=source.indexOf("type PropertyWorkControl",beginDecl);
 const fromProgress=source.indexOf("let busy = false;"),toProgress=source.indexOf("function state(",fromProgress);
 assert.ok(beginDecl>0&&endDecl>beginDecl&&fromProgress>endDecl&&toProgress>fromProgress);
 const bootSource=bootImports.join("\n")+"\n\n"+source.slice(beginDecl,endDecl)+source.slice(fromProgress,toProgress)+source.slice(listener,selected)+
  '    return await (await import("./edition-worker-earlier.ts")).handleEarlierEditionRequest(data);'+source.slice(finish);
 return {base,delta:new Map([[earlier,earlierSource],[worker,bootSource]])};
}

if(import.meta.main){
 const {base,delta}=await deferredEditionWorkerUpdates();
 const plan=[...delta].map(([file,source])=>({file:relative(process.cwd(),file),before:file===earlier?null:workerPin,
  after:hash(source),bytes:Buffer.byteLength(source)}));
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-deferred-earlier-edition",updates:new Map([...base,...delta]),plan,planFile:"ifc-standalone-r407-plan.json"});
}
