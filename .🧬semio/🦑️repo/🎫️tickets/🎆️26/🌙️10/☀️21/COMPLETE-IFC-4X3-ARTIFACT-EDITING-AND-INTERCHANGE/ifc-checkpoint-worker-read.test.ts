import { expect, test } from "bun:test";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory/🪢️canonical-checkpoint-pair-v1.json";
import { readBoundedExecutionTargetBody } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📥️execution-target-read/🟦️.ts";
import { readCheckpointWorkerV1 } from "./ifc-checkpoint-worker-read";
const item=fixture.pairs.find(x=>x.id==="checked-in-multi-record")!;
const {spaceId,documentId,...selected}=item.selection, selection={...selected,aggregateSha256:item.aggregateSha256}, f=selection.baselineFrontier;
const frontier={document_id:f.documentId,head_edit_ordinal:f.headEditOrdinal,head_edit_id:f.headEditId,last_commit_seq:f.lastCommitSeq,chain_hash:f.chainHash};
const bytes=()=>Uint8Array.from(Buffer.from(item.bodyHex,"hex"));

test("fixed scoped read uses actual bounded body owner and browser parser", async () => {
  const calls: unknown[]=[];
  const result=await readCheckpointWorkerV1({scope:{spaceId,documentId},selection,frontier,signal:new AbortController().signal,assertCurrent(){}, readBody:readBoundedExecutionTargetBody,
    async fetch(path,init,options){ calls.push({path,init,signal:options.signal}); return new Response(bytes(),{headers:{"content-type":fixture.mediaType,"content-length":String(item.bodyHex.length/2)}}); }});
  expect(calls).toHaveLength(1);
  expect((calls[0] as any).path).toBe(`/spaces/${encodeURIComponent(spaceId)}/documents/${encodeURIComponent(documentId)}/active-checkpoint/pair`);
  expect((calls[0] as any).init.method).toBe("GET");
  expect(result.head).toBe(frontier.last_commit_seq);
});

test("wrong frontier and retired owner do not release evidence", async () => {
  let calls=0,live=true;
  const ports={scope:{spaceId,documentId},selection,frontier,signal:new AbortController().signal,assertCurrent(){if(!live)throw Error("retired")},readBody:readBoundedExecutionTargetBody,
    async fetch(){calls++;live=false;return new Response(bytes(),{headers:{"content-type":fixture.mediaType}});}};
  await expect(readCheckpointWorkerV1({...ports,frontier:{...frontier,last_commit_seq:frontier.last_commit_seq+1}})).rejects.toThrow();
  expect(calls).toBe(0);
  await expect(readCheckpointWorkerV1(ports)).rejects.toThrow("retired");
});

test("cancellation during the actual bounded reader retires the pending read", async () => {
  const stop = new AbortController(), started = Promise.withResolvers<void>();
  let cancelled = false;
  const stream = new ReadableStream<Uint8Array>({pull(){started.resolve();return new Promise<void>(()=>{});},cancel(){cancelled=true;}});
  const pending = readCheckpointWorkerV1({scope:{spaceId,documentId},selection,frontier,signal:stop.signal,assertCurrent(){},readBody:readBoundedExecutionTargetBody,
    async fetch(){return new Response(stream,{headers:{"content-type":fixture.mediaType,"content-length":String(item.bodyHex.length/2)}});}});
  await started.promise; stop.abort();
  await expect(pending).rejects.toThrow();
  expect(cancelled).toBe(true);
});

test("noncanonical response is refused", async () => {
  const ports={scope:{spaceId,documentId},selection,frontier,signal:new AbortController().signal,assertCurrent(){},readBody:readBoundedExecutionTargetBody,
    async fetch(){return new Response(bytes(),{headers:{"content-type":"application/octet-stream"}});}};
  await expect(readCheckpointWorkerV1(ports)).rejects.toThrow("checkpoint.response");
});

test("early refusal cancels the unread response body", async () => {
  let cancelled=false;
  const stream=new ReadableStream<Uint8Array>({cancel(){cancelled=true;}});
  await expect(readCheckpointWorkerV1({scope:{spaceId,documentId},selection,frontier,signal:new AbortController().signal,assertCurrent(){},readBody:readBoundedExecutionTargetBody,
    async fetch(){return new Response(stream,{headers:{"content-type":"text/plain"}});}})).rejects.toThrow("checkpoint.response");
  expect(cancelled).toBe(true);
});

test("owner mailbox composes the fixed read and emits only nonsecret evidence", async () => {
  const {CheckpointWorkerOwnerV1}=await import("./ifc-checkpoint-worker-owner");
  const owner={spaceId,documentId,clientInstanceId:"client",verifiedSurfaceId:"surface",activationGeneration:"1",surfaceKey:"body",surfaceRevision:1};
  const sent:any[]=[];
  const worker=new CheckpointWorkerOwnerV1(()=>({current:()=>true,read:signal=>readCheckpointWorkerV1({scope:{spaceId,documentId},selection,frontier,signal,assertCurrent(){},readBody:readBoundedExecutionTargetBody,
    async fetch(){return new Response(bytes(),{headers:{"content-type":fixture.mediaType,"content-length":String(item.bodyHex.length/2)}});}})}),reply=>sent.push(reply));
  worker.observe({kind:"checkpoint-observe",owner,sequence:1});
  for(let i=0;i<100 && !sent.length;i++)await Bun.sleep(1);
  expect(sent).toHaveLength(1);
  expect(sent[0].outcome).toBe("answered");
  expect(Object.keys(sent[0].evidence).sort()).toEqual(["aggregateSha256","checkpointId","descriptorDigestV1","documentId","head","spaceId"]);
});
