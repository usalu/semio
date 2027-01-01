import { expect,test } from "bun:test";
import Ajv from "ajv";
import schema from "./ifc-checkpoint-private-result.schema.json";
import observationSchema from "./ifc-actor-checkpoint-observation.schema.json";
import ownerSchema from "./ifc-checkpoint-owner-wire.schema.json";
import evidenceSchema from "./ifc-checkpoint-full-frontier.schema.json";
import { CheckpointPrivateClientV1 } from "./ifc-checkpoint-private-client";

const owner={spaceId:"s",documentId:"d",clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",surfaceKey:"k",surfaceRevision:1};
const digest="a".repeat(64), frontier={document_id:"d",head_edit_ordinal:3,head_edit_id:"e",last_commit_seq:7,chain_hash:Array(32).fill(6)};
const selection={checkpointId:digest,descriptorDigestV1:digest,aggregateSha256:digest,baselineFrontier:{documentId:"d",headEditOrdinal:3,headEditId:"e",lastCommitSeq:7,chainHash:Array(32).fill(6)}};
const pair={spaceId:"s",documentId:"d",checkpointId:digest,descriptorDigestV1:digest,aggregateSha256:digest,head:7};
const request=(sequence=1)=>({kind:"checkpoint-observe",owner,sequence} as const);
const setup=()=>{
  const actor={},lease={}, responses:unknown[]=[];
  let state={owner,actor,lease,live:true,remoteLive:true,pendingBatches:0,outbox:0,pendingMutations:0,frontier};
  let release!:()=>void;
  const gate=new Promise<void>(r=>release=r);
  const registry=new CheckpointPrivateClientV1(owner,()=>state,async()=>{await gate;return {selection,pair,fresh:true}},v=>responses.push(v));
  return {registry,responses,release,update:(value:Partial<typeof state>)=>{state={...state,...value}}};
};

test("closed result contains only verified full frontier evidence",async()=>{
  const x=setup(), ajv=new Ajv({strict:false}); ajv.addSchema(observationSchema,"ifc-actor-checkpoint-observation.schema.json"); ajv.addSchema(ownerSchema,"ifc-checkpoint-owner-wire.schema.json"); ajv.addSchema(evidenceSchema,"ifc-checkpoint-full-frontier.schema.json");
  const valid=ajv.compile(schema);
  x.registry.observe(request()); x.release(); await Bun.sleep(0);
  expect(x.responses).toHaveLength(1);
  expect(valid(x.responses[0])).toBe(true);
  expect(valid({...x.responses[0] as object,token:"secret"})).toBe(false);
  expect((x.responses[0] as any).evidence.frontier).toEqual(frontier);
});

test("rejects foreign requests, duplicate and reused sequences",async()=>{
  const x=setup();
  x.registry.observe({...request(),owner:{...owner,clientInstanceId:"other"}});
  x.registry.observe(request()); x.registry.observe(request());
  x.release(); await Bun.sleep(0);
  expect(x.responses).toHaveLength(1);
  x.registry.observe(request()); await Bun.sleep(0);
  expect(x.responses).toHaveLength(1);
});

test("cancellation and obsolete actor, lease or frontier suppress late result",async()=>{
  for(const change of [
    (x:ReturnType<typeof setup>)=>x.registry.cancel({kind:"checkpoint-cancel",owner,sequence:1}),
    (x:ReturnType<typeof setup>)=>x.update({actor:{}}),
    (x:ReturnType<typeof setup>)=>x.update({lease:{}}),
    (x:ReturnType<typeof setup>)=>x.update({live:false}),
    (x:ReturnType<typeof setup>)=>x.update({pendingMutations:1}),
    (x:ReturnType<typeof setup>)=>x.update({frontier:{...frontier,last_commit_seq:8}})
  ]){const x=setup();x.registry.observe(request());change(x);x.release();await Bun.sleep(0);expect(x.responses).toEqual([]);}
});

test("unquiescent state, wrong scope and foreign cancel never publish",async()=>{
  for(const patch of [{remoteLive:false},{pendingBatches:1},{outbox:1},{pendingMutations:1},{frontier:{...frontier,chain_hash:[1]}},{owner:{...owner,documentId:"other"}}]){
    const x=setup();x.update(patch);x.registry.observe(request());x.release();await Bun.sleep(0);expect(x.responses).toEqual([]);
  }
  const x=setup();x.registry.observe(request());x.registry.cancel({kind:"checkpoint-cancel",owner:{...owner,surfaceRevision:2},sequence:1});x.release();await Bun.sleep(0);
  expect(x.responses).toHaveLength(1);
});
