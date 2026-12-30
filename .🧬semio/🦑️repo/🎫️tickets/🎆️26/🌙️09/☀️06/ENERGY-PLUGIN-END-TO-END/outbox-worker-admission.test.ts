import {afterEach,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {encodeDocumentBackboneEnvelopeBatchExact} from "@semio-tech/framework-replication";
import {encodeBackboneMessage} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import {handleLocalMsg,newArtifactState} from "./🗑️generated/outbox-generation/lifecycle-run.ts";
import {bindDurableOutbox} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🟦️.ts";
import {artifacts,setWorkerPostTestSink} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import fixture from "./outbox-worker-admission.fixture.json";
import {durableOutbox} from "./🗑️generated/outbox-generation/owner.ts";
import {IndexedDbDouble} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";

const domain={id:"operation-1",actor:"local",document:fixture.documentId,schemaVersion:"fixture.schema",deps:[],payloadHash:"0",diff:{schemaId:"fixture.schema",payload:{id:"operation-1"}},inverse:{targetOperation:"operation-1",inverseDiff:{schemaId:"fixture.schema",payload:null},baseVersion:0,dependencies:[],undoPolicy:"exactBaseOnly"}};
const exact=(grouped:boolean)=>({mutation_id:"operation-1",document_id:fixture.documentId,actor:"local",dependencies:[],observed:null,target:[],diff:{schema:"fixture.schema",payload:new Uint8Array([1])},inverse:{schema:"fixture.schema",payload:new Uint8Array([0])},timestamp:{actor:1n,physical_ms:1n,logical:0n},transaction:grouped?{id:"tx-1",tool:"draw#original-media"}:null,verb:null,line:null});
function message(kind:string){
 if(kind==="localMutations")return {kind,envelopes:[domain]};
 const batch=encodeDocumentBackboneEnvelopeBatchExact([exact(kind==="atomic") as never]);
 let envelopes:Uint8Array=batch;
 if(kind==="atomic"){const id=Buffer.from("atomic-1"),full=Buffer.concat([Buffer.from([0x80,0,0x47,0,id.length]),id,batch]);const header=Buffer.alloc(42);header.set([0x80,0,0x47,1]);header.set(createHash("sha256").update(full).digest(),4);header.writeUInt32LE(full.length,36);header.writeUInt16LE(0,40);envelopes=new Uint8Array(Buffer.concat([header,full]));}
 return {kind:"documentBackbone",message:encodeBackboneMessage({kind:"mutations",envelopes})};
}
afterEach(()=>{setWorkerPostTestSink(null);artifacts.clear();});
for(const scenario of fixture.cases)for(const kind of fixture.messages)test(`${scenario.name}: ${kind}`,async()=>{
 const bindings=scenario.binding==="none"?[]:scenario.binding==="browser"?[{kind:"browser",dataClass:"persistedLocalOnly",key:"entry",epoch:1}]:[{kind:"folder",dataClass:"persistedLocalOnly",path:"/fixture"}];
 const sent:unknown[]=[],appends:unknown[]=[];setWorkerPostTestSink(value=>sent.push(value));
 const state=newArtifactState({documentId:fixture.documentId,schema:"fixture.schema",actor:"local",bindings,watchExternal:false} as never,fixture.documentId,{postMessage:()=>{},close:()=>{}} as never,"client");
 artifacts.set(state.runtimeKey,state);
 if("pendingFailure" in scenario && scenario.pendingFailure)state.status={...state.status,writeFailure:{code:"edit-not-stored"}};
 if(scenario.readOnly)state.executionTargetLease={live:true,fields:()=>({grant:{write:false}})} as never;
 if(scenario.writer!=="absent")bindDurableOutbox(state,{writer:"w",admissionReady:()=>scenario.writer==="error"?Promise.reject(new Error("storage")):Promise.resolve(scenario.writer==="ready"),append:(rows:unknown)=>appends.push(rows),remove:()=>{}} as never);
 await handleLocalMsg(state,message(kind) as never);
 const rejection=sent.map((value:any)=>value?.event).find((event:any)=>event?.kind==="commandOutcome");
 if(scenario.accepted){if("pendingFailure" in scenario && scenario.pendingFailure)expect(state.status.writeFailure?.code).toBe("edit-not-stored");expect(rejection).toBeUndefined();expect(state.pendingMutations.length).toBe(1);if(scenario.writer==="ready")expect(appends).toHaveLength(1);}
 else{expect(rejection?.outcome?.kind).toBe("rejected");expect(rejection?.outcome?.code).toBe(scenario.code);expect(state.pendingMutations).toHaveLength(0);expect(appends).toHaveLength(0);if(scenario.code==="local.outbox-not-ready")expect(state.status.writeFailure?.code).toBe("edit-not-stored");}
});

for(const kind of fixture.messages)test(`an actual superseded writer refuses ${kind} before admission`,async()=>{
 const idb=new IndexedDbDouble(),scope={user:"local",document:fixture.documentId};
 const box=durableOutbox({factory:idb.factory}),writer=await box.writer(scope),page=durableOutbox({factory:idb.factory});
 const events:unknown[]=[];setWorkerPostTestSink(value=>events.push(value));
 const state=newArtifactState({documentId:fixture.documentId,schema:"fixture.schema",actor:"local",bindings:[{kind:"browser",dataClass:"persistedLocalOnly",key:"entry",epoch:1}],watchExternal:false} as never,fixture.documentId,{postMessage:()=>{},close:()=>{}} as never,"client");
 artifacts.set(state.runtimeKey,state);bindDurableOutbox(state,writer);await page.discard(scope);
 await handleLocalMsg(state,message(kind) as never);
 const rejected=events.map((value:any)=>value?.event).find((event:any)=>event?.kind==="commandOutcome");
 expect(rejected?.outcome?.code).toBe("local.outbox-not-ready");expect(state.pendingMutations).toHaveLength(0);expect(state.status.writeFailure?.code).toBe("edit-not-stored");await writer.close();
});
