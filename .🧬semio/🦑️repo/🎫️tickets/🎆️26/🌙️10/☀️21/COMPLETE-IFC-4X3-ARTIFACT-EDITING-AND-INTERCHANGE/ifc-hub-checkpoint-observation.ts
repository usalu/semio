import type {DocumentExecutionTargetLeaseFieldsV1} from "@semio-tech/framework/directory/schema";
import type {WireFrontierSummary} from "@semio-tech/framework-replication";
import {parseBrowserDocumentQueryOwner,sameBrowserDocumentQuery,type BrowserDocumentQueryOwner} from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🔍️document-query/🟦️.ts";
import {parseDocumentExecutionTargetLeaseFieldsV1,parseDocumentOpenIntentV1,sameExecutionTargetV1,sameLeaseFieldsV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🔏️document-open/🟦️.ts";
import {EXECUTION_TARGET_MANIFEST_MAX_BYTES} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/⚙️constants/🟦️.ts";
import {executionTargetAssetPath,readExecutionTargetJson,readBoundedExecutionTargetBody} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📥️execution-target-read/🟦️.ts";
import {sameOriginalFrontier} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🪪️original-frontier/🟦️.ts";
import {readCheckpointWorkerV1} from "./ifc-checkpoint-worker-read.ts";

type PairPorts=Parameters<typeof readCheckpointWorkerV1>[0];
type Ports=Pick<PairPorts,"fetch"|"frontier"|"signal"|"assertCurrent">&{
 owner:BrowserDocumentQueryOwner;
 lease:DocumentExecutionTargetLeaseFieldsV1;
};
const timeoutMs=30_000;
type StreamResponse=Awaited<ReturnType<PairPorts["fetch"]>>&Pick<Response,"body"|"redirected">;
function cancelBody(response:Partial<StreamResponse>){
 if(response.body&&!response.body.locked)void response.body.cancel().catch(()=>{});
}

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

/** 🔏 Reads the current Hub selection for a mounted actor and verifies its canonical pair. */
export async function observeHubCheckpointV1(ports:Ports){
 const owner=parseBrowserDocumentQueryOwner(ports.owner),lease=parseDocumentExecutionTargetLeaseFieldsV1(ports.lease);
 const frontier=structuredClone(ports.frontier),scope={spaceId:owner.spaceId,documentId:owner.documentId};
 const signal=AbortSignal.any([ports.signal,AbortSignal.timeout(timeoutMs)]),deadlineAtMs=Date.now()+timeoutMs;
 const assertCurrent=()=>{
  signal.throwIfAborted();
  ports.assertCurrent();
  if(!sameBrowserDocumentQuery(owner,parseBrowserDocumentQueryOwner(ports.owner))||
   !sameLeaseFieldsV1(lease,parseDocumentExecutionTargetLeaseFieldsV1(ports.lease))||
   !sameOriginalFrontier(frontier,ports.frontier))throw Error("checkpoint-observation.owner");
 };
 const admitted=()=>{try{assertCurrent();return true;}catch{return false;}};
 const fetch=async(...[path,init,options]:Parameters<PairPorts["fetch"]>)=>{
  const response=await ports.fetch(path,init,options) as StreamResponse;
  if(!admitted()){
   cancelBody(response);
   assertCurrent();
  }
  return response;
 };
 if([scope.spaceId,scope.documentId].some(id=>id==="."||id==="..")||
  lease.scope.spaceId!==scope.spaceId||lease.scope.documentId!==scope.documentId||
  lease.surface.surfaceId!==owner.verifiedSurfaceId||frontier.document_id!==scope.documentId)throw Error("checkpoint-observation.scope");
 const intent=parseDocumentOpenIntentV1({schema:"semio.hub.document-open-intent/v1",version:1,scope,
  clientInstanceId:owner.clientInstanceId,requestedSurfaceId:owner.verifiedSurfaceId});
 const manifestPath=executionTargetAssetPath(scope.spaceId,scope.documentId,"manifest");
 const readSelection=()=>untilCancelled(signal,async()=>{
  assertCurrent();
  const response=await fetch(manifestPath,{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify(intent)},
   {timeoutMs,signal,admit:admitted,retain:admitted});
  try{
   assertCurrent();
   if(response.status!==200||response.headers.get("content-type")!=="application/json"||response.redirected)throw Error("checkpoint-observation.response");
   const next=parseDocumentExecutionTargetLeaseFieldsV1(await readExecutionTargetJson(response,EXECUTION_TARGET_MANIFEST_MAX_BYTES,{signal,deadlineAtMs,assertCurrent}));
   assertCurrent();
   const a=lease.revalidation,b=next.revalidation;
   if(!next.checkpoint||!sameExecutionTargetV1(lease,next)||a.membershipGeneration!==b.membershipGeneration||
    a.sessionGeneration!==b.sessionGeneration||a.shareGeneration!==b.shareGeneration)throw Error("checkpoint-observation.selection");
   const f=next.checkpoint.baselineFrontier;
   if(!sameOriginalFrontier(frontier,{document_id:f.documentId,head_edit_ordinal:f.headEditOrdinal,
    head_edit_id:f.headEditId,last_commit_seq:f.lastCommitSeq,chain_hash:f.chainHash}))throw Error("checkpoint-observation.frontier");
   return {fields:next,checkpoint:next.checkpoint};
  }catch(error){
   cancelBody(response);
   throw error;
  }
 });
 const first=await readSelection();
 const evidence=await untilCancelled(signal,()=>readCheckpointWorkerV1({
  scope,selection:first.checkpoint,frontier,signal,assertCurrent,fetch,readBody:readBoundedExecutionTargetBody,
 }));
 const last=await readSelection();
 assertCurrent();
 if(!sameLeaseFieldsV1(first.fields,last.fields))throw Error("checkpoint-observation.changed");
 return evidence;
}
