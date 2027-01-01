import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./ifc-checkpoint-full-frontier.schema.json";
import { correlateCheckpointObservationV1 } from "./ifc-checkpoint-full-frontier";

const digest = "a".repeat(64), owner = {spaceId:"s",documentId:"d",clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",surfaceKey:"k",surfaceRevision:1};
const frontier = {document_id:"d",head_edit_ordinal:3,head_edit_id:"e",last_commit_seq:7,chain_hash:Array(32).fill(6)};
const selection = {checkpointId:digest,descriptorDigestV1:digest,aggregateSha256:digest,baselineFrontier:{documentId:"d",headEditOrdinal:3,headEditId:"e",lastCommitSeq:7,chainHash:Array(32).fill(6)}};
const pair = {spaceId:"s",documentId:"d",checkpointId:digest,descriptorDigestV1:digest,aggregateSha256:digest,head:7};
const input = () => ({owner, currentOwner:owner, frontier, selection, pair, fresh:true, quiescent:true, cancelled:false});
const validate = new Ajv({strict:false}).compile(schema);

test("full frontier evidence conforms to independent JSON schema", () => {
  const result = correlateCheckpointObservationV1(input());
  expect(validate(result)).toBe(true);
  expect(result.frontier).toEqual(frontier);
  expect(Object.keys(result).sort()).toEqual(["aggregateSha256","checkpointId","descriptorDigestV1","documentId","frontier","spaceId"]);
  expect(validate({...result, token:"secret"})).toBe(false);
});

test("rejects stale, foreign, cancelled, and every frontier or pair mismatch", () => {
  for (const change of [
    {fresh:false},{quiescent:false},{cancelled:true},{currentOwner:{...owner,surfaceRevision:2}},
    {frontier:{...frontier,document_id:"other"}},{frontier:{...frontier,head_edit_ordinal:4}},
    {frontier:{...frontier,head_edit_id:"other"}},{frontier:{...frontier,last_commit_seq:8}},
    {frontier:{...frontier,chain_hash:Array(32).fill(7)}},{pair:{...pair,checkpointId:"b".repeat(64)}},
    {pair:{...pair,descriptorDigestV1:"b".repeat(64)}},{pair:{...pair,aggregateSha256:"b".repeat(64)}},
    {pair:{...pair,head:8}},{pair:{...pair,spaceId:"other"}}
  ]) expect(() => correlateCheckpointObservationV1({...input(),...change})).toThrow();
});

test("correlates an actually decoded fixture pair with the full selected frontier", async () => {
  const {default:fixture}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory/🪢️canonical-checkpoint-pair-v1.json");
  const {readBoundedExecutionTargetBody}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📥️execution-target-read/🟦️.ts");
  const {readCheckpointWorkerV1}=await import("./ifc-checkpoint-worker-read");
  const item=fixture.pairs.find(x=>x.id==="checked-in-multi-record")!;
  const {spaceId,documentId,...rest}=item.selection, selected={...rest,aggregateSha256:item.aggregateSha256}, f=selected.baselineFrontier;
  const full={document_id:f.documentId,head_edit_ordinal:f.headEditOrdinal,head_edit_id:f.headEditId,last_commit_seq:f.lastCommitSeq,chain_hash:f.chainHash};
  const held={...owner,spaceId,documentId};
  const verified=await readCheckpointWorkerV1({scope:{spaceId,documentId},selection:selected,frontier:full,signal:new AbortController().signal,assertCurrent(){},readBody:readBoundedExecutionTargetBody,
    async fetch(){return new Response(Uint8Array.from(Buffer.from(item.bodyHex,"hex")),{headers:{"content-type":fixture.mediaType}});}});
  const result=correlateCheckpointObservationV1({owner:held,currentOwner:held,frontier:full,selection:selected,pair:verified,fresh:true,quiescent:true,cancelled:false});
  expect(validate(result)).toBe(true);
  expect(result.frontier).toEqual(full);
  expect(result.frontier).not.toBe(full);
});
