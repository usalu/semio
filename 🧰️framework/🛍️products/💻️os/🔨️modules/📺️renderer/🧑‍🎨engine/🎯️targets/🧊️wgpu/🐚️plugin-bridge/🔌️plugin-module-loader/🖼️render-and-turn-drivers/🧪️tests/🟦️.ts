import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { drainTypedOperationBatches, scanTypedOperationPages, TYPED_OPERATION_PAGE_MAGIC, wireTurnStatusTag } from "../../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import fixture from "./🔣️.json";
import { loadProductFunctionsSyncV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import { WgpuDocumentEffectHandoffs, WgpuOperationDocumentLoads, wgpuDocumentEffectOriginMatches } from "../../../📥️operation-document-load/🟦️.ts";

const factory = (path: string, name: string, ports: Record<string, unknown>) => loadProductFunctionsSyncV1(new URL(path, import.meta.url), [name], { ...ports, WgpuTypedOperationDrive: loadProductFunctionsSyncV1(new URL("../../../🧾️typed-operations-and-handle/🟦️.ts", import.meta.url), ["WgpuTypedOperationDrive"], ports).WgpuTypedOperationDrive })[name];

type Turn = { page: number | null; deferred?: number; followUps?: number; ingress?: string; owesAck?: boolean; acks?: number; transportError?: boolean; revoke?: boolean };
function typedPage() {
  const body = new Uint8Array(TYPED_OPERATION_PAGE_MAGIC.length + 30);
  body.set(TYPED_OPERATION_PAGE_MAGIC);
  const header = new DataView(body.buffer, TYPED_OPERATION_PAGE_MAGIC.length);
  header.setUint32(0, 7, true);
  header.setBigUint64(4, 1n, true);
  header.setBigUint64(12, 1n, true);
  header.setUint8(25, 4);
  return { tag: "send-message", val: { target: { tag: "shell", val: 7 }, payload: body } };
}

for (const sample of fixture.cases) test(sample.name, async () => {
  using database = new Database(":memory:");
  const accepted = database.query("select sum(case json_extract(value,'$.transportError') when 1 then 0 else 1+coalesce(json_extract(value,'$.followUps'),0) end) as total from json_each(?)").get(JSON.stringify(sample.turns)) as {total:number};
  expect(accepted.total).toBe(sample.accepted);
  const page0={id:0},page1={id:1},pages=[page0,page1];
  let submitted=0,observed=0,released=false;
  const activation={assertActive(){if(released)throw Error("activation revoked");}};
  const settled=Promise.withResolvers<{error?:Error;frames?:Uint8Array[]}>();
  const ports={
    WGPU_TYPED_OPERATION_SETTLE_LIMIT:64, WGPU_TYPED_OPERATION_DRAIN_BUDGET:4096, WGPU_TYPED_OPERATION_EFFECT_CAPACITY:4096,
    WGPU_SPAWNED_JOB_ROUNDS:2, drainTypedOperationBatches, wireTurnStatusTag, scanTypedOperationPages,
    createTurnOutcomeBroadcast:()=>({push:settled.resolve,stream:null}), createShardCommandIngressPages:()=>pages,
    serializeWgpuActorCall:(_actor:string,work:()=>Promise<void>)=>work(), yieldWgpuUi:async()=>undefined,
    getShardClient:()=>({}), takeSpawnedJobs:()=>[], forgetSpawnedJobs:()=>{}, shellFrameBytes:()=>null,
    pendingTurnEffects:new Map(), stashLeftoverHostEffects:()=>{},
    submitTurn:async(_actor:string,events:readonly unknown[],page:typeof page0|undefined,lease:typeof activation)=>{
      expect(lease).toBe(activation);
      lease.assertActive();
      const turn:Turn=sample.turns[submitted++]!;
      expect(page).toBe(turn.page===null?undefined:pages[turn.page]);
      expect(events).toHaveLength(turn.acks??0);
      if(turn.transportError)throw Error("transport refused");
      return {turn, status:"idle", uiPatches:[], effects:turn.owesAck?[typedPage()]:[], deferredEvents:turn.deferred, commandIngress:turn.ingress?{tag:turn.ingress}:undefined};
    },
  };
  const create=factory("../🟦️.ts","createTurnDrivers",ports);
  const route={lifecycle:{activation},accept:async(result:{turn:Turn})=>{
    observed+=1+(result.turn.followUps??0);
    if(result.turn.revoke)released=true;
    return Array.from({length:result.turn.followUps??0},()=>({status:"idle",uiPatches:[],effects:[]}));
  }};
  const driver=create({requireUiRoute:()=>route,requireActorId:()=>"actor",executeFor:()=>undefined,state:{eventSeq:0},closingInstances:new Set(),actorIdByInstance:new Map([[7,"actor"]]),pluginId:"fixture"});
  driver.channelHandle.enqueue(7,[Uint8Array.of(1)]);
  const result=await settled.promise;
  expect(result.error?.message??null).toBe(sample.error);
  expect(submitted).toBe(sample.turns.length);
  expect(observed).toBe(sample.accepted);
});

test("extension completion hands an owed page acknowledgement to its background drain", async () => {
  let handoff: readonly unknown[] | undefined;
  const ports = {
    scanTypedOperationPages, wireTurnStatusTag, WGPU_TYPED_OPERATION_SETTLE_LIMIT: 0,
    GUEST_HOST_ANSWER_CEILING_BYTES: 1024, guestAnswerPages: (answer: Uint8Array) => ({ prologue: [], terminal: answer }),
    pendingTurnEffects: new Map(), wgpuHostEffect: () => null, wgpuDocumentEffectHandoffs: new WgpuDocumentEffectHandoffs(), shellFrameBytes: () => null, admitSpawnedJob: () => false,
    serializeWgpuActorCall: (_actor: string, work: () => Promise<unknown>) => work(),
    submitTurn: async () => ({ status: "more-work", deferredEvents: 0, uiPatches: [], effects: [typedPage()] }),
  };
  const create = factory("../../📞️extension-and-request-actors/🟦️.ts","createExtensionCompletion",ports);
  const completion = create({ requireActorId: () => "actor", requireUiRoute: () => ({ accept: async () => [] }), executeFor: () => undefined, drainSpawnedJobs: async () => ({ frames: [] }), turnOutcomes: { push() {} }, drainTypedOperations: (_id: number, acknowledgements: readonly unknown[]) => { handoff = acknowledgements; } });
  await completion.captureExtensionCompletion(7, 1n).complete({ ok: Uint8Array.of(1) });
  expect(handoff).toHaveLength(1);
});

test("extension completion cancels the exact document effect held outside the pending carrier", async () => {
  const effect = { loadDocument: { pack: [1], spr: [2] }, operationOrigin: { receiver: 7, operation: 9n, generation: 3n, sequence: 1, attempt: 1 } };
  const handoffs = new WgpuDocumentEffectHandoffs();
  const pendingTurnEffects = new Map([[7, [effect]]]);
  const gate = Promise.withResolvers<void>();
  const ports = {
    scanTypedOperationPages, wireTurnStatusTag, WGPU_TYPED_OPERATION_SETTLE_LIMIT: 0,
    GUEST_HOST_ANSWER_CEILING_BYTES: 1024, guestAnswerPages: (answer: Uint8Array) => ({ prologue: [], terminal: answer }),
    pendingTurnEffects, wgpuHostEffect: (value: unknown) => value, wgpuDocumentEffectHandoffs: handoffs, shellFrameBytes: () => null, admitSpawnedJob: () => false,
    serializeWgpuActorCall: async (_actor: string, work: () => Promise<unknown>) => { await gate.promise; return work(); },
    submitTurn: async () => ({ status: "idle", deferredEvents: 0, uiPatches: [], effects: [] }),
  };
  const create = factory("../../📞️extension-and-request-actors/🟦️.ts", "createExtensionCompletion", ports);
  const owner = create({ requireActorId: () => "actor", requireUiRoute: () => ({ accept: async () => [] }), executeFor: () => undefined, drainSpawnedJobs: async () => ({ frames: [] }), turnOutcomes: { push() {} }, drainTypedOperations: () => {} });
  const completion = owner.captureExtensionCompletion(7, 1n).complete({ ok: Uint8Array.of(1) });
  expect(pendingTurnEffects.has(7)).toBe(false);
  expect(handoffs.cancel(7, "9", "4")).toBe(false);
  expect(handoffs.cancel(7, "9", "3")).toBe(true);
  gate.resolve();
  expect((await completion).requestedEffects).toEqual([]);
});

test("render cancels its exact pending document effect while awaiting its actor", async () => {
  const effect = { loadDocument: { pack: [1], spr: [2] }, operationOrigin: { receiver: 7, operation: 9n, generation: 3n, sequence: 1, attempt: 1 } };
  const handoffs = new WgpuDocumentEffectHandoffs(), pendingTurnEffects = new Map([[7, [effect]]]);
  const gate = Promise.withResolvers<void>();
  const route = { accept: async () => [], project: async () => ({ document: "fixture" }) };
  const ports = { pendingTurnEffects, wgpuHostEffect: (value: unknown) => value, wgpuDocumentEffectHandoffs: handoffs, serializeWgpuActorCall: (_actor: string, work: () => Promise<unknown>) => work(), declareWgpuBootSubphase: () => ({ leave() {} }), RETAINED_DOCUMENT_OPPORTUNITIES: 1, encodePackValue: () => [], submitTurn: async () => { await gate.promise; return { status: "idle", uiPatches: [], effects: [] }; }, leftoverFriendlyEffects: () => [] };
  const create = factory("../🟦️.ts", "createRenderSurface", ports);
  const renderer = create({ requireActorId: () => "actor", requireUiRoute: () => route, executeFor: () => undefined, uiRouteByInstance: new Map([[7, route]]) });
  const rendering = renderer.renderSurface(7, "surface", "body", {});
  expect(pendingTurnEffects.has(7)).toBe(false);
  expect(handoffs.cancel(7, "9", "3")).toBe(true);
  gate.resolve();
  expect((await rendering).effects).toEqual([]);
});

test("pending document cancellation preserves other instances and operations", () => {
  const effect = (operation: bigint) => ({ tag: "load-document", val: {}, operationOrigin: { receiver: 7, operation, generation: 3n, sequence: 1, attempt: 1 } });
  const first = effect(9n), other = effect(10n), pendingTurnEffects = new Map([[7, [first, other]], [8, [first]]]);
  const cancel = loadProductFunctionsSyncV1(new URL("../../../🎛️contributions-and-effects/🟦️.ts", import.meta.url), ["cancelPendingWgpuDocumentEffect"], { pendingTurnEffects, wgpuDocumentEffectOriginMatches }) .cancelPendingWgpuDocumentEffect;
  expect(cancel(7, "9", "4")).toBe(false);
  expect(cancel(7, "9", "3")).toBe(true);
  expect(pendingTurnEffects.get(7)).toEqual([other]);
  expect(pendingTurnEffects.get(8)).toEqual([first]);
});

test("document effect handoffs refuse overflow and retire exact instance ownership", () => {
  const effect = (instance: number, operation: bigint) => ({ loadDocument: {}, operationOrigin: { receiver: instance, operation, generation: 3n, sequence: 1, attempt: 1 } });
  const handoffs = new WgpuDocumentEffectHandoffs(1), first = effect(7, 9n), other = effect(8, 10n);
  const held = handoffs.hold(7, [first]);
  expect(() => handoffs.hold(8, [other])).toThrow("wgpu-document-handoff.capacity");
  expect(handoffs.cancel(8, "9", "3")).toBe(false);
  handoffs.retire(7);
  expect(held.retired()).toBe(true);
  expect(held.take()).toEqual([]);
  const next = handoffs.hold(8, [other]);
  expect(next.take()).toEqual([other]);
});

test("document identities use the same canonical u64 bounds", () => {
  const loads = new WgpuOperationDocumentLoads();
  for (const [value, valid] of [["0", true], ["18446744073709551615", true], ["00", false], ["-1", false], ["18446744073709551616", false]] as const) {
    expect(wgpuDocumentEffectOriginMatches({ receiver: 7, operation: value, generation: "3" }, 7, value, "3")).toBe(valid);
    if (valid) expect(loads.cancel(7, value, "3")).toBe(false);
    else expect(() => loads.cancel(7, value, "3")).toThrow("wgpu-document-load.identity");
  }
});

test("failed extension completion restores uncancelled carried effects", async () => {
  const effect = (operation: bigint) => ({ loadDocument: {}, operationOrigin: { receiver: 7, operation, generation: 3n, sequence: 1, attempt: 1 } });
  const cancelled = effect(9n), other = effect(10n), pendingTurnEffects = new Map([[7, [cancelled, other]]]);
  const handoffs = new WgpuDocumentEffectHandoffs(), gate = Promise.withResolvers<void>();
  const ports = { scanTypedOperationPages, wireTurnStatusTag, WGPU_TYPED_OPERATION_SETTLE_LIMIT: 0, GUEST_HOST_ANSWER_CEILING_BYTES: 1024, guestAnswerPages: (answer: Uint8Array) => ({ prologue: [], terminal: answer }), pendingTurnEffects, wgpuHostEffect: (value: unknown) => value, wgpuDocumentEffectHandoffs: handoffs, shellFrameBytes: () => null, admitSpawnedJob: () => false, serializeWgpuActorCall: async () => { await gate.promise; throw Error("fixture-fault"); } };
  const create = factory("../../📞️extension-and-request-actors/🟦️.ts", "createExtensionCompletion", ports);
  const owner = create({ requireActorId: () => "actor", requireUiRoute: () => ({}), executeFor: () => undefined, drainSpawnedJobs: async () => ({}), turnOutcomes: { push() {} }, drainTypedOperations: () => {} });
  const completion = owner.captureExtensionCompletion(7, 1n).complete({ ok: Uint8Array.of(1) });
  expect(handoffs.cancel(7, "9", "3")).toBe(true);
  gate.resolve();
  await expect(completion).rejects.toThrow("fixture-fault");
  expect(pendingTurnEffects.get(7)).toEqual([other]);
});

test("the Wgpu bridge cancels a held effect through the actual cancel door", async () => {
  const { pluginHandleForBridge } = await import("../../../🟦️.ts");
  const { wgpuDocumentEffectHandoffs } = await import("../../../📥️operation-document-load/🟦️.ts");
  const { pendingTurnEffects } = await import("../../../🎛️contributions-and-effects/🟦️.ts");
  const bridge = pluginHandleForBridge({ destroyApp: async () => {} } as never);
  const effect = { loadDocument: {}, operationOrigin: { receiver: 7001, operation: 9n, generation: 3n, sequence: 1, attempt: 1 } };
  const held = wgpuDocumentEffectHandoffs.hold(7001, [effect]);
  pendingTurnEffects.set(7001, [{ tag: "load-document", val: {}, operationOrigin: effect.operationOrigin }]);
  expect(bridge.cancelOperationDocumentLoad(7001, "9", "4")).toBe(false);
  expect(bridge.cancelOperationDocumentLoad(7001, "9", "3")).toBe(true);
  expect(held.take()).toEqual([]);
  expect(pendingTurnEffects.has(7001)).toBe(false);
  await bridge.destroyApp(7001);
});

test("a refused invocation keeps an unrelated attributed load for the next response", async () => {
  const { performInvocation } = await import("../../../🧾️typed-operations-and-handle/🟦️.ts");
  const { pendingTurnEffects } = await import("../../../🎛️contributions-and-effects/🟦️.ts");
  const instance = 7002;
  const origin = { receiver: instance, operation: 9n, generation: 3n, sequence: 1, attempt: 1 };
  const effect = { tag: "load-document", val: { docPack: [1], spr: [2] }, operationOrigin: origin };
  pendingTurnEffects.set(instance, [effect]);
  try {
    const refused = { command: async () => [{ Error: { fault: [] } }] };
    await expect(performInvocation(refused as never, instance, {}, {})).rejects.toThrow();
    expect(pendingTurnEffects.get(instance)).toEqual([effect]);
    const accepted = { command: async () => [] };
    expect((await performInvocation(accepted as never, instance, {}, {})).requestedEffects).toEqual([{ loadDocument: { pack: [1], spr: [2] }, operationOrigin: origin }]);
    expect(pendingTurnEffects.has(instance)).toBe(false);
  } finally { pendingTurnEffects.delete(instance); }
});

test("background drain submits a handed-off acknowledgement once", async () => {
  const ack = { kind: "fixture-ack" };
  const submitted: unknown[][] = [];
  const ports = {
    WGPU_TYPED_OPERATION_DRAIN_BUDGET: 4, WGPU_TYPED_OPERATION_EFFECT_CAPACITY: 4, WGPU_SPAWNED_JOB_ROUNDS: 2,
    scanTypedOperationPages, wireTurnStatusTag, createTurnOutcomeBroadcast: () => ({ push() {}, stream: null }),
    drainTypedOperationBatches: async (_budget: number, _live: unknown, step: () => Promise<unknown>) => { await step(); return { polls: 1, stopped: "idle" }; },
    serializeWgpuActorCall: (_actor: string, work: () => Promise<unknown>) => work(), yieldWgpuUi: async () => {},
    getShardClient: () => ({}), takeSpawnedJobs: () => [], forgetSpawnedJobs: () => {}, shellFrameBytes: () => null,
    pendingTurnEffects: new Map(), stashLeftoverHostEffects: () => {},
    submitTurn: async (_actor: string, events: unknown[]) => { submitted.push(events); return { status: "idle", uiPatches: [], effects: [], deferredEvents: 0 }; },
  };
  const create = factory("../🟦️.ts","createTurnDrivers",ports);
  const driver = create({ requireUiRoute: () => ({ lifecycle: { activation: {} }, accept: async () => [] }), requireActorId: () => "actor", executeFor: () => undefined, state: {}, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), pluginId: "fixture" });
  await driver.drainTypedOperations(7, [ack]);
  expect(submitted).toEqual([[ack]]);
});

