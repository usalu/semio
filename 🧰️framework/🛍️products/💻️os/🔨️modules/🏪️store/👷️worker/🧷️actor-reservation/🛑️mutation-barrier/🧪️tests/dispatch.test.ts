import {BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION} from "@semio-tech/framework/browser-bundle/action-handoff";
import {test,expect} from "bun:test";
import {ActorMutationBarrierV1} from "../🟦️.ts";
import {DocumentBrowserActorReservation} from "../../🟦️.ts";
import {ReservationActionDispatch} from "../../🎯️action-dispatch/🟦️.ts";
import {ReservationSession} from "../../🗃️state/🟦️.ts";
import {ActorPublicationReceiptsV1} from "../../📤️turn-effects/publication-receipts.ts";
import receiptFixture from "../../📤️turn-effects/🧪️tests/publication-receipt.json";
import fixture from "./🔣️.json";
const action={scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"surface",appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,activationGeneration:"2",instanceId:0,surfaceRevision:1,actionSequence:1,payload:{kind:"ui-intent"}} as any;
function instance(barrier:ActorMutationBarrierV1,run:(request:any)=>Promise<any>){const actor=Object.create(DocumentBrowserActorReservation.prototype),hub:any={session:{mutationBarrier:barrier}};const actions=new ReservationActionDispatch(hub);(actions as any).dispatchAdmitted=run;hub.actions=actions;actor.hub=hub;return actor as DocumentBrowserActorReservation;}
test("real reservation counts the admitted dispatch until its exact result",async()=>{
 expect(fixture.scenarios.length).toBeGreaterThan(0);const barrier=new ActorMutationBarrierV1(4),started=Promise.withResolvers<void>(),result=Promise.withResolvers<any>(),expected={kind:"result",outcome:"guest-applied"};const actor=instance(barrier,async request=>{expect(request).toBe(action);started.resolve();return result.promise});
 const pending=actor.dispatchAction(action);await started.promise;const pause=barrier.pause()!;let ready=false;const waited=pause.wait(new AbortController().signal).then(v=>{ready=v});await Promise.resolve();expect(ready).toBe(false);result.resolve(expected);expect(await pending).toBe(expected);await waited;expect(ready).toBe(true);pause.release();
});
test("dispatch rejection poisons the reservation instead of granting readiness",async()=>{
 const barrier=new ActorMutationBarrierV1(4),actor=instance(barrier,async()=>{throw Error("dispatch failed")});await expect(actor.dispatchAction(action)).rejects.toThrow("dispatch failed");const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(false);
});
test("closed admission returns an explicit refusal without invoking the actor",async()=>{
 const barrier=new ActorMutationBarrierV1(1),hold=barrier.admit()!;let calls=0;const actor=instance(barrier,async()=>{calls++;return {}});const result=await actor.dispatchAction(action);expect(result.outcome).toBe("rejected");expect(calls).toBe(0);hold.finish(true);
});

test("real session retirement closes only its own pending accounting",async()=>{
 const lease={fields:()=>({scope:{spaceId:"s",documentId:"d"},surface:{windowKindId:"w"}}),renderSurfaces:()=>({windows:[],panels:[]})};
 const first=new ReservationSession({} as any,lease as any,{} as any,()=>{},()=>1n),second=new ReservationSession({} as any,lease as any,{} as any,()=>{},()=>2n);
 const hold=first.mutationBarrier.admit()!,closing=first.mutationBarrier.pause()!,waiting=closing.wait(new AbortController().signal),other=second.mutationBarrier.pause()!;
 first.abort.abort();expect(await waiting).toBe(false);expect(first.mutationBarrier.admit()).toBeNull();expect(await other.wait(new AbortController().signal)).toBe(true);hold.finish(true);other.release();second.abort.abort();
});

test("an earlier unconfirmed dispatch does not prevent subsequent normal actions",async()=>{
 const barrier=new ActorMutationBarrierV1(4);let calls=0;const actor=instance(barrier,async()=>{if(++calls===1)throw Error("first failed");return {outcome:"guest-applied"}});await expect(actor.dispatchAction(action)).rejects.toThrow("first failed");expect((await actor.dispatchAction(action)).outcome).toBe("guest-applied");const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(false);pause.release();
});

