/** 🧪 Checks the proposed fresh owner boundary with production parsers and binary custody. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import targetFixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧪️tests/🧫️fixtures/🔏️document-execution-target-lease-v1/🔣️.json";
import pairFixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory/🪢️canonical-checkpoint-pair-v1.json";
import schema from "./ifc-fresh-selection-owner.schema.json";
import {readBoundedExecutionTargetBody} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📥️execution-target-read/🟦️.ts";
import {parseDocumentExecutionTargetLeaseFieldsV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🔏️document-open/🟦️.ts";
import {verifyIfcCheckpoint} from "./ifc-checkpoint-binding.ts";
import {observeFreshCheckpointV1,virtualFreshSelectionAnchorsV1} from "./ifc-fresh-selection-owner.ts";
const item=pairFixture.pairs.find(x=>x.id==="checked-in-multi-record")!,{spaceId,documentId,...cp}=item.selection;
const target=()=>{const t=structuredClone(targetFixture.manifest);t.scope={spaceId,documentId};t.descriptorDigestV1=cp.descriptorDigestV1;t.checkpoint={...cp,aggregateSha256:item.aggregateSha256};return parseDocumentExecutionTargetLeaseFieldsV1(t);};
const owner=()=>({spaceId,documentId,clientInstanceId:"client",verifiedSurfaceId:target().surface.surfaceId,activationGeneration:"1",surfaceKey:"body",surfaceRevision:1});
const frontier=()=>{const f=cp.baselineFrontier;return {document_id:f.documentId,head_edit_ordinal:f.headEditOrdinal,head_edit_id:f.headEditId,last_commit_seq:f.lastCommitSeq,chain_hash:[...f.chainHash]};};
const fixture=()=>({schema:"semio.hub.checkpoint-observation/v1",version:1,expiresAtUnixMs:Date.now()+15000,target:target()});
const reply=(value:unknown)=>new Response(JSON.stringify(value),{headers:{"content-type":"application/json"}});
const setup=()=>{let live=true,select=0,pairs=0;const controller=new AbortController();let response=fixture(),second=fixture();return {controller,retire:()=>{live=false},change:(x:typeof response)=>{second=x},calls:()=>({select,pairs}),ports:{owner:owner(),lease:target(),frontier:frontier(),signal:controller.signal,assertCurrent(){if(!live)throw Error("retired");},async readSelection(){return reply(++select===1?response:second)},readBody:readBoundedExecutionTargetBody,async fetch(){pairs++;return new Response(Uint8Array.from(Buffer.from(item.bodyHex,"hex")),{headers:{"content-type":pairFixture.mediaType}});}}};};
test("typed selection is read again after real canonical pair verification and releases only bounded evidence",async()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture())).toBe(true);const x=setup(),result=await observeFreshCheckpointV1(x.ports);expect(x.calls()).toEqual({select:2,pairs:1});expect(result).toEqual(verifyIfcCheckpoint(Uint8Array.from(Buffer.from(item.bodyHex,"hex")),{spaceId,documentId},target().checkpoint,frontier().last_commit_seq));expect(result.checkpointId).toBe(cp.checkpointId);expect(result.aggregateSha256).toBe(item.aggregateSha256);expect(Object.keys(result).sort()).toEqual(["aggregateSha256","checkpointId","descriptorDigestV1","documentId","head","spaceId"]);
});
test("changed owner, exact frontier, selection, target and leaked capability fail before release",async()=>{
 for(const change of ["checkpoint","identity","revision","target","secret"]){const x=setup(),next=fixture();if(change==="checkpoint")next.target.checkpoint.checkpointId="a".repeat(64);if(change==="identity")next.target.checkpoint.baselineFrontier.headEditId="other";if(change==="revision")next.target.revalidation.sessionGeneration!++;if(change==="target")next.target.surface.appId="other";if(change==="secret")(next as any).receipt="secret";x.change(next);await expect(observeFreshCheckpointV1(x.ports)).rejects.toThrow();expect(x.calls().pairs).toBe(1);}
});
test("retirement and cancellation across acquisition suppress late results",async()=>{
 for(const mode of ["retire","cancel"]){const x=setup(),entered=Promise.withResolvers<void>(),release=Promise.withResolvers<void>();const pending=observeFreshCheckpointV1({...x.ports,async readSelection(){entered.resolve();await release.promise;return reply(fixture());}});await entered.promise;if(mode==="retire"){x.retire();release.resolve();}else x.controller.abort();await expect(pending).rejects.toThrow();release.resolve();expect(x.calls().pairs).toBe(0);}
});
test("source anchors exhibit the real state-mutating plan issue boundary",async()=>{
 const source=await Bun.file("🌎️hub/🏗️bootstrap/🔑️access-grants/🦀️.rs").text(),result=virtualFreshSelectionAnchorsV1(source);expect(result).toContain("get_active_artifact_checkpoint");expect(result).toContain("state.document_open_plans.issue");expect(result.indexOf("get_active_artifact_checkpoint")).toBeLessThan(result.indexOf("state.document_open_plans.issue"));
});

test("bounded selection decoding refuses oversize, wrong media and lost owner during pair read",async()=>{
 for(const mode of ["oversize","media"]){const x=setup();await expect(observeFreshCheckpointV1({...x.ports,async readSelection(){return new Response(mode==="oversize"?"x".repeat(65_537):"{}",{headers:{"content-type":mode==="media"?"text/plain":"application/json"}})}})).rejects.toThrow();expect(x.calls().pairs).toBe(0);}
 const x=setup();await expect(observeFreshCheckpointV1({...x.ports,async fetch(){x.retire();return new Response(Uint8Array.from(Buffer.from(item.bodyHex,"hex")),{headers:{"content-type":pairFixture.mediaType}});}})).rejects.toThrow();
});

test("changed owner during final acquisition and altered canonical bytes never publish",async()=>{
 const x=setup(),entered=Promise.withResolvers<void>(),release=Promise.withResolvers<void>();let reads=0;
 const pending=observeFreshCheckpointV1({...x.ports,async readSelection(){if(++reads===1)return reply(fixture());entered.resolve();await release.promise;return reply(fixture());}});await entered.promise;x.retire();release.resolve();await expect(pending).rejects.toThrow();
 const y=setup();await expect(observeFreshCheckpointV1({...y.ports,async fetch(){const bytes=Uint8Array.from(Buffer.from(item.bodyHex,"hex"));bytes[bytes.length-1]^=1;return new Response(bytes,{headers:{"content-type":pairFixture.mediaType}});}})).rejects.toThrow();expect(y.calls().select).toBe(1);
});
test("cancellation interrupts a stalled final selection without exposing an accepted pair",async()=>{
 const x=setup(),entered=Promise.withResolvers<void>();let reads=0;const pending=observeFreshCheckpointV1({...x.ports,async readSelection(){if(++reads===1)return reply(fixture());entered.resolve();return await new Promise<Response>(()=>{});}});await entered.promise;x.controller.abort();await expect(pending).rejects.toThrow();expect(reads).toBe(2);
});

test("the existing ticket mailbox releases only bounded evidence after both selections",async()=>{
 const {CheckpointWorkerOwnerV1}=await import("./ifc-checkpoint-worker-owner.ts"),x=setup(),sent:unknown[]=[];
 const worker=new CheckpointWorkerOwnerV1(()=>({current:()=>true,read:signal=>observeFreshCheckpointV1({...x.ports,signal:AbortSignal.any([x.controller.signal,signal])})}),message=>sent.push(message));
 worker.observe({kind:"checkpoint-observe",owner:x.ports.owner,sequence:1});for(let i=0;i<100&&!sent.length;i++)await Bun.sleep(1);
 expect(sent).toHaveLength(1);expect(x.calls()).toEqual({select:2,pairs:1});const result=sent[0] as {outcome:string;evidence:Record<string,unknown>};expect(result.outcome).toBe("answered");expect(result.evidence.checkpointId).toBe(cp.checkpointId);expect(JSON.stringify(result)).not.toContain("receipt");worker.retire();
});
