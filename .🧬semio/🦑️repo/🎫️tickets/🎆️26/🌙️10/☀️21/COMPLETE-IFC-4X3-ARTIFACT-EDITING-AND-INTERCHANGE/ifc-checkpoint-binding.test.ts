/** 🧾 Verifies IFC witness checkpoints against real binary contracts and exact Hub head values. */
import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import Ajv from "ajv";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory/🪢️canonical-checkpoint-pair-v1.json";
import cases from "./ifc-checkpoint-binding-cases.json";
import schema from "./ifc-checkpoint-binding-cases.schema.json";
import { readIfcCheckpoint,verifyIfcCheckpoint } from "./ifc-checkpoint-binding.ts";

test("proves the exact committed checkpoint and refuses foreign, stale or altered evidence",()=>{
  expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
  for(const vector of cases){
    const row=fixture.pairs.find(item=>item.id===vector.pair)!;
    const {spaceId,documentId,...selection}=row.selection;
    const expected={...selection,aggregateSha256:row.aggregateSha256};
    let scope={spaceId,documentId},bytes=Buffer.from(row.bodyHex,"hex");
    if(vector.case==="foreign space") scope={...scope,spaceId:"another-space"};
    if(vector.case==="foreign document") scope={...scope,documentId:"another-document"};
    if(vector.case==="other descriptor") expected.descriptorDigestV1="44".repeat(32);
    if(vector.case==="search result carried wrong checkpoint") expected.checkpointId="55".repeat(32);
    if(vector.case==="pack payload altered") bytes=Buffer.from(fixture.refusals.find(item=>item.id==="pack-digest-13")!.bodyHex,"hex");
    if(vector.case==="wire terminal truncated") bytes=bytes.subarray(0,-1);
    const committedHead=selection.baselineFrontier.lastCommitSeq+vector.offset;
    const verify=()=>verifyIfcCheckpoint(bytes,scope,expected,committedHead);
    if(vector.expected==="accept"){
      const result=verify();
      const digest=createHash("sha256").update(Buffer.alloc(row.pack.length,row.pack.byte)).update(Buffer.alloc(row.spr.length,row.spr.byte)).digest("hex");
      expect(result).toEqual({spaceId,documentId,checkpointId:expected.checkpointId,descriptorDigestV1:expected.descriptorDigestV1,head:committedHead,aggregateSha256:digest});
    }else if(vector.expected==="head") expect(verify,vector.case).toThrow(/ifc-checkpoint.head/u);
    else if(vector.expected==="digest") expect(verify,vector.case).toThrow(/ifc-checkpoint.pack-digest/u);
    else expect(verify,vector.case).toThrow();
  }
});

const canonicalType=fixture.mediaType;
const checkpointCase=fixture.pairs.find(item=>item.id==="checked-in-multi-record")!;
const {spaceId,documentId,...checkpointSelection}=checkpointCase.selection;
const selection={...checkpointSelection,aggregateSha256:checkpointCase.aggregateSha256};
const frontier=selection.baselineFrontier;
const acknowledged={
  document_id:frontier.documentId,
  head_edit_ordinal:frontier.headEditOrdinal,
  head_edit_id:frontier.headEditId,
  last_commit_seq:frontier.lastCommitSeq,
  chain_hash:frontier.chainHash,
};
const binding={scope:{spaceId,documentId},selection,acknowledged};
const fixtureBody=()=>Buffer.from(checkpointCase.bodyHex,"hex");

test("the actor reader uses the scoped active-checkpoint route and binary media type",async()=>{
  const caller=new AbortController();
  const result=await readIfcCheckpoint(binding,caller.signal,async(path,mediaType,signal)=>{
    expect([path,mediaType]).toEqual([`/spaces/${spaceId}/documents/${documentId}/active-checkpoint/pair`,canonicalType]);
    expect(signal.aborted).toBe(false);
    return new Response(fixtureBody(),{headers:{"content-type":canonicalType}});
  });
  expect(result.head).toBe(binding.acknowledged.last_commit_seq);
  expect(result.aggregateSha256).toBe(checkpointCase.aggregateSha256);
});

test("wrong HTTP route contract releases the rejected response",async()=>{
  for(const [status,headers] of [
    [401,{"content-type":canonicalType}],
    [200,{"content-type":"application/json"}],
    [200,{"content-type":canonicalType,"content-length":String(Number.MAX_SAFE_INTEGER)}],
  ] as const){
    let cancelled=false;
    const body=new ReadableStream<Uint8Array>({cancel(){cancelled=true}});
    const run=readIfcCheckpoint(binding,new AbortController().signal,async()=>new Response(body,{status,headers}));
    await expect(run).rejects.toThrow();
    expect(cancelled).toBe(true);
  }
});

