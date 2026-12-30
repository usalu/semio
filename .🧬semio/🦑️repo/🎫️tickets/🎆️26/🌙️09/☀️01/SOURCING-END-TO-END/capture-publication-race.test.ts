import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./capture-publication-race.json";
import { ActorMutationBarrierV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🛑️mutation-barrier/🟦️.ts";
import { ActorPublicationReceiptsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/publication-receipts.ts";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } from "@semio-tech/framework/browser-bundle/action-handoff";

test("a renderer receipt is action-bound but does not exclude a later admitted action", async () => {
  const valid = new Ajv().compile({type:"object",required:["original","successor","events","expected"],properties:{original:{type:"integer"},successor:{type:"integer"},events:{type:"array",items:{type:"object",required:["event","sequence"],properties:{event:{enum:["begin","ack"]},sequence:{type:"integer"}},additionalProperties:false}},expected:{type:"array",items:{type:"boolean"}}},additionalProperties:false});
  expect(valid(fixture)).toBe(true);
  const barrier = new ActorMutationBarrierV1(4), registry = new ActorPublicationReceiptsV1(2), child = {}, client = "editor";
  const owner = (sequence: number) => ({scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"surface",appChannelVersion:BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,activationGeneration:"2",instanceId:0,surfaceRevision:3,actionSequence:sequence});
  const observed: boolean[] = [];
  for (const row of fixture.events) {
    const current = owner(row.sequence);
    if (row.event === "begin") {
      const hold = barrier.admit(); observed.push(hold !== null);
      if (hold) { registry.begin(child,current,client,hold); registry.posted(child,{...current,kind:"browser-actor-action-result",outcome:"guest-applied",mutationCount:1,commit:null,hostEffects:[],historyPatches:[]},client); }
    } else observed.push(registry.receive(child,{...current,kind:"browser-actor-publication-receipt",clientInstanceId:client,status:"applied"}));
  }
  expect(observed).toEqual(fixture.expected);
  expect(registry.receive(child,{...owner(fixture.original),kind:"browser-actor-publication-receipt",clientInstanceId:client,status:"applied"})).toBe(false);
  const pause = barrier.pause()!; expect(await pause.wait(new AbortController().signal)).toBe(true); pause.release(); registry.close();
});

test("retirement refuses a late exact-owner acknowledgement without closing its successor", async () => {
  const barrier = new ActorMutationBarrierV1(4), oldRegistry = new ActorPublicationReceiptsV1(1), nextRegistry = new ActorPublicationReceiptsV1(1), oldChild = {}, nextChild = {}, client = "editor";
  const owner = (sequence: number, generation: string) => ({scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"surface",appChannelVersion:BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,activationGeneration:generation,instanceId:0,surfaceRevision:3,actionSequence:sequence});
  const original = owner(fixture.original,"2"), next = owner(fixture.successor,"3");
  const begin = (registry: ActorPublicationReceiptsV1, child: object, value: typeof original) => {
    registry.begin(child,value,client,barrier.admit()!);
    registry.posted(child,{...value,kind:"browser-actor-action-result",outcome:"guest-applied",mutationCount:1,commit:null,hostEffects:[],historyPatches:[]},client);
  };
  begin(oldRegistry,oldChild,original); oldRegistry.close(); begin(nextRegistry,nextChild,next);
  const receipt = (value: typeof original) => ({...value,kind:"browser-actor-publication-receipt" as const,clientInstanceId:client,status:"applied" as const});
  expect(oldRegistry.receive(oldChild,receipt(original))).toBe(false);
  expect(nextRegistry.receive(nextChild,receipt(original))).toBe(false);
  expect(nextRegistry.receive(nextChild,receipt(next))).toBe(true);
  const pause = barrier.pause()!; expect(await pause.wait(new AbortController().signal)).toBe(false); pause.release(); nextRegistry.close();
});
