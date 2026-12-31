import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import Ajv from "ajv";
import { encodeDocumentBackboneEnvelopeBatchExact } from "@semio-tech/framework-replication";
import { encodeBackboneMessage } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { newArtifactState, handleLocalMsg } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts";
import { artifacts, setWorkerPostTestSink } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import { createTsCloseEndpointV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🛑️close-preparation/🟦️.ts";
import { trackLegacySendV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📬️tracked-legacy-send/🟦️.ts";
import { bindDurableOutbox } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🟦️.ts";
import { AtomicIngressOwnerV1 } from "./outbox-serial-ingress.ts";
import law from "./outbox-dispatch-overlap.fixture.json";

const actor=`hub.v1.${"a".repeat(64)}`, hub={kind:"hub",dataClass:"persistedShared",baseUrl:"http://127.0.0.1:1",spaceId:"space"};
function parts(edit: string): Uint8Array[] {
 const row={mutation_id:`${edit}#0`,document_id:law.document,actor,dependencies:[],observed:null,target:[],diff:{schema:"test.diff",payload:new Uint8Array(70000).fill(1)},inverse:{schema:"test.diff",payload:new Uint8Array([0])},timestamp:{actor:1n,physical_ms:1n,logical:0n},transaction:{id:edit,tool:"draw#original-media"},verb:null,line:null};
 const id=Buffer.from(edit),full=Buffer.concat([Buffer.from([0x80,0,0x47,0,id.length]),id,encodeDocumentBackboneEnvelopeBatchExact([row])]),digest=createHash("sha256").update(full).digest();
 return Array.from({length:Math.ceil(full.length/65536)},(_,ordinal)=>{const head=Buffer.alloc(42);head.set([0x80,0,0x47,1]);head.set(digest,4);head.writeUInt32LE(full.length,36);head.writeUInt16LE(ordinal,40);return new Uint8Array(Buffer.concat([head,full.subarray(ordinal*65536,(ordinal+1)*65536)]));});
}
const msg=(part:Uint8Array)=>({kind:"documentBackbone" as const,message:encodeBackboneMessage({kind:"mutations",envelopes:part})});
test("actual worker preserves consecutive same-document groups and closes after both settle",async()=>{
 const schema={type:"object",required:["document","client","firstGroup","overlapGroup","expected"],properties:{document:{type:"string"},client:{type:"string"},firstGroup:{type:"string"},overlapGroup:{type:"string"},expected:{type:"object",required:["close","stored","retainedMessages"]}}};expect(new Ajv().validate(schema,law)).toBe(true);
 const state=newArtifactState({documentId:law.document,schema:"test.document",actor,bindings:[hub],watchExternal:false} as never,"space/overlap-test",new BroadcastChannel("overlap-test"),law.client);artifacts.set(state.runtimeKey,state);
 Object.assign(state,{actor,hubActorReady:true,currentPack:new Uint8Array(1),currentSpr:new Uint8Array(1),verifiedColdPair:{assertCurrent(){}},frontier:{document_id:law.document,head_edit_ordinal:0,head_edit_id:"",last_commit_seq:0,chain_hash:Array(32).fill(0)},executionTargetLease:{live:true,fields:()=>({grant:{write:true}})}});
 const stored=new Set<string>();bindDurableOutbox(state,{append:(rows:readonly {id:string}[])=>rows.forEach(row=>stored.add(row.id)),remove:(ids:readonly string[])=>ids.forEach(id=>stored.delete(id))} as never);setWorkerPostTestSink(()=>{});
 const receipts:any[]=[], close=createTsCloseEndpointV1({lookup:()=>state,client:()=>law.client,settle:async()=>true,close:()=>{},post:r=>receipts.push(r)});
 const dispatch=(part:Uint8Array)=>{let task:Promise<void>|undefined;expect(close.admit(state,()=>task=trackLegacySendV1(state,law.client,()=>handleLocalMsg(state,msg(part))))).toBe(true);return task!};
 const a=parts(law.firstGroup),b=parts(law.overlapGroup),entered=Promise.withResolvers<void>(),release=Promise.withResolvers<void>();
 const subtle=crypto.subtle,descriptor=Object.getOwnPropertyDescriptor(subtle,"digest"),original=subtle.digest.bind(subtle);
 Object.defineProperty(subtle,"digest",{configurable:true,value:async (...args:Parameters<SubtleCrypto["digest"]>)=>{entered.resolve();await release.promise;return original(...args)}});
 try{
  expect([a.length,b.length]).toEqual([2,2]);await dispatch(a[0]!);
  const first=dispatch(a[1]!);await entered.promise;
  let settled=false;
  const second=dispatch(b[0]!),third=dispatch(b[1]!);
  const completed=Promise.allSettled([first,second,third]).then(results=>{settled=true;return results;});
  close.prepare({documentId:law.document,spaceId:"space",clientInstanceId:law.client,requestId:"close"});
  await Promise.resolve();
  const beforeRelease={settled,receipts:receipts.length,stored:[...stored]};
  release.resolve();
  const results=await completed;
  for(let turn=0;turn<40&&!receipts.length;turn++)await Promise.resolve();
  expect(beforeRelease).toEqual({settled:false,receipts:0,stored:[]});
  expect(results.map(result=>result.status)).toEqual(["fulfilled","fulfilled","fulfilled"]);
  expect(receipts.map(r=>r.status)).toEqual([law.expected.close]);
  expect([...stored]).toEqual(law.expected.stored);
  expect(state.pendingDocumentBackboneMessages).toBe(law.expected.retainedMessages);
 }finally{
  release.resolve();if(descriptor)Object.defineProperty(subtle,"digest",descriptor);else Reflect.deleteProperty(subtle,"digest");artifacts.delete(state.runtimeKey);state.channel.close();setWorkerPostTestSink(null);
 }
});


test("detached per-owner ordered admission keeps two atomic groups whole while close waits",async()=>{
 const state=newArtifactState({documentId:law.document,schema:"test.document",actor,bindings:[hub],watchExternal:false} as never,"space/ordered-overlap",new BroadcastChannel("ordered-overlap"),law.client);artifacts.set(state.runtimeKey,state);
 Object.assign(state,{actor,hubActorReady:true,currentPack:new Uint8Array(1),currentSpr:new Uint8Array(1),verifiedColdPair:{assertCurrent(){}},frontier:{document_id:law.document,head_edit_ordinal:0,head_edit_id:"",last_commit_seq:0,chain_hash:Array(32).fill(0)},executionTargetLease:{live:true,fields:()=>({grant:{write:true}})}});
 const stored:string[][]=[];bindDurableOutbox(state,{append:(rows:readonly {id:string}[])=>stored.push(rows.map(row=>row.id)),remove:()=>{}} as never);setWorkerPostTestSink(()=>{});
 const receipts:any[]=[], close=createTsCloseEndpointV1({lookup:()=>state,client:()=>law.client,settle:async()=>false,close:()=>{},post:r=>receipts.push(r)}), owner=new AtomicIngressOwnerV1(state,law.client,16), completed:string[]=[];
 const dispatch=(id:string,part:Uint8Array)=>{let task:Promise<void>|undefined;expect(close.admit(state,()=>task=trackLegacySendV1(state,law.client,()=>owner.submit(id,()=>handleLocalMsg(state,msg(part)))))).toBe(true);return task!.then(()=>{completed.push(id)})};
 const a=parts(law.firstGroup),b=parts(law.overlapGroup),entered=Promise.withResolvers<void>(),release=Promise.withResolvers<void>();
 const subtle=crypto.subtle,descriptor=Object.getOwnPropertyDescriptor(subtle,"digest"),original=subtle.digest.bind(subtle);
 Object.defineProperty(subtle,"digest",{configurable:true,value:async (...args:Parameters<SubtleCrypto["digest"]>)=>{entered.resolve();await release.promise;return original(...args)}});
 try{
  await dispatch("a0",a[0]!);const first=dispatch("a1",a[1]!);await entered.promise;
  const second=dispatch("b0",b[0]!),third=dispatch("b1",b[1]!);
  await expect(owner.submit("b0",async()=>{})).rejects.toThrow("atomic-ingress.not-admitted");
  close.prepare({documentId:law.document,spaceId:"space",clientInstanceId:law.client,requestId:"close"});
  await Promise.resolve();expect([completed,receipts,stored]).toEqual([["a0"],[],[]]);
  release.resolve();await Promise.all([first,second,third]);
  for(let turn=0;turn<20&&!receipts.length;turn++)await Promise.resolve();
  expect(completed).toEqual(["a0","a1","b0","b1"]);
  expect(stored).toEqual([["atomic-a#0"],["atomic-b#0"]]);
  expect(state.pendingDocumentBackboneMessages).toBe(4);
  expect(receipts.map(r=>r.status)).toEqual(["unsaved"]);
  const later=new AtomicIngressOwnerV1(state,law.client,2),start=Promise.withResolvers<void>(),hold=Promise.withResolvers<void>(),started:string[]=[];
  const inflight=later.submit("c0",async()=>{started.push("c0");start.resolve();await hold.promise});await start.promise;
  const queued=later.submit("c1",async()=>{started.push("c1")});later.retire();hold.resolve();await inflight;
  await expect(queued).rejects.toThrow("atomic-ingress.stale-owner");expect(started).toEqual(["c0"]);
 }finally{release.resolve();if(descriptor)Object.defineProperty(subtle,"digest",descriptor);else Reflect.deleteProperty(subtle,"digest");artifacts.delete(state.runtimeKey);state.channel.close();setWorkerPostTestSink(null);}
});
