/** 🪪 Proposes a fresh nonsecret checkpoint observation owned by an existing actor. */
import type {DocumentExecutionTargetLeaseFieldsV1} from "@semio-tech/framework/directory/schema";
import type {WireFrontierSummary} from "@semio-tech/framework-replication";
import {parseBrowserDocumentQueryOwner,sameBrowserDocumentQuery,type BrowserDocumentQueryOwner} from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🔍️document-query/🟦️.ts";
import {parseDocumentExecutionTargetLeaseFieldsV1,sameExecutionTargetV1,sameLeaseFieldsV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🔏️document-open/🟦️.ts";
import {sameOriginalFrontier} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🪪️original-frontier/🟦️.ts";
import {readCheckpointWorkerV1} from "./ifc-checkpoint-worker-read.ts";
type PairPorts=Parameters<typeof readCheckpointWorkerV1>[0];
type Ports={owner:BrowserDocumentQueryOwner;lease:DocumentExecutionTargetLeaseFieldsV1;frontier:WireFrontierSummary;signal:AbortSignal;assertCurrent():void;readSelection(signal:AbortSignal):Promise<Awaited<ReturnType<PairPorts["fetch"]>>>;fetch:PairPorts["fetch"];readBody:PairPorts["readBody"]};
type Selection={target:DocumentExecutionTargetLeaseFieldsV1;expiresAtUnixMs:number};
const limit=30_000;

/** 🧭 Checks the real source acquisition and plan-issuance preimages without editing them. */
export function virtualFreshSelectionAnchorsV1(source:string):string{
 const start="pub async fn issue_document_open_plan_inner(",end="\npub async fn issue_document_open_plan(";
 if(source.split(start).length!==2||source.split(end).length!==2)throw Error("fresh-selection.preimage");
 const part=source.slice(source.indexOf(start),source.indexOf(end));
 for(const name of ["get_active_artifact_checkpoint","state.document_open_plans.issue","catalog_current.retain"])if(part.split(name).length!==2)throw Error("fresh-selection.preimage");
 return part;
}
function parseSelection(raw:unknown):Selection{
 if(raw===null||typeof raw!=="object"||Array.isArray(raw))throw Error("fresh-selection.shape");
 const value=raw as Record<string,unknown>;
 if(Object.keys(value).sort().join(",")!=="expiresAtUnixMs,schema,target,version"||value.schema!=="semio.hub.checkpoint-observation/v1"||value.version!==1)throw Error("fresh-selection.shape");
 const encoded=JSON.stringify(value);if(!encoded||new TextEncoder().encode(encoded).byteLength>65_536)throw Error("fresh-selection.size");
 const expiresAtUnixMs=value.expiresAtUnixMs,now=Date.now();if(typeof expiresAtUnixMs!=="number"||!Number.isSafeInteger(expiresAtUnixMs)||expiresAtUnixMs<=now||expiresAtUnixMs-now>limit)throw Error("fresh-selection.expired");
 return {target:parseDocumentExecutionTargetLeaseFieldsV1(value.target),expiresAtUnixMs};
}
async function bounded<T>(signal:AbortSignal,run:()=>Promise<T>):Promise<T>{
 signal.throwIfAborted();return new Promise<T>((resolve,reject)=>{let done=false;const finish=(work:()=>void)=>{if(done)return;done=true;signal.removeEventListener("abort",abort);work();},abort=()=>finish(()=>reject(signal.reason));signal.addEventListener("abort",abort,{once:true});if(signal.aborted){abort();return;}Promise.resolve().then(run).then(value=>finish(()=>resolve(value)),error=>finish(()=>reject(error)));});
}
/** 🔒 Revalidates proposed owner-issued selection before and after the canonical pair read. */
export async function observeFreshCheckpointV1(ports:Ports){
 const owner=parseBrowserDocumentQueryOwner(ports.owner),lease=parseDocumentExecutionTargetLeaseFieldsV1(ports.lease),frontier=structuredClone(ports.frontier),signal=AbortSignal.any([ports.signal,AbortSignal.timeout(limit)]),deadlineAtMs=Date.now()+limit;
 const current=()=>{signal.throwIfAborted();ports.assertCurrent();if(!sameBrowserDocumentQuery(owner,parseBrowserDocumentQueryOwner(ports.owner))||!sameLeaseFieldsV1(lease,parseDocumentExecutionTargetLeaseFieldsV1(ports.lease))||!sameOriginalFrontier(frontier,ports.frontier))throw Error("fresh-selection.owner");};
 const admit=(raw:unknown)=>{current();const result=parseSelection(raw),next=result.target,a=lease.revalidation,b=next.revalidation;
  if(!sameExecutionTargetV1(lease,next)||a.membershipGeneration!==b.membershipGeneration||a.sessionGeneration!==b.sessionGeneration||a.shareGeneration!==b.shareGeneration||next.scope.spaceId!==owner.spaceId||next.scope.documentId!==owner.documentId||next.surface.surfaceId!==owner.verifiedSurfaceId||!next.checkpoint)throw Error("fresh-selection.target");
  const f=next.checkpoint.baselineFrontier,selected:WireFrontierSummary={document_id:f.documentId,head_edit_ordinal:f.headEditOrdinal,head_edit_id:f.headEditId,last_commit_seq:f.lastCommitSeq,chain_hash:f.chainHash};
  if(!sameOriginalFrontier(frontier,selected))throw Error("fresh-selection.frontier");return result;};
 const read=async()=>{
  const response=await bounded(signal,()=>ports.readSelection(signal).then(value=>{if(signal.aborted){const body=(value as {body?:ReadableStream<Uint8Array>|null}).body;if(body&&!body.locked)void body.cancel().catch(()=>{});signal.throwIfAborted();}return value;}));
  try{current();if(response.status!==200||response.headers.get("content-type")!=="application/json"||(response as {redirected?:boolean}).redirected)throw Error("fresh-selection.response");
   const bytes=await bounded(signal,()=>ports.readBody(response,null,65_536,{signal,deadlineAtMs,assertCurrent:current},()=>{}).then(value=>{if(signal.aborted){value.fill(0);signal.throwIfAborted();}return value;}));
   try{current();return admit(JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes)));}finally{bytes.fill(0);}
  }catch(error){const body=(response as {body?:ReadableStream<Uint8Array>|null}).body;if(body&&!body.locked)void body.cancel().catch(()=>{});throw error;}
 };
 current();
 const first=await read();current();
 const evidence=await bounded(signal,()=>readCheckpointWorkerV1({scope:{spaceId:owner.spaceId,documentId:owner.documentId},selection:first.target.checkpoint!,frontier,signal,assertCurrent:current,fetch:ports.fetch,readBody:ports.readBody}));current();
 const last=await read();current();
 if(!sameLeaseFieldsV1(first.target,last.target))throw Error("fresh-selection.changed");
 current();if(Date.now()>=first.expiresAtUnixMs||Date.now()>=last.expiresAtUnixMs)throw Error("fresh-selection.expired");return evidence;
}
