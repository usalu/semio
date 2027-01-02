import targetFixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧪️tests/🧫️fixtures/🔏️document-execution-target-lease-v1/🔣️.json";
import pair from "../../../../../../../🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory/🪢️canonical-checkpoint-pair-v1.json";
import authority from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧪️tests/🧫️fixtures/🪪️session-authority-v1/🔣️.json";
import { parseDocumentExecutionTargetLeaseFieldsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🔏️document-open/🟦️.ts";
import { artifacts,artifactRuntimeKey } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import { acceptBrowserSessionAuthority,clearHubSessionCapability,hubSessionFetch,installHubSessionCapability } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🔐️hub-session/🟦️.ts";
import { observeMountedDocumentCheckpointV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🔍️checkpoint-observation/🟦️.ts";
import { documentWorkerTestDependenciesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts";

const item=pair.pairs.find(x=>x.id==="checked-in-multi-record")!;
const {spaceId,documentId,...cp}=item.selection;
const target=()=>{const t=structuredClone(targetFixture.manifest);t.scope={spaceId,documentId};t.descriptorDigestV1=cp.descriptorDigestV1;t.checkpoint={...cp,aggregateSha256:item.aggregateSha256};return parseDocumentExecutionTargetLeaseFieldsV1(t);};
const reply=(value:unknown)=>new Response(JSON.stringify(value),{headers:{"content-type":"application/json"}});
const sessionPath="/_semio/hub/auth/sessions/me";
const manifestPath="/spaces/"+encodeURIComponent(spaceId)+"/documents/"+encodeURIComponent(documentId)+"/execution-target/manifest";
const pairPath="/spaces/"+encodeURIComponent(spaceId)+"/documents/"+encodeURIComponent(documentId)+"/active-checkpoint/pair";
let handle:ReturnType<typeof documentWorkerTestDependenciesV1>["handleTsRequest"]|undefined;

async function start(id:string) {
 const controller=new AbortController(),retirement=new AbortController(),f=cp.baselineFrontier;
 const frontier={document_id:f.documentId,head_edit_ordinal:f.headEditOrdinal,head_edit_id:f.headEditId,last_commit_seq:f.lastCommitSeq,chain_hash:[...f.chainHash]};
 const owner={spaceId,documentId,clientInstanceId:"client-"+id,verifiedSurfaceId:target().surface.surfaceId,activationGeneration:"1",surfaceKey:"body",surfaceRevision:1};
 const state={closed:false,openClientInstanceId:owner.clientInstanceId,socket:{},browserActorReservation:{},docAbort:controller,frontier,
  status:{remote:{kind:"live"}},pendingBatches:new Map(),outbox:[],pendingMutations:[],
  executionTargetLease:{fields:target,retirement:retirement.signal,assertBrowserActorCurrent(){retirement.signal.throwIfAborted();}},
 } as unknown as Parameters<typeof observeMountedDocumentCheckpointV1>[0];
 const selected=authority.rows.find(row=>row.accepted)!.value;
 const sessionValue={...selected,userId:"user-"+id,email:id+"@example.test",sessionBindingSha256:(id==="a"?"a":"b").repeat(64),expiresAt:Date.now()+60_000};
 const capability="session.v1."+(id==="a"?"1":"2").repeat(32)+"."+"a".repeat(64), calls:string[]=[];
 const prior=globalThis.fetch;
 globalThis.fetch=Object.assign(async (input:RequestInfo|URL,init?:RequestInit)=>{
  const path=String(input);
  if(new Headers(init?.headers).get("authorization")!=="Bearer "+capability)throw Error("fixture authorization");
  if(path.endsWith(sessionPath))return reply(sessionValue);
  if(path.endsWith(manifestPath)){
   const intent=JSON.parse(String(init?.body));
   if(init?.method!=="POST"||intent.clientInstanceId!==owner.clientInstanceId||intent.scope?.spaceId!==spaceId||intent.scope?.documentId!==documentId||intent.requestedSurfaceId!==owner.verifiedSurfaceId)throw Error("fixture intent");
   calls.push("manifest");return reply(target());
  }
  if(path.endsWith(pairPath)){if(init?.method!=="GET")throw Error("fixture method");calls.push("pair");return new Response(Uint8Array.from(Buffer.from(item.bodyHex,"hex")),{headers:{"content-type":pair.mediaType}});}
  return new Response(null,{status:404});
 },{preconnect:prior.preconnect}) as typeof globalThis.fetch;
 if(!installHubSessionCapability(capability))throw Error("fixture session refused");
 await hubSessionFetch(sessionPath,{method:"GET"},{timeoutMs:1000,accept:acceptBrowserSessionAuthority});
 artifacts.set(artifactRuntimeKey(documentId,spaceId)!,state);
 Object.assign(state.browserActorReservation!,{observeCheckpoint:(request:{owner:typeof owner},signal:AbortSignal)=>
  observeMountedDocumentCheckpointV1(state,request.owner,signal,()=>{})});
 const priorFlag=process.env.VITEST;process.env.VITEST="true";
 let worker:ReturnType<typeof documentWorkerTestDependenciesV1>;
 try{worker=documentWorkerTestDependenciesV1();}finally{if(priorFlag===undefined)delete process.env.VITEST;else process.env.VITEST=priorFlag;}
 worker.testSeams.workerPostTestSink=result=>postMessage({kind:"result",result,calls:[...calls]});
 handle=worker.handleTsRequest;
 postMessage({kind:"ready",owner});
}

onmessage=event=>{
 const message=event.data;
 if(message.kind==="start")void start(message.id).catch(()=>{clearHubSessionCapability();postMessage({kind:"failed",error:"worker fixture failed"});});
 else if(message.kind==="query")handle?.(message.request);
 else if(message.kind==="retire"){artifacts.delete(artifactRuntimeKey(documentId,spaceId)!);clearHubSessionCapability();postMessage({kind:"retired"});}
};
