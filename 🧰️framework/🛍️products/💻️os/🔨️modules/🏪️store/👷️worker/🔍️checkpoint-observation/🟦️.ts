import type {FetchTimeoutResponse} from "@semio-tech/framework";
import {parseBrowserDocumentQueryOwner,type BrowserDocumentQueryOwner} from "@semio-tech/framework/browser-bundle/document-query";
import {admitCanonicalCheckpointPairV1,type DocumentExecutionTargetLeaseFieldsV1} from "@semio-tech/framework/directory/schema";
import {artifactBootstrapAggregateHash,artifactBootstrapSha256,type WireFrontierSummary} from "@semio-tech/framework-replication";
import {parseDocumentExecutionTargetLeaseFieldsV1,parseDocumentOpenIntentV1,sameExecutionTargetV1,sameLeaseFieldsV1} from "../../../📇️directory/🧬️schema/🔏️document-open/🟦️.ts";
import {admitCheckpointSelectionV1,CANONICAL_CHECKPOINT_PAIR_MAX_WIRE_BYTES,CANONICAL_CHECKPOINT_PAIR_MEDIA_TYPE_V1,decodeCanonicalCheckpointPairV1} from "../../../📇️directory/🚪️io/🧱️binary/🪢️checkpoint-pair/🟦️.ts";
import {equalByteArrays} from "../../🧮️bytes/🟦️.ts";
import {EXECUTION_TARGET_MANIFEST_MAX_BYTES} from "../⚙️constants/🟦️.ts";
import {executionTargetAssetPath,executionTargetHex,readExecutionTargetJson,readBoundedExecutionTargetBody} from "../📥️execution-target-read/🟦️.ts";
import {captureOriginalFrontier,sameOriginalFrontier} from "../🧷️actor-reservation/🪪️original-frontier/🟦️.ts";
import {readAcknowledgedDocumentHeadV1} from "../📌️document-check-in/🟦️.ts";
import {artifactState,type ArtifactState} from "../🧾️document-state/🟦️.ts";
import {captureBrowserSessionOperationFence,hubSessionFetch,sameBrowserSessionOperationFence} from "../🔐️hub-session/🟦️.ts";

export const DOCUMENT_CHECKPOINT_OBSERVE_CAPABILITY_V1 = "semio.document.checkpoint-observe.v1";
const timeoutMs=30_000;

type StreamResponse=FetchTimeoutResponse&Partial<Pick<Response,"body"|"redirected">>;
type ReadOwner = {
  owner:BrowserDocumentQueryOwner;
  lease:DocumentExecutionTargetLeaseFieldsV1;
  frontier:WireFrontierSummary;
  signal:AbortSignal;
  assertCurrent():void;
  fetch(path:string,init:RequestInit,options:{timeoutMs:number;signal:AbortSignal;admit():boolean;retain():boolean}):Promise<FetchTimeoutResponse>;
};

function untilCancelled<T>(signal:AbortSignal,run:()=>Promise<T>):Promise<T>{
  signal.throwIfAborted();
  return new Promise((resolve,reject)=>{
    const finish=(work:()=>void)=>{signal.removeEventListener("abort",cancel);work();};
    const cancel=()=>finish(()=>reject(signal.reason));
    signal.addEventListener("abort",cancel,{once:true});
    Promise.resolve().then(()=>{signal.throwIfAborted();return run();})
      .then(value=>finish(()=>resolve(value)),error=>finish(()=>reject(error)));
  });
}

function cancelBody(response:StreamResponse):void {
  if(response.body&&!response.body.locked)void response.body.cancel().catch(()=>{});
}

