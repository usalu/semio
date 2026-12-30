import assert from "node:assert/strict";
import fs from "node:fs";
import ts from "typescript";
import Ajv from "ajv";
const script=fs.readFileSync(new URL("selected-media-handoff-anchors.mjs",import.meta.url),"utf8");
const changes=JSON.parse(script.match(/const changes = ([\s\S]*?);\nconst outputs = new Map\(\);/)[1]);
const outputs=new Map();
for(const c of changes){let s=c.create??outputs.get(c.file)??fs.readFileSync(c.file,"utf8");if(c.append!==undefined)s+=c.append;else if(c.from!==undefined){assert.equal(s.split(c.from).length,2);s=s.replace(c.from,()=>c.to)}outputs.set(c.file,s)}
for(const [file,s] of outputs)if(/\.tsx?$/.test(file)){const result=ts.transpileModule(s,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022},reportDiagnostics:true});assert.deepEqual(result.diagnostics.filter(x=>x.category===ts.DiagnosticCategory.Error),[])}
const entry=[...outputs].find(([name])=>name.includes("🧬️schema/🔣️.json"));const schema=JSON.parse(entry[1]);
const root="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff";const base=JSON.parse(fs.readFileSync(root+"/🧪️tests/🧫️fixtures/🔣️.json","utf8"));
const request=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/request"});
const result=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/result"});
const value={...base.request,payload:{kind:"selected-media-export",bytes:[1]}};assert.equal(request(value),true);assert.equal(request({...value,payload:{...value.payload,bytes:[]}}),false);assert.equal(request({...value,payload:{...value.payload,bytes:Array(16385).fill(0)}}),false);assert.equal(request({...value,payload:{...value.payload,extra:true}}),false);
const reply={...base.acknowledged,mutationCount:0,commit:null,selectedMediaFrame:[1]};assert.equal(result(reply),true);assert.equal(result({...reply,selectedMediaFrame:Array(16385).fill(0)}),false);assert.equal(result({...reply,started:{operationId:"1",generation:"1"}}),false);assert.equal(result({...reply,outcome:"rejected",reason:"bad"}),false);

function load(s, resolve) { const result=ts.transpileModule(s,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,esModuleInterop:true}}); const exports={}; new Function("require","exports",result.outputText)(resolve,exports); return exports; }
const handoffSource=[...outputs].find(([name])=>name.endsWith("🎯️action-handoff/🟦️.ts"))[1];
const api=load(handoffSource,id=>{if(id.includes("segmented-download"))return {admitSegmentedDownloadOperationId:()=>{},SEGMENTED_DOWNLOAD_CONTRACT:{chunkBytes:4096}};if(id.includes("claimed-download"))return {CLAIMED_DOWNLOAD_LIMITS:{pageBytes:4096}};return {}});
const enc=value=>new TextEncoder().encode(JSON.stringify(value,(_,v)=>typeof v==="bigint"?{big:v.toString()}:v));
const dec=bytes=>JSON.parse(new TextDecoder().decode(bytes),(_,v)=>v&&typeof v==="object"&&Object.keys(v).length===1&&v.big!==undefined?BigInt(v.big):v);
const codec={encodeAppCommand:enc,decodeAppCommand:dec,encodeAppFrame:enc,decodeAppFrame:dec};
const mailboxSource=[...outputs].find(([name])=>name.endsWith("📮️requests/🟦️.ts"))[1];
class Witnesses { started(){} close(){} cancel(){} }
const {BrowserActorActionMailboxV1}=load(mailboxSource,id=>{if(id.includes("app-channel"))return codec;if(id==="../🟦️.ts")return api;if(id.includes("commit-witness"))return {CommitWitnessReceiversV1:Witnesses};return {}});
const {kind,payload,actionSequence,...owner}=base.request;let sent;const mailbox=new BrowserActorActionMailboxV1(value=>{sent=value});
const pending=mailbox.selectedMediaPort(owner).readAppDocumentIdentity(owner.instanceId);
const identity={app_instance_id:owner.instanceId,parent_document_id:"doc",base_revision:9n};
const frame=seq=>[...enc({DocumentIdentity:{in_reply_to:BigInt(seq),identity}})];
const accepted={...base.acknowledged,...owner,actionSequence:sent.actionSequence,mutationCount:0,commit:null,selectedMediaFrame:frame(sent.actionSequence)};
assert.equal(mailbox.settle({...accepted,selectedMediaFrame:frame(sent.actionSequence+1)}),false);
assert.equal(mailbox.settle({...accepted,activationGeneration:"42"}),false);
assert.equal(mailbox.settle(accepted),true);assert.deepEqual(await pending,identity);mailbox.close("done");
console.log("selected mailbox: 8 schema checks, 3 correlation checks and TypeScript syntax passed");