test("opted-in real reservation holds publication until posted and exact renderer receipt",async()=>{
 const barrier=new ActorMutationBarrierV1(8),registry=new ActorPublicationReceiptsV1(8),child={},owner=receiptFixture.owner,expected={...owner,kind:"browser-actor-action-result",outcome:"guest-applied"},raw={...owner,kind:"browser-actor-action",publicationReceipt:true};const actor=instance(barrier,async()=>expected);Object.assign((actor as any).hub.session,{publicationReceipts:registry,child,artifact:{openClientInstanceId:owner.clientInstanceId},closed:false,abort:new AbortController()});
 expect(await actor.dispatchAction(raw as any,owner.clientInstanceId)).toBe(expected);const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let ready=false;void wait.then(v=>{ready=v});await Promise.resolve();expect(ready).toBe(false);registry.posted(child,expected as any,owner.clientInstanceId);expect(registry.receive(child,{...owner,kind:"browser-actor-publication-receipt",status:"applied"} as any)).toBe(true);expect(await wait).toBe(true);pause.release();
});

test("retirement during an opted-in action preserves the dispatch result",async()=>{
 const barrier=new ActorMutationBarrierV1(8),registry=new ActorPublicationReceiptsV1(8),child={},owner=receiptFixture.owner,started=Promise.withResolvers<void>(),result=Promise.withResolvers<any>(),expected={outcome:"guest-applied"},raw={...owner,kind:"browser-actor-action",publicationReceipt:true};const actor=instance(barrier,async()=>{started.resolve();return result.promise});const abort=new AbortController();Object.assign((actor as any).hub.session,{publicationReceipts:registry,child,artifact:{openClientInstanceId:owner.clientInstanceId},closed:false,abort});
 const pending=actor.dispatchAction(raw as any,owner.clientInstanceId);await started.promise;abort.abort();barrier.close();result.resolve(expected);expect(await pending).toBe(expected);
});

test("opted rejected result needs no renderer receipt and cannot strand a publication hold",async()=>{
 const barrier=new ActorMutationBarrierV1(8),registry=new ActorPublicationReceiptsV1(8),child={},owner=receiptFixture.owner,expected={...owner,kind:"browser-actor-action-result",outcome:"rejected",reason:"action-owner-mismatch",mutationCount:0,commit:null,hostEffects:[],historyPatches:[]},raw={...owner,kind:"browser-actor-action",publicationReceipt:true};const actor=instance(barrier,async()=>expected);Object.assign((actor as any).hub.session,{publicationReceipts:registry,child,artifact:{openClientInstanceId:owner.clientInstanceId},closed:false,abort:new AbortController()});
 expect(await actor.dispatchAction(raw as any,owner.clientInstanceId)).toBe(expected);const pause=barrier.pause()!;expect(await Promise.race([pause.wait(new AbortController().signal),new Promise(resolve=>setTimeout(()=>resolve("pending"),100))])).toBe(true);pause.release();
});
test("rejected result with purported mutations fails readiness without altering result",async()=>{
 const barrier=new ActorMutationBarrierV1(8),registry=new ActorPublicationReceiptsV1(8),child={},owner=receiptFixture.owner,expected={...owner,kind:"browser-actor-action-result",outcome:"rejected",reason:"rejected",mutationCount:1,commit:null,hostEffects:[],historyPatches:[]},raw={...owner,kind:"browser-actor-action",publicationReceipt:true};const actor=instance(barrier,async()=>expected);Object.assign((actor as any).hub.session,{publicationReceipts:registry,child,artifact:{openClientInstanceId:owner.clientInstanceId},closed:false,abort:new AbortController()});
 expect(await actor.dispatchAction(raw as any,owner.clientInstanceId)).toBe(expected);const pause=barrier.pause()!;expect(await Promise.race([pause.wait(new AbortController().signal),new Promise(resolve=>setTimeout(()=>resolve("pending"),100))])).toBe(false);pause.release();
});