import bodyRevisions from "./🧫️body-revision.json";
import { driveSpawnedJob } from "../../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🧵️spawned-job/🟦️.ts";

test("accepted live body revisions wake exactly once",()=>{
 const publish=loadProductFunctionsSyncV1(new URL("../🟦️.ts",import.meta.url),["publishBackgroundRevisionV1"],{}).publishBackgroundRevisionV1;
 using database=new Database(":memory:");
 for(const row of bodyRevisions){const oracle=database.query("select (? > ? and ?) as wakes").get(row.after,row.before,Number(row.live)) as {wakes:number};let wakes=0;const publications:unknown[]=[];publish(7,row.before,row.after,row.live,(_id:number,value:unknown)=>publications.push(value),()=>wakes++);expect(wakes).toBe(oracle.wakes);expect(wakes).toBe(row.wakes);expect(publications).toHaveLength(row.wakes);if(wakes)expect(publications[0]).toEqual({completed:false,uiScope:{kind:"full"}});}
});

test("isolated job yields its actor between steps and delivers admission progress",async()=>{
 const run=loadProductFunctionsSyncV1(new URL("../🟦️.ts",import.meta.url),["runIsolatedSpawnedJob"],{driveSpawnedJob}).runIsolatedSpawnedJob;let inActor=false,steps=0,admissions=0,cancels=0;
 const result=await run({job:1n,kind:"fixture",input:new Uint8Array(),live:()=>true,serialize:async(work:()=>Promise<unknown>)=>{expect(inActor).toBe(false);inActor=true;try{return await work();}finally{inActor=false;}},yieldTurn:async()=>{expect(inActor).toBe(false);},onAdmission:async()=>{expect(inActor).toBe(false);admissions++;},port:{startJob:async()=>{},stepJob:async()=>++steps===33?{status:"done",value:[7]}:{status:"running"},cancelJob:async()=>{cancels++;}}});expect(result.steps).toBe(33);expect(result.outcome.ok).toEqual(Uint8Array.of(7));expect(admissions).toBe(1);expect(cancels).toBe(0);
});

