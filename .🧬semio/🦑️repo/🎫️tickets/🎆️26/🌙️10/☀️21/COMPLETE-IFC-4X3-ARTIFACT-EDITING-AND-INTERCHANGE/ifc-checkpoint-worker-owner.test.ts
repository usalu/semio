import { expect, test } from "bun:test";
import { CheckpointWorkerOwnerV1 } from "./ifc-checkpoint-worker-owner";

const owner = { spaceId: "s", documentId: "d", clientInstanceId: "c", verifiedSurfaceId: "v", activationGeneration: "1", surfaceKey: "k", surfaceRevision: 3 };
const evidence = { spaceId:"s", documentId:"d", checkpointId:"a".repeat(64), descriptorDigestV1:"b".repeat(64), head:4, aggregateSha256:"c".repeat(64) };
const request = { kind:"checkpoint-observe", owner, sequence:1 } as const;

test("worker rechecks incarnation before releasing a read", async () => {
  let live = true, release!: () => void;
  const gate = new Promise<void>(r => { release = r; }), sent: unknown[] = [];
  const worker = new CheckpointWorkerOwnerV1(() => ({ current: () => live, read: async () => { await gate; return evidence; } }), x => sent.push(x));
  worker.observe(request);
  live = false; release();
  await Bun.sleep(0);
  expect(sent).toEqual([]);
});

test("foreign cancel cannot retire a live operation, exact cancel suppresses late response", async () => {
  let signal!: AbortSignal, release!: () => void;
  const gate = new Promise<void>(r => { release = r; }), sent: unknown[] = [];
  const worker = new CheckpointWorkerOwnerV1(() => ({ current: () => true, read: async s => { signal = s; await gate; return evidence; } }), x => sent.push(x));
  worker.observe(request);
  worker.cancel({ kind:"checkpoint-cancel", owner:{...owner, surfaceRevision:4}, sequence:1 });
  expect(signal.aborted).toBe(false);
  worker.cancel({ kind:"checkpoint-cancel", owner, sequence:1 });
  expect(signal.aborted).toBe(true);
  release(); await Bun.sleep(0);
  expect(sent).toEqual([]);
});

test("retirement cancels all and a scope-mismatched result is never released", async () => {
  const sent: unknown[] = [];
  const worker = new CheckpointWorkerOwnerV1(() => ({ current: () => true, read: async () => ({...evidence,documentId:"elsewhere"}) }), x => sent.push(x));
  worker.observe(request); await Bun.sleep(0);
  expect(sent).toEqual([{kind:"checkpoint-result",owner,sequence:1,outcome:"refused"}]);
  worker.retire();
  worker.observe({...request,sequence:2}); await Bun.sleep(0);
  expect(sent).toHaveLength(1);
});

test("worker releases bounded evidence after the real checkpoint parser verifies fixture bytes", async () => {
  const { default: fixture } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory/🪢️canonical-checkpoint-pair-v1.json");
  const { observeActorCheckpointV1 } = await import("./ifc-actor-checkpoint-observation");
  const item = fixture.pairs.find(row => row.id === "checked-in-multi-record")!;
  const { spaceId, documentId, ...selected } = item.selection;
  const selection = {...selected, aggregateSha256:item.aggregateSha256}, f = selection.baselineFrontier;
  const boundOwner = {...owner, spaceId, documentId};
  const binding = {scope:{spaceId,documentId},selection,acknowledged:{document_id:f.documentId,head_edit_ordinal:f.headEditOrdinal,head_edit_id:f.headEditId,last_commit_seq:f.lastCommitSeq,chain_hash:f.chainHash}};
  const sent: any[] = [];
  const worker = new CheckpointWorkerOwnerV1(() => ({
    current: () => true,
    read: signal => observeActorCheckpointV1({spaceId,documentId,locale:"en",signal,a:{},b:{}} as never, "a", {
      actor:"a",
      async capture() { return {binding,assertCurrent(){}}; },
      async readPair() { return new Response(Buffer.from(item.bodyHex,"hex"),{headers:{"content-type":fixture.mediaType}}); },
    }),
  }), value => sent.push(value));
  worker.observe({kind:"checkpoint-observe",owner:boundOwner,sequence:1});
  for (let i=0; i<100 && sent.length===0; i++) await Bun.sleep(1);
  expect(sent).toHaveLength(1);
  expect(sent[0].outcome).toBe("answered");
  expect(sent[0].evidence.documentId).toBe(documentId);
  expect(sent[0].evidence.head).toBe(f.lastCommitSeq);
  expect(Object.keys(sent[0].evidence).sort()).toEqual(["aggregateSha256","checkpointId","descriptorDigestV1","documentId","head","spaceId"]);
});

test("throwing owner fence is retired without a result or unhandled error", async () => {
  const sent: unknown[]=[];
  const worker=new CheckpointWorkerOwnerV1(()=>({current(){throw Error("retired")},async read(){return evidence}}),x=>sent.push(x));
  expect(()=>worker.observe(request)).not.toThrow();
  await Bun.sleep(0);
  expect(sent).toEqual([]);
});
