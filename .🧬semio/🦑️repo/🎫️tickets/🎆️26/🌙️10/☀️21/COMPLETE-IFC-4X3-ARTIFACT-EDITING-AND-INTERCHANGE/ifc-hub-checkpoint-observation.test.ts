/** 🧪 Validates scoped manifest and canonical-pair custody using shared directory fixtures. */
import {expect,test} from "bun:test";
import targetFixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧪️tests/🧫️fixtures/🔏️document-execution-target-lease-v1/🔣️.json";
import pairFixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory/🪢️canonical-checkpoint-pair-v1.json";
import {parseDocumentExecutionTargetLeaseFieldsV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🔏️document-open/🟦️.ts";
import {verifyIfcCheckpoint} from "./ifc-checkpoint-binding.ts";
const item=pairFixture.pairs.find(x=>x.id==="checked-in-multi-record")!,{spaceId,documentId,...cp}=item.selection;
const target=()=>{const t=structuredClone(targetFixture.manifest);t.scope={spaceId,documentId};t.descriptorDigestV1=cp.descriptorDigestV1;t.checkpoint={...cp,aggregateSha256:item.aggregateSha256};return parseDocumentExecutionTargetLeaseFieldsV1(t);};
const owner=()=>({spaceId,documentId,clientInstanceId:"client",verifiedSurfaceId:target().surface.surfaceId,activationGeneration:"1",surfaceKey:"body",surfaceRevision:1});
const frontier=()=>{const f=cp.baselineFrontier;return {document_id:f.documentId,head_edit_ordinal:f.headEditOrdinal,head_edit_id:f.headEditId,last_commit_seq:f.lastCommitSeq,chain_hash:[...f.chainHash]};};

import {readDocumentCheckpointEvidenceV1 as observeHubCheckpointV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🔍️checkpoint-observation/🟦️.ts";

const manifestPath = "/spaces/"+encodeURIComponent(spaceId)+"/documents/"+encodeURIComponent(documentId)+"/execution-target/manifest";
const pairPath = "/spaces/"+encodeURIComponent(spaceId)+"/documents/"+encodeURIComponent(documentId)+"/active-checkpoint/pair";
const reply=(value:unknown)=>new Response(JSON.stringify(value),{headers:{"content-type":"application/json"}});
const bytes=()=>Uint8Array.from(Buffer.from(item.bodyHex,"hex"));
function setup() {
 const controller=new AbortController(),calls:string[]=[];
 let retired=false,select=0;
 const ports:Parameters<typeof observeHubCheckpointV1>[0]={
  owner:owner(),lease:target(),frontier:frontier(),signal:controller.signal,
  assertCurrent(){if(retired)throw Error("retired");},
  async fetch(path,init,options){
   calls.push(path);
   expect(options.admit()).toBe(true);
   expect(options.retain()).toBe(true);
   if(path===manifestPath){
    expect(init.method).toBe("POST");
    expect(JSON.parse(String(init.body))).toEqual({schema:"semio.hub.document-open-intent/v1",version:1,
     scope:{spaceId,documentId},clientInstanceId:"client",requestedSurfaceId:ports.owner.verifiedSurfaceId});
    return await state.manifest(++select);
   }
   expect(path).toBe(pairPath);
   expect(init.method).toBe("GET");
   expect(init.body).toBeUndefined();
   return new Response(bytes(),{headers:{"content-type":pairFixture.mediaType}});
  },
 };
 const state={ports,calls,controller,retire:()=>{retired=true;},manifest:async(_index:number)=>reply(target())};
 return state;
}
test("reads the Hub manifest, canonical pair and exact manifest again using scoped requests",async()=>{
 const x=setup(),result=await observeHubCheckpointV1(x.ports);
 expect(x.calls).toEqual([manifestPath,pairPath,manifestPath]);
 expect(result).toEqual(verifyIfcCheckpoint(bytes(),{spaceId,documentId},target().checkpoint,frontier().last_commit_seq));
 expect(Object.keys(result).sort()).toEqual(["aggregateSha256","checkpointId","descriptorDigestV1","documentId","head","spaceId"]);
});
test("accepts a replaced checkpoint only when it matches the settled actor frontier",async()=>{
 const x=setup(),lease={...x.ports.lease,checkpoint:{...x.ports.lease.checkpoint!,checkpointId:"a".repeat(64)}};
 expect((await observeHubCheckpointV1({...x.ports,lease})).checkpointId).toBe(cp.checkpointId);
 const stale={...x.ports.frontier,head_edit_id:"stale"};
 await expect(observeHubCheckpointV1({...x.ports,lease,frontier:stale})).rejects.toThrow("checkpoint-observation.frontier");
});
test("a new checkpoint advances the directory version within one verified membership",async()=>{
 const x=setup(),current=target();
 const earlierRevision=current.revalidation.directoryRevision-1;
 const lease={...x.ports.lease,checkpoint:{...x.ports.lease.checkpoint!,checkpointId:"a".repeat(64)},
  revalidation:{...x.ports.lease.revalidation,directoryRevision:earlierRevision,membershipGeneration:earlierRevision}};
 x.manifest=async()=>reply({...current,revalidation:{...current.revalidation,membershipGeneration:lease.revalidation.membershipGeneration}});
 const result=await observeHubCheckpointV1({...x.ports,lease});
 expect(result).toEqual(verifyIfcCheckpoint(bytes(),{spaceId,documentId},current.checkpoint,frontier().last_commit_seq));
 expect(x.calls).toEqual([manifestPath,pairPath,manifestPath]);
});
test("rejects malformed, unauthorized, stale or oversized selection before requesting pair bytes",async()=>{
 for(const kind of ["wrapped","secret","frontier","session","membership","large","media","unauthorized"]){
  const x=setup();
  x.manifest=async()=>{
   const value=target();
   if(kind==="wrapped")return reply({target:value});
   if(kind==="secret")return reply({...value,receipt:"disallowed"});
   if(kind==="frontier")return reply({...value,checkpoint:{...value.checkpoint!,baselineFrontier:{...value.checkpoint!.baselineFrontier,headEditId:"changed"}}});
   if(kind==="session")return reply({...value,revalidation:{...value.revalidation,sessionGeneration:value.revalidation.sessionGeneration!+1}});
   if(kind==="membership")return reply({...value,revalidation:{...value.revalidation,membershipGeneration:value.revalidation.membershipGeneration+1}});
   if(kind==="large")return new Response(" ".repeat(8193),{headers:{"content-type":"application/json"}});
   if(kind==="media")return new Response(JSON.stringify(value),{headers:{"content-type":"text/plain"}});
   if(kind==="unauthorized")return new Response(null,{status:403});
   return reply(value);
  };
  await expect(observeHubCheckpointV1(x.ports)).rejects.toThrow();
  expect(x.calls).toEqual([manifestPath]);
 }
});
test("an unrelated directory append leaves the selected checkpoint valid",async()=>{
 const x=setup(),current=target();
 x.manifest=async index=>reply({...current,revalidation:{...current.revalidation,directoryRevision:current.revalidation.directoryRevision+index}});
 const observed=await observeHubCheckpointV1(x.ports);
 expect(observed).toEqual(verifyIfcCheckpoint(bytes(),{spaceId,documentId},current.checkpoint,frontier().last_commit_seq));
 expect(x.calls).toEqual([manifestPath,pairPath,manifestPath]);
});
test("the second manifest cannot move backward in directory history",async()=>{
 const x=setup(),current=target();
 x.manifest=async index=>reply({...current,revalidation:{...current.revalidation,directoryRevision:current.revalidation.directoryRevision+3-index}});
 await expect(observeHubCheckpointV1(x.ports)).rejects.toThrow("checkpoint-observation.changed");
 expect(x.calls).toEqual([manifestPath,pairPath,manifestPath]);
});
test("changed final selection fails closed and an abort closes a late response",async()=>{
 const x=setup();
 x.manifest=async index=>{
  const value=target();
  if(index===2)return reply({...value,checkpoint:{...value.checkpoint!,checkpointId:"a".repeat(64)}});
  return reply(value);
 };
 await expect(observeHubCheckpointV1(x.ports)).rejects.toThrow("checkpoint-observation.changed");
 const y=setup(),enter=Promise.withResolvers<void>(),response=Promise.withResolvers<Response>(),cancelled=Promise.withResolvers<void>();
 y.manifest=async index=>{if(index===1)return reply(target());enter.resolve();return await response.promise;};
 const pending=observeHubCheckpointV1(y.ports);
 await enter.promise;
 y.controller.abort();
 await expect(pending).rejects.toThrow();
 response.resolve(new Response(new ReadableStream({cancel(){cancelled.resolve();}})));
 await cancelled.promise;
 const z=setup();
 z.manifest=async index=>{if(index===2)z.retire();return reply(target());};
 await expect(observeHubCheckpointV1(z.ports)).rejects.toThrow("retired");
});
test("the mounted Hub route selects against current scope without issuing an open plan",async()=>{
 const route=await Bun.file("\u{1f30e}\uFE0Fhub/\u{1f3d7}\uFE0Fbootstrap/\u{1f6e3}\uFE0Froutes/\u{1f980}\uFE0F.rs").text();
 expect(route).toContain('"/spaces/{space_id}/documents/{id}/execution-target/manifest", post(issue_document_execution_target_manifest)');
 const hub=await Bun.file("\u{1f30e}\uFE0Fhub/\u{1f3d7}\uFE0Fbootstrap/\u{1f511}\uFE0Faccess-grants/\u{1f980}\uFE0F.rs").text();
 const selection=hub.slice(hub.indexOf("pub async fn document_execution_target_selection("),hub.indexOf("pub async fn issue_document_execution_target_manifest("));
 expect(selection).toContain("get_active_artifact_checkpoint");
 expect(selection).toContain("DirectoryJson(fields)");
 expect(selection).toContain("document_open_revalidation(&state, &scope, &subject, directory_revision).await?;");
 expect(selection).not.toContain("document_open_plans.issue");
});

test("the actor mailbox publishes only pair evidence from the real manifest shape",async()=>{
 const {CheckpointWorkerOwnerV1}=await import("./ifc-checkpoint-worker-owner.ts");
 const x=setup(),result=Promise.withResolvers<unknown>();
 const worker=new CheckpointWorkerOwnerV1(()=>({
  current:()=>true,
  read:signal=>observeHubCheckpointV1({...x.ports,signal:AbortSignal.any([x.controller.signal,signal])}),
 }),reply=>result.resolve(reply));
 try{
  worker.observe({kind:"checkpoint-observe",owner:x.ports.owner,sequence:1});
  expect(await result.promise).toEqual({kind:"checkpoint-result",owner:x.ports.owner,sequence:1,outcome:"answered",
   evidence:verifyIfcCheckpoint(bytes(),{spaceId,documentId},target().checkpoint,frontier().last_commit_seq)});
  expect(x.calls).toEqual([manifestPath,pairPath,manifestPath]);
 }finally{worker.retire();}
});

test("the mounted observation uses the private session and rechecks the actor before delivery",async()=>{
 const x=setup(),controller=new AbortController(),retirement=new AbortController();
 const {artifacts,artifactRuntimeKey}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts");
 const {acceptBrowserSessionAuthority,clearHubSessionCapability,hubSessionFetch,installHubSessionCapability}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🔐️hub-session/🟦️.ts");
 const {DOCUMENT_CHECKPOINT_OBSERVE_CAPABILITY_V1,observeMountedDocumentCheckpointV1}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🔍️checkpoint-observation/🟦️.ts");
 const authority=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧪️tests/🧫️fixtures/🪪️session-authority-v1/🔣️.json");
 const key=artifactRuntimeKey(documentId,spaceId)!;
 const state={
  closed:false,openClientInstanceId:"client",socket:{},browserActorReservation:{},docAbort:controller,frontier:frontier(),
  status:{remote:{kind:"live"}},pendingBatches:new Map(),outbox:[],pendingMutations:[],
  executionTargetLease:{fields:target,retirement:retirement.signal,assertBrowserActorCurrent(){retirement.signal.throwIfAborted();}},
 } as unknown as Parameters<typeof observeMountedDocumentCheckpointV1>[0];
 const prior=globalThis.fetch;
 const selected=authority.default.rows.find(row=>row.accepted)!.value;
 const sessionValue={...selected,expiresAt:Date.now()+60_000};
 const sessionPath="/_semio/hub/auth/sessions/me";
 let actorRetired=false;
 try{
  clearHubSessionCapability();
  expect(installHubSessionCapability("session.v1."+"1".repeat(32)+"."+"a".repeat(64))).toBe(true);
  globalThis.fetch=Object.assign(async (input:RequestInfo|URL,init?:RequestInit)=>{
   const pathname=String(input);
   if(pathname.endsWith(sessionPath))return reply(sessionValue);
   const scoped=[manifestPath,pairPath].find(path=>pathname.endsWith(path))!;
   expect(scoped).toBeDefined();
   expect(new Headers(init?.headers).get("authorization")?.startsWith("Bearer session.v1.")).toBe(true);
   return await x.ports.fetch(scoped,init??{},{timeoutMs:1000,signal:controller.signal,admit:()=>true,retain:()=>true}) as Response;
  },{preconnect:prior.preconnect}) as typeof globalThis.fetch;
  await hubSessionFetch(sessionPath,{method:"GET"},{timeoutMs:1_000,accept:acceptBrowserSessionAuthority});
  artifacts.set(key,state);
  const mounted=await observeMountedDocumentCheckpointV1(state,owner(),controller.signal,()=>{
   if(actorRetired)throw Error("actor retired");
  });
  expect(JSON.parse(mounted.answer)).toEqual(verifyIfcCheckpoint(bytes(),{spaceId,documentId},target().checkpoint,frontier().last_commit_seq));
  expect(x.calls).toEqual([manifestPath,pairPath,manifestPath]);
  const {documentWorkerTestDependenciesV1}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts");
  const {BrowserDocumentQueryMailbox}=await import("../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🔍️document-query/mailbox.ts");
  const priorVitest=process.env.VITEST;
  const worker=(()=>{
   process.env.VITEST="true";
   try{return documentWorkerTestDependenciesV1();}
   finally{if(priorVitest===undefined)delete process.env.VITEST;else process.env.VITEST=priorVitest;}
  })();
  Object.assign(state.browserActorReservation!,{observeCheckpoint:(request:{owner:ReturnType<typeof owner>},signal:AbortSignal)=>
   observeMountedDocumentCheckpointV1(state,request.owner,signal,()=>{if(actorRetired)throw Error("actor retired");})});
  const mailbox=new BrowserDocumentQueryMailbox(worker.handleTsRequest);
  worker.testSeams.workerPostTestSink=message=>{mailbox.settle(message);};
  try{
   const result=await mailbox.query(owner(),DOCUMENT_CHECKPOINT_OBSERVE_CAPABILITY_V1,"{}",controller.signal);
   expect(result?.outcome).toBe("answered");
   expect(JSON.parse(result!.answer!)).toEqual(JSON.parse(mounted.answer));
  }finally{mailbox.close();worker.testSeams.workerPostTestSink=null;}
  state.outbox.push({} as never);
  expect(()=>mounted.assertCurrent()).toThrow("checkpoint-observation.owner");
  state.outbox.pop();
  actorRetired=true;
  expect(()=>mounted.assertCurrent()).toThrow("actor retired");
  actorRetired=false;
  retirement.abort();
  expect(()=>mounted.assertCurrent()).toThrow();
 }finally{
  artifacts.delete(key);
  globalThis.fetch=prior;
  clearHubSessionCapability();
 }
});
