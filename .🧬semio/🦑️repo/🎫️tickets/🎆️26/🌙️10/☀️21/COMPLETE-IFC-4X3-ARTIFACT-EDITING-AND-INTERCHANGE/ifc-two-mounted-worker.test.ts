import { expect,test } from "bun:test";
import { BrowserDocumentQueryMailbox, type BrowserDocumentQueryOwner } from "@semio-tech/framework/browser-bundle/document-query";
import { observeConvergedCheckpointsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🔍️checkpoint/🟦️.ts";
import { observeRendererCheckpointV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔍️checkpoint-observation/🟦️.ts";
import pair from "../../../../../../../🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory/🪢️canonical-checkpoint-pair-v1.json";
const item=pair.pairs.find(x=>x.id==="checked-in-multi-record")!;

async function open(id:string){
 const worker=new Worker(new URL("./ifc-two-mounted-worker.ts",import.meta.url));
 let live=true; const calls:string[][]=[];
 const ready=Promise.withResolvers<BrowserDocumentQueryOwner>(),retired=Promise.withResolvers<void>();
 const mailbox=new BrowserDocumentQueryMailbox(request=>worker.postMessage({kind:"query",request}));
 worker.onmessage=event=>{const message=event.data;if(message.kind==="ready")ready.resolve(message.owner);else if(message.kind==="result"){calls.push(message.calls);mailbox.settle(message.result);}else if(message.kind==="failed")ready.reject(Error(message.error));else if(message.kind==="retired")retired.resolve();};
 worker.onerror=event=>ready.reject(Error(event.message));
 worker.postMessage({kind:"start",id});
 const owner=await ready.promise;
 const scope={spaceId:owner.spaceId,documentId:owner.documentId};
 const identity={scope,clientInstanceId:owner.clientInstanceId,activationGeneration:owner.activationGeneration,verifiedSurfaceId:owner.verifiedSurfaceId,windowKindId:owner.surfaceKey};
 const entry={scope,documentId:scope.documentId,clientInstanceId:owner.clientInstanceId,hubActor:"actor-"+id,session:{instanceId:1,app:{id:owner.verifiedSurfaceId}}};
 const retained={...owner,scope,sessionInstanceId:1,identity,windows:new Map([[owner.surfaceKey,{getRevisionSnapshot:()=>owner.surfaceRevision}]]),queries:mailbox};
 const authority={userId:"user-"+id,sessionBindingSha256:(id==="a"?"a":"b").repeat(64),authorizationGeneration:7,expiresAt:Date.now()+60_000};
 const observe=()=>observeRendererCheckpointV1(scope,()=>({entry,retained,worker,authority,identityUserId:authority.userId,retired:!live}) as never,new AbortController().signal);
 return {owner,actor:{},session:{},mailbox,calls,observe,current:()=>live,retire:async()=>{worker.postMessage({kind:"retire"});await Promise.race([retired.promise,Bun.sleep(2000).then(()=>{throw Error("retire timeout");})]);},close:()=>{live=false;mailbox.close();worker.terminate();}};
}

test("two isolated session-owning workers publish matching checkpoint evidence through actual mailboxes",async()=>{
 const a=await open("a"),b=await open("b");
 try {
  const {spaceId,documentId}=item.selection;
  const observed=await observeConvergedCheckpointsV1({spaceId,documentId},a,b,new AbortController().signal);
  expect(observed.a).toEqual(observed.b);
  const [rendererA,rendererB]=await Promise.all([a.observe(),b.observe()]);
  expect(rendererA).toEqual(observed.a);
  expect(rendererB).toEqual(observed.b);
  expect(a.calls).toEqual([["manifest","pair","manifest"],["manifest","pair","manifest","manifest","pair","manifest"]]);
  expect(b.calls).toEqual([["manifest","pair","manifest"],["manifest","pair","manifest","manifest","pair","manifest"]]);
  expect(observed.a).toEqual({spaceId,documentId,checkpointId:item.selection.checkpointId,descriptorDigestV1:item.selection.descriptorDigestV1,head:item.selection.baselineFrontier.lastCommitSeq,aggregateSha256:item.aggregateSha256});
 } finally {a.close();b.close();}
},20_000);

test("retiring one fixture mount prevents paired evidence while the other remains usable",async()=>{
 const a=await open("a"),b=await open("b");
 try {
  await b.retire();
  const {spaceId,documentId}=item.selection;
  await expect(observeConvergedCheckpointsV1({spaceId,documentId},a,b,AbortSignal.timeout(2000))).rejects.toThrow();
  const result=await a.mailbox.query(a.owner,"semio.document.checkpoint-observe.v1","{}",AbortSignal.timeout(2000));
  expect(result?.outcome).toBe("answered");
  expect(JSON.parse(result!.answer!).documentId).toBe(documentId);
 } finally {a.close();b.close();}
},20_000);