test("cancelled actor read retires an in-flight response without returning evidence",async()=>{
  let pulled=()=>{},cancelled=false;
  const started=new Promise<void>(resolve=>{pulled=resolve});
  const body=new ReadableStream<Uint8Array>({pull(){pulled()},cancel(){cancelled=true}});
  const caller=new AbortController();
  const run=readIfcCheckpoint(binding,caller.signal,async()=>new Response(body,{headers:{"content-type":canonicalType}}));
  await started;
  caller.abort();
  await expect(run).rejects.toThrow();
  expect(cancelled).toBe(true);
});

test("a checkpoint read captures its selection before handing control to transport",async()=>{
  const moving=structuredClone(binding);
  const result=await readIfcCheckpoint(moving,new AbortController().signal,async()=>{
    moving.scope.spaceId="foreign-space";
    moving.selection.checkpointId="66".repeat(32);
    moving.acknowledged.last_commit_seq++;
    return new Response(fixtureBody(),{headers:{"content-type":canonicalType,"content-length":String(fixtureBody().byteLength)}});
  });
  expect(result.spaceId).toBe(spaceId);
  expect(result.checkpointId).toBe(selection.checkpointId);
});

test("a declared body that overruns its boundary cannot produce checkpoint evidence",async()=>{
  const response=new Response(fixtureBody(),{headers:{"content-type":canonicalType,"content-length":"16"}});
  await expect(readIfcCheckpoint(binding,new AbortController().signal,async()=>response)).rejects.toThrow("ifc-checkpoint.body-size");
});

test("aborting before transport returns rejects promptly and closes a response that arrives later",async()=>{
  const caller=new AbortController(),late=Promise.withResolvers<Response>();
  const entered=Promise.withResolvers<void>(),released=Promise.withResolvers<void>();
  const pending=readIfcCheckpoint(binding,caller.signal,async()=>{entered.resolve();return late.promise});
  await entered.promise;
  caller.abort(new Error("actor detached"));
  const observed=await Promise.race([pending.catch(error=>String(error)),Bun.sleep(100).then(()=>null)]);
  const body=new ReadableStream<Uint8Array>({cancel(){released.resolve()}});
  late.resolve(new Response(body,{headers:{"content-type":canonicalType}}));
  expect(await Promise.race([released.promise.then(()=>true),Bun.sleep(100).then(()=>false)])).toBe(true);
  expect(observed).toContain("actor detached");
});

test("aborting a live response does not wait for a transport cancellation acknowledgment",async()=>{
  const caller=new AbortController(),started=Promise.withResolvers<void>(),released=Promise.withResolvers<void>();
  const body=new ReadableStream<Uint8Array>({pull(){started.resolve()},cancel(){return released.promise}},{highWaterMark:0});
  const pending=readIfcCheckpoint(binding,caller.signal,async()=>new Response(body,{headers:{"content-type":canonicalType}}));
  await started.promise;
  caller.abort(new Error("actor detached"));
  const terminal=await Promise.race([pending.catch(error=>String(error)),Bun.sleep(100).then(()=>null)]);
  released.resolve();
  expect(terminal).toContain("actor detached");
  expect(body.locked).toBe(false);
});

test("non-decimal content length and dot path segments fail before evidence is produced",async()=>{
  const spelling="0x"+fixtureBody().length.toString(16);
  const malformed=()=>new Response(fixtureBody(),{headers:{"content-type":canonicalType,"content-length":spelling}});
  const signal=new AbortController().signal;
  await expect(readIfcCheckpoint(binding,signal,async()=>malformed())).rejects.toThrow("ifc-checkpoint.response");
  const wrongScope={...binding,scope:{...binding.scope,documentId:".."}};
  let calls=0;
  await expect(readIfcCheckpoint(wrongScope,signal,async()=>{calls++;return malformed()})).rejects.toThrow("ifc-checkpoint.scope");
  expect(calls).toBe(0);
});

test("the actor reader binds the whole acknowledged frontier before reading a checkpoint",async()=>{
  for(const changed of [
    {document_id:"another-document"},
    {head_edit_ordinal:acknowledged.head_edit_ordinal+1},
    {head_edit_id:"another-edit"},
    {chain_hash:[...acknowledged.chain_hash.slice(0,-1),241]},
    {chain_hash:acknowledged.chain_hash.slice(0,-1)},
  ]){
    const sameSequence={...binding,acknowledged:{...acknowledged,...changed}};
    let requests=0;
    const run=readIfcCheckpoint(sameSequence,new AbortController().signal,async()=>{
      requests++;return new Response(fixtureBody(),{headers:{"content-type":canonicalType}});
    });
    await expect(run).rejects.toThrow("ifc-checkpoint.frontier");
    expect(requests).toBe(0);
  }
});