/** 🔏️ Joins two authenticated selections and the canonical pair at one acknowledged head. */
export async function readDocumentCheckpointEvidenceV1(input:ReadOwner){
  const owner=parseBrowserDocumentQueryOwner(input.owner),lease=parseDocumentExecutionTargetLeaseFieldsV1(input.lease);
  const scope={spaceId:owner.spaceId,documentId:owner.documentId};
  const frontier=captureOriginalFrontier(input.frontier)!;
  const signal=AbortSignal.any([input.signal,AbortSignal.timeout(timeoutMs)]);
  const assertCurrent=()=>{signal.throwIfAborted();input.assertCurrent();};
  const admitted=()=>{try{assertCurrent();return true;}catch{return false;}};
  const control={signal,deadlineAtMs:Date.now()+timeoutMs,assertCurrent};
  if([scope.spaceId,scope.documentId].some(id=>id==="."||id==="..")||
     lease.scope.spaceId!==scope.spaceId||lease.scope.documentId!==scope.documentId||
     lease.surface.surfaceId!==owner.verifiedSurfaceId||frontier.document_id!==scope.documentId)throw Error("checkpoint-observation.scope");
  const intent=parseDocumentOpenIntentV1({schema:"semio.hub.document-open-intent/v1",version:1,scope,
    clientInstanceId:owner.clientInstanceId,requestedSurfaceId:owner.verifiedSurfaceId});
  const read=async<T>(path:string,init:RequestInit,media:string,receive:(response:FetchTimeoutResponse)=>Promise<T>)=>
    untilCancelled(signal,async()=>{
      assertCurrent();
      const response:StreamResponse=await input.fetch(path,init,{timeoutMs,signal,admit:admitted,retain:admitted});
      try{
        assertCurrent();
        if(response.status!==200||response.headers.get("content-type")!==media||response.redirected)throw Error("checkpoint-observation.response");
        return await receive(response);
      }catch(error){cancelBody(response);throw error;}
    });
  const manifestPath=executionTargetAssetPath(scope.spaceId,scope.documentId,"manifest");
  const select=()=>read(manifestPath,{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify(intent)},
    "application/json",async response=>{
      const fields=parseDocumentExecutionTargetLeaseFieldsV1(await readExecutionTargetJson(response,EXECUTION_TARGET_MANIFEST_MAX_BYTES,control));
      assertCurrent();
      const a=lease.revalidation,b=fields.revalidation,checkpoint=fields.checkpoint;
      if(!checkpoint||!sameExecutionTargetV1(lease,fields)||a.membershipGeneration!==b.membershipGeneration||
         a.sessionGeneration!==b.sessionGeneration||a.shareGeneration!==b.shareGeneration)throw Error("checkpoint-observation.selection");
      const f=checkpoint.baselineFrontier;
      if(!sameOriginalFrontier(frontier,{document_id:f.documentId,head_edit_ordinal:f.headEditOrdinal,
        head_edit_id:f.headEditId,last_commit_seq:f.lastCommitSeq,chain_hash:f.chainHash}))throw Error("checkpoint-observation.frontier");
      return {fields,checkpoint};
    });
  const first=await select();
  const path=`/spaces/${encodeURIComponent(scope.spaceId)}/documents/${encodeURIComponent(scope.documentId)}/active-checkpoint/pair`;
  await read(path,{method:"GET",headers:{accept:CANONICAL_CHECKPOINT_PAIR_MEDIA_TYPE_V1}},CANONICAL_CHECKPOINT_PAIR_MEDIA_TYPE_V1,async response=>{
    const body=await readBoundedExecutionTargetBody(response,null,CANONICAL_CHECKPOINT_PAIR_MAX_WIRE_BYTES,control,()=>{});
    let pair:ReturnType<typeof decodeCanonicalCheckpointPairV1>|undefined;
    try{
      assertCurrent();
      pair=decodeCanonicalCheckpointPairV1(body);
      admitCanonicalCheckpointPairV1(pair,scope,admitCheckpointSelectionV1(first.checkpoint));
      if(!equalByteArrays(await artifactBootstrapSha256(pair.packBytes),pair.pack.sha256))throw Error("checkpoint-observation.pack");
      assertCurrent();
      if(!equalByteArrays(await artifactBootstrapSha256(pair.sprBytes),pair.spr.sha256))throw Error("checkpoint-observation.spr");
      assertCurrent();
      if(executionTargetHex(await artifactBootstrapAggregateHash(pair.packBytes,pair.sprBytes))!==first.checkpoint.aggregateSha256)throw Error("checkpoint-observation.digest");
      assertCurrent();
    }finally{
      body.fill(0);
      pair?.packBytes.fill(0);
      pair?.sprBytes.fill(0);
    }
  });
  const last=await select();
  assertCurrent();
  const directoryRevision=last.fields.revalidation.directoryRevision;
  if(directoryRevision<first.fields.revalidation.directoryRevision||
     !sameLeaseFieldsV1({...first.fields,revalidation:{...first.fields.revalidation,directoryRevision}},last.fields))throw Error("checkpoint-observation.changed");
  const {checkpointId,descriptorDigestV1,aggregateSha256}=last.checkpoint;
  return {...scope,checkpointId,descriptorDigestV1,head:frontier.last_commit_seq,aggregateSha256};
}

/** 🪪️ Captures the live actor, acknowledged head and browser session until the worker posts its reply. */
export async function observeMountedDocumentCheckpointV1(state:ArtifactState,owner:BrowserDocumentQueryOwner,signal:AbortSignal,assertActor:()=>void){
  const lease=state.executionTargetLease,reservation=state.browserActorReservation,socket=state.socket;
  const fence=captureBrowserSessionOperationFence();
  const frontier=captureOriginalFrontier(readAcknowledgedDocumentHeadV1(state));
  if(!lease||!reservation||!socket||!fence||!frontier)throw Error("checkpoint-observation.unavailable");
  const fields=lease.fields();
  const until=AbortSignal.any([signal,state.docAbort.signal,lease.retirement]);
  const assertCurrent=()=>{
    until.throwIfAborted();
    assertActor();
    lease.assertBrowserActorCurrent();
    if(artifactState(owner.documentId,owner.spaceId)!==state||state.executionTargetLease!==lease||
       state.browserActorReservation!==reservation||state.openClientInstanceId!==owner.clientInstanceId||
       state.socket!==socket||!sameBrowserSessionOperationFence(fence)||!sameLeaseFieldsV1(fields,lease.fields())||
       !sameOriginalFrontier(frontier,readAcknowledgedDocumentHeadV1(state)))throw Error("checkpoint-observation.owner");
  };
  const evidence=await readDocumentCheckpointEvidenceV1({owner,lease:fields,frontier,signal:until,assertCurrent,fetch:hubSessionFetch});
  const answer=JSON.stringify(evidence);
  if(new TextEncoder().encode(answer).byteLength>2048)throw Error("checkpoint-observation.limit");
  return {answer,assertCurrent};
}
