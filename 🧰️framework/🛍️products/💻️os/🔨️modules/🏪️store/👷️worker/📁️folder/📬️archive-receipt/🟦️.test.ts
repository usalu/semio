import { test, expect } from "bun:test";
import { encodeBackboneWorkerRequest, decodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { documentWorkerTestDependenciesV1 } from "../../🟦️.ts";
import { DocumentBrowserActorReservation } from "../../🧷️actor-reservation/🟦️.ts";
import { ActorMutationBarrierV1 } from "../../🧷️actor-reservation/🛑️mutation-barrier/🟦️.ts";
import { publishTrackedArchiveV1 } from "./🟦️.ts";

test("real worker dispatch accepts only the captured archive receipt owner", async () => {
 const old=process.env.VITEST;process.env.VITEST="true";const deps=documentWorkerTestDependenciesV1() as any,client="aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",scope={spaceId:"space",documentId:"document"},key=deps.documentRuntimeKeyV1({kind:"hub",dataClass:"persistedShared",...scope}),barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype),messages:any[]=[];actor.hub={session:{mutationBarrier:barrier}};
 const state={runtimeKey:key,config:{documentId:scope.documentId,bindings:[{kind:"hub",dataClass:"persistedShared",...scope}]},openClientInstanceId:client,browserActorReservation:actor,closed:false,docAbort:new AbortController()};deps.artifacts.set(key,state);deps.testSeams.workerPostTestSink=(value:any)=>messages.push(value);
 try {
  publishTrackedArchiveV1(state as any,new Uint8Array([1]));const id=messages[0].archiveReceiptId,pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let done=false;void wait.then(()=>{done=true});
  const send=(request:any)=>deps.dispatchBackboneWorkerRequest(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(request)),null,(value:any)=>deps.handleTsRequest(value));
  const receipt={kind:"document-archive-application-receipt",documentId:scope.documentId,spaceId:scope.spaceId,clientInstanceId:client,receiptId:id,status:"applied"};
  send({...receipt,clientInstanceId:"bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb"});send({...receipt,documentId:"foreign"});await Promise.resolve();expect(done).toBe(false);send(receipt);expect(await wait).toBe(true);pause.release();
 } finally {state.docAbort.abort();deps.testSeams.workerPostTestSink=null;deps.artifacts.delete(key);if(old===undefined)delete process.env.VITEST;else process.env.VITEST=old;}
});


test("unavailable renderer receipt refuses readiness and cannot be replayed", async () => {
 const old=process.env.VITEST;process.env.VITEST="true";const deps=documentWorkerTestDependenciesV1() as any,client="aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",scope={spaceId:"space",documentId:"document"},key=deps.documentRuntimeKeyV1({kind:"hub",dataClass:"persistedShared",...scope}),barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype),messages:any[]=[];actor.hub={session:{mutationBarrier:barrier}};
 const state={runtimeKey:key,config:{documentId:scope.documentId,bindings:[{kind:"hub",dataClass:"persistedShared",...scope}]},openClientInstanceId:client,browserActorReservation:actor,closed:false,docAbort:new AbortController()};deps.artifacts.set(key,state);deps.testSeams.workerPostTestSink=(value:any)=>messages.push(value);
 try { publishTrackedArchiveV1(state as any,new Uint8Array([1]));const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal),receipt={kind:"document-archive-application-receipt",documentId:scope.documentId,spaceId:scope.spaceId,clientInstanceId:client,receiptId:messages[0].archiveReceiptId,status:"unavailable"};const send=(value:any)=>deps.dispatchBackboneWorkerRequest(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(value)),null,(request:any)=>deps.handleTsRequest(request));send(receipt);expect(await wait).toBe(false);send({...receipt,status:"applied"});pause.release();const retry=barrier.pause()!;expect(await retry.wait(new AbortController().signal)).toBe(false);retry.release(); } finally {state.docAbort.abort();deps.testSeams.workerPostTestSink=null;deps.artifacts.delete(key);if(old===undefined)delete process.env.VITEST;else process.env.VITEST=old;}
});