test("retiring an isolated job cancels its live guest work",async()=>{
 const run=loadProductFunctionsSyncV1(new URL("../🟦️.ts",import.meta.url),["runIsolatedSpawnedJob"],{driveSpawnedJob}).runIsolatedSpawnedJob;let live=true,cancels=0;await expect(run({job:2n,kind:"fixture",input:new Uint8Array(),live:()=>live,serialize:async(work:()=>Promise<unknown>)=>work(),yieldTurn:async()=>{live=false;},port:{startJob:async()=>{},stepJob:async()=>({status:"running"}),cancelJob:async()=>{cancels++;}}})).rejects.toThrow("wgpu-job.owner-retired");expect(cancels).toBe(1);
});

test("isolated progress and completion publish accepted body changes",async()=>{
 const url=new URL("../🟦️.ts",import.meta.url),helpers=loadProductFunctionsSyncV1(url,["runIsolatedSpawnedJob","publishBackgroundRevisionV1"],{driveSpawnedJob});let steps=0,wakes=0;const done=Promise.withResolvers<void>(),events:string[]=[],publications:unknown[]=[];let jobs=[{job:5n,kind:"fixture",placement:"isolated",input:new Uint8Array()}];const route={bodyRevision:0,lifecycle:{activation:{}},accept:async()=>{route.bodyRevision++;return [];}};
 const ports={...helpers,FRAMEWORK_RESERVED_JOB_KIND:"reserved",WGPU_TYPED_OPERATION_SETTLE_LIMIT:0,WGPU_TYPED_OPERATION_DRAIN_BUDGET:4,WGPU_TYPED_OPERATION_EFFECT_CAPACITY:4,WGPU_SPAWNED_JOB_ROUNDS:2,scanTypedOperationPages,wireTurnStatusTag,createTurnOutcomeBroadcast:()=>({push(){},stream:null}),serializeWgpuActorCall:(_id:string,work:()=>Promise<unknown>)=>work(),yieldWgpuUi:async()=>{},getShardClient:()=>({startJob:async()=>{},stepJob:async()=>++steps===33?{status:"done",value:[1]}:{status:"running"},cancelJob:async()=>{}}),takeSpawnedJobs:()=>{const result=jobs;jobs=[];return result;},forgetSpawnedJobs:()=>{},registerIsolatedJobCancellation:()=>()=>{},shellFrameBytes:()=>null,stashLeftoverHostEffects:()=>{},pendingTurnEffects:new Map(),stashOperationPublication:(_id:number,value:unknown)=>publications.push(value),drainTypedOperationBatches:async()=>({polls:0,stopped:"idle"}),submitTurn:async(_actor:string,submitted:{kind:string}[])=>{events.push(submitted[0]!.kind);return {status:"idle",uiPatches:[],effects:[],deferredEvents:0};}};
 const create=factory("../🟦️.ts","createTurnDrivers",ports),driver=create({requireUiRoute:()=>route,requireActorId:()=>"actor",executeFor:()=>undefined,state:{},closingInstances:new Set(),actorIdByInstance:new Map([[7,"actor"]]),pluginId:"fixture",requestRuntimeWake:()=>{if(++wakes===2)done.resolve();}});await driver.drainSpawnedJobs(7,"actor");await Promise.race([done.promise,new Promise((_,reject)=>setTimeout(()=>reject(Error("missing isolated publication")),3000))]);expect(events).toEqual(["job-progress","job-completed"]);expect(publications).toHaveLength(2);expect(wakes).toBe(2);
});

test("render-only spawned jobs schedule their background drain",async()=>{
 let tracked="",drains=0;const route={trackBodySurface:(surface:string)=>{tracked=surface;},accept:async()=>[],project:async()=>({document:"fixture"})},ports={pendingTurnEffects:new Map(),wgpuHostEffect:(effect:unknown)=>effect,wgpuDocumentEffectHandoffs:new WgpuDocumentEffectHandoffs(),serializeWgpuActorCall:(_actor:string,work:()=>Promise<unknown>)=>work(),declareWgpuBootSubphase:()=>({leave(){}}),RETAINED_DOCUMENT_OPPORTUNITIES:1,encodePackValue:()=>[],submitTurn:async()=>({status:"idle",uiPatches:[],effects:[{tag:"spawn-job"}]}),leftoverFriendlyEffects:()=>[]};const create=factory("../🟦️.ts","createRenderSurface",ports),renderer=create({requireActorId:()=>"actor",requireUiRoute:()=>route,executeFor:()=>undefined,uiRouteByInstance:new Map([[7,route]]),drainTypedOperations:()=>{drains++;}});await renderer.renderSurface(7,"surface","body",{});expect(tracked).toBe("surface");expect(drains).toBe(1);
});
