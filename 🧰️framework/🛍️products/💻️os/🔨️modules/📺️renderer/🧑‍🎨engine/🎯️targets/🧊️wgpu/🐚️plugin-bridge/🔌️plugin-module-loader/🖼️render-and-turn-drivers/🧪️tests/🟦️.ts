import { expect, test } from "bun:test";
import { ActivationRegistry } from "@semio-tech/framework";
import { createManifestPublication, captureManifestPublicationBatchV1 } from "../../../../../../🧱️elements/🔌️PluginRuntime/🧩️module-loader/manifest-publication.ts";

const registryFixture = () => new ActivationRegistry({ maxResidentActors: 2, shardClient: {} as never, defaultBudget: {} as never });
import { Database } from "bun:sqlite";
import { drainTypedOperationBatches, scanTypedOperationPages, TYPED_OPERATION_PAGE_MAGIC, wireTurnStatusTag } from "../../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import fixture from "./🔣️.json";
import { parseStoredPluginModuleUrlV1, storedPluginModuleUrlV1 } from "@semio-tech/plugin-registry/hub-source/store";
import { loadProductFunctionsSyncV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import { WgpuDocumentEffectHandoffs, WgpuOperationDocumentLoads, wgpuDocumentEffectOriginMatches } from "../../../📥️operation-document-load/🟦️.ts";
import { allocateWgpuRequestActorId } from "../../🔌️plugin-handle/🧰️module-instance-ids/🟦️.ts";

const factory = (path: string, name: string, ports: Record<string, unknown>) => loadProductFunctionsSyncV1(new URL(path, import.meta.url), [name], { ...ports, WgpuTypedOperationDrive: loadProductFunctionsSyncV1(new URL("../../../🧾️typed-operations-and-handle/🟦️.ts", import.meta.url), ["WgpuTypedOperationDrive"], ports).WgpuTypedOperationDrive })[name];

test("Hub acquisition rejects noncanonical URLs and escaping paths", async () => {
  const generationId = "a".repeat(64), bundleSha256 = "b".repeat(64);
  let moduleUrl = storedPluginModuleUrlV1(generationId, bundleSha256, "plugin/module.js");
  const acquire = loadProductFunctionsSyncV1(new URL("../../../../🎞️frame-worker/📦️assets-and-host-io/🟦️.ts", import.meta.url), ["acquireHubPluginGeneration"], {
    requestHostIo: async () => JSON.stringify({ available: true, pluginId: "fixture", generationId, bundleSha256, programId: "fixture", moduleUrl }),
    parseStoredPluginModuleUrlV1, storedPluginModuleUrlV1, scope: { location: { href: "https://example.test/worker.js" } },
  }).acquireHubPluginGeneration;
  expect((await acquire("fixture", new AbortController().signal)).moduleUrl).toBe(moduleUrl);
  for (const suffix of ["?refresh=1", "#fragment", "/../outside", "/%2e%2e/outside"]) {
    moduleUrl = storedPluginModuleUrlV1(generationId, bundleSha256, "plugin/module.js") + suffix;
    await expect(acquire("fixture", new AbortController().signal)).rejects.toThrow("plugin-generation.invalid-answer");
  }
});

test("worker cancellation removes its pending host I/O and sends the exact request identity", async () => {
  const pendingHostIo = new Map(), messages: Array<{ kind: string; lifecycle: number; requestId: number }> = [];
  const request = loadProductFunctionsSyncV1(new URL("../../../../🎞️frame-worker/📦️assets-and-host-io/🟦️.ts", import.meta.url), ["requestHostIo"], {
    closed: false, closing: false, failed: false, hostIoSeq: 4, setHostIoSeq: () => {}, lifecycle: 9, pendingHostIo,
    scope: { postMessage: (message: typeof messages[number]) => messages.push(message) },
  }).requestHostIo;
  const controller = new AbortController();
  const result = request("{}", null, controller.signal);
  controller.abort();
  await expect(result).rejects.toThrow();
  expect(pendingHostIo.size).toBe(0);
  expect(messages.map(message => [message.kind, message.lifecycle, message.requestId])).toEqual([["host-io", 9, 4], ["host-io-cancel", 9, 4]]);
});

test("preparation leaves published owners untouched and retirement is generation scoped", async () => {
  const handles = new Map<string, unknown>(), owners = new Map<string, unknown>(), manifests = new Map<string, { version: string }>();
  const registry = registryFixture();
  const requestActors: string[] = [];
  let generation = 0;
  const ports = {
    acquirePluginDescriptor: async () => { const version = String(++generation); return { registry, entry: { pluginId: "fixture", moduleUrl: version, caps: [] }, manifest: { version }, packageId: "fixture", componentSha256: version, shardClient: {} }; },
    createInstanceBookkeeping: () => ({ actorIdByInstance: new Map(), closingInstances: new Set(), state: {} }),
    createTurnDrivers: () => ({}), createRenderSurface: () => ({}), createExtensionCompletion: () => ({}), createRequestActor: ({ requestActorId }: { requestActorId: string }) => { requestActors.push(requestActorId); return {}; }, createContributionsAndBackbone: () => ({}),
    buildPluginHandle: () => ({ handle: { pluginId: "fixture", dispose: async () => {} } }),
    registerWgpuGuestBlobOwner: (id: string, owner: unknown) => { owners.set(id, owner); return () => { if (owners.get(id) === owner) owners.delete(id); }; },
    loadedWgpuHandles: handles, wgpuPreparedOwners: new WeakMap(), createManifestPublication, captureManifestPublicationBatchV1,
    contributionManifests: manifests,
    allocateWgpuRequestActorId,
  };
  const { preparePluginModule: prepare, publishWgpuPluginBatchV1: publishBatch } = loadProductFunctionsSyncV1(new URL("../../🟦️.ts", import.meta.url), ["preparePluginModule", "publishWgpuPluginBatchV1"], ports);
  const old = await prepare("fixture", "old", undefined, undefined, () => []);
  expect([handles.size, owners.size, manifests.size]).toEqual([0, 0, 0]);
  const first = old.publish();
  const candidate = await prepare("fixture", "new", undefined, undefined, () => []);
  expect(new Set(requestActors).size).toBe(2);
  expect(handles.get("fixture")).toBe(first);
  expect(manifests.get("fixture")?.version).toBe("1");
  expect(() => candidate.publish()).toThrow();
  const [second] = publishBatch([{ candidate, predecessor: first }]);
  await first.dispose();
  expect(handles.get("fixture")).toBe(second);
  expect(owners.size).toBe(1);
  expect(manifests.get("fixture")?.version).toBe("2");
  await second.dispose();
  expect([handles.size, owners.size, manifests.size]).toEqual([0, 0, 0]);
  expect(() => candidate.publish()).toThrow();
});

test("descriptor admission delays manifest and registry writes until publication", async () => {
  const registry = registryFixture();
  const acquire = loadProductFunctionsSyncV1(new URL("../../🪪️descriptor-and-instance-state/🟦️.ts", import.meta.url), ["acquirePluginDescriptor"], {
    getActivationRegistry: () => registry, getShardClient: () => ({}),
  }).acquirePluginDescriptor;
  const admittedDescriptor = { manifest: { pluginId: "fixture" }, packageId: "fixture", componentSha256: "hash" };
  const prepared = await acquire({ pluginId: "fixture", moduleUrl: "/fixture", admittedDescriptor });
  expect(registry.manifestFor("fixture")).toBeUndefined();
  const publication = createManifestPublication(prepared.registry, prepared.entry);
  publication.publish();
  expect(registry.manifestFor("fixture")).toBe(prepared.entry);
  publication.release();
  expect(registry.manifestFor("fixture")).toBeUndefined();
});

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
  const bridge = pluginHandleForBridge({ pluginId: "fixture", destroyApp: async () => {} } as never);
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
    publishBackgroundRevisionV1: () => {}, stashOperationPublication: () => {},
    WGPU_TYPED_OPERATION_DRAIN_BUDGET: 4, WGPU_TYPED_OPERATION_EFFECT_CAPACITY: 4, WGPU_SPAWNED_JOB_ROUNDS: 2,
    scanTypedOperationPages, wireTurnStatusTag, createTurnOutcomeBroadcast: () => ({ push() {}, stream: null }),
    drainTypedOperationBatches: async (_budget: number, _live: unknown, step: () => Promise<unknown>) => { await step(); return { polls: 1, stopped: "idle" }; },
    serializeWgpuActorCall: (_actor: string, work: () => Promise<unknown>) => work(), yieldWgpuUi: async () => {},
    getShardClient: () => ({}), takeSpawnedJobs: () => [], forgetSpawnedJobs: () => {}, shellFrameBytes: () => null,
    pendingTurnEffects: new Map(), stashLeftoverHostEffects: () => {},
    submitTurn: async (_actor: string, events: unknown[]) => { submitted.push(events); return { status: "idle", uiPatches: [], effects: [], deferredEvents: 0 }; },
  };
  const create = factory("../🟦️.ts","createTurnDrivers",ports);
  const driver = create({ requireUiRoute: () => ({ lifecycle: { activation: { assertActive() {} } }, accept: async () => [] }), requireActorId: () => "actor", executeFor: () => undefined, state: {}, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), pluginId: "fixture" });
  await driver.drainTypedOperations(7, [ack]);
  expect(submitted).toEqual([[ack]]);
});

import bodyRevisions from "./🧫️body-revision.json";
import { driveSpawnedJob } from "../../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🧵️spawned-job/🟦️.ts";

test("the standing drain wakes for body revisions accepted after a completion turn", async () => {
  const { publishBackgroundRevisionV1 } = loadProductFunctionsSyncV1(new URL("../🟦️.ts", import.meta.url), ["publishBackgroundRevisionV1"], {});
  using database = new Database(":memory:");
  for (const row of bodyRevisions) {
    const oracle = database.query("select (? > ? and ?) as wakes").get(row.after, row.before, Number(row.live)) as { wakes: number };
    const actorIdByInstance = new Map([[7, "actor"]]);
    const publications: unknown[] = [];
    let wakes = 0;
    const route = {
      bodyRevision: row.before,
      lifecycle: { activation: { assertActive() {} } },
      accept: async () => {
        route.bodyRevision = row.after;
        if (!row.live) actorIdByInstance.set(7, "replacement");
        return [];
      },
    };
    const ports = {
      publishBackgroundRevisionV1, stashOperationPublication: (instance: number, value: unknown) => publications.push({ instance, value }),
      WGPU_TYPED_OPERATION_DRAIN_BUDGET: 4, WGPU_TYPED_OPERATION_EFFECT_CAPACITY: 4, WGPU_SPAWNED_JOB_ROUNDS: 2,
      scanTypedOperationPages, wireTurnStatusTag, createTurnOutcomeBroadcast: () => ({ push() {}, stream: null }),
      drainTypedOperationBatches: async (_budget: number, _live: unknown, step: () => Promise<unknown>) => { await step(); return { polls: 1, stopped: "idle" }; },
      serializeWgpuActorCall: (_actor: string, work: () => Promise<unknown>) => work(), yieldWgpuUi: async () => {},
      getShardClient: () => ({}), takeSpawnedJobs: () => [], forgetSpawnedJobs: () => {},
      pendingTurnEffects: new Map(), shellFrameBytes: () => null,
      submitTurn: async () => ({ status: "idle", uiPatches: [], effects: [], deferredEvents: 0 }),
    };
    const create = factory("../🟦️.ts", "createTurnDrivers", ports);
    const driver = create({
      requireUiRoute: () => route, requireActorId: () => "actor", executeFor: () => undefined,
      state: {}, closingInstances: new Set(), actorIdByInstance, pluginId: "fixture", requestRuntimeWake: () => { wakes++; },
    });
    await driver.drainTypedOperations(7);
    expect(wakes).toBe(oracle.wakes);
    expect(publications).toEqual(row.wakes ? [{ instance: 7, value: { completed: false, uiScope: { kind: "full" } } }] : []);
  }
});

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
 const url=new URL("../🟦️.ts",import.meta.url),helpers=loadProductFunctionsSyncV1(url,["runIsolatedSpawnedJob","publishBackgroundRevisionV1"],{driveSpawnedJob});let steps=0,wakes=0;const done=Promise.withResolvers<void>(),events:string[]=[],publications:unknown[]=[];let jobs=[{job:5n,kind:"fixture",placement:"isolated",input:new Uint8Array()}];const route={bodyRevision:0,lifecycle:{activation:{assertActive(){}}},accept:async()=>{route.bodyRevision++;return [];}};
 const ports={...helpers,FRAMEWORK_RESERVED_JOB_KIND:"reserved",WGPU_TYPED_OPERATION_SETTLE_LIMIT:0,WGPU_TYPED_OPERATION_DRAIN_BUDGET:4,WGPU_TYPED_OPERATION_EFFECT_CAPACITY:4,WGPU_SPAWNED_JOB_ROUNDS:2,scanTypedOperationPages,wireTurnStatusTag,createTurnOutcomeBroadcast:()=>({push(){},stream:null}),serializeWgpuActorCall:(_id:string,work:()=>Promise<unknown>)=>work(),yieldWgpuUi:async()=>{},getShardClient:()=>({startJob:async()=>{},stepJob:async()=>++steps===33?{status:"done",value:[1]}:{status:"running"},cancelJob:async()=>{}}),takeSpawnedJobs:()=>{const result=jobs;jobs=[];return result;},forgetSpawnedJobs:()=>{},registerIsolatedJobCancellation:()=>()=>{},shellFrameBytes:()=>null,stashLeftoverHostEffects:()=>{},pendingTurnEffects:new Map(),stashOperationPublication:(_id:number,value:unknown)=>publications.push(value),drainTypedOperationBatches:async()=>({polls:0,stopped:"idle"}),submitTurn:async(_actor:string,submitted:{kind:string}[])=>{events.push(submitted[0]!.kind);return {status:"idle",uiPatches:[],effects:[],deferredEvents:0};}};
 const create=factory("../🟦️.ts","createTurnDrivers",ports),driver=create({requireUiRoute:()=>route,requireActorId:()=>"actor",executeFor:()=>undefined,state:{},closingInstances:new Set(),actorIdByInstance:new Map([[7,"actor"]]),pluginId:"fixture",requestRuntimeWake:()=>{if(++wakes===2)done.resolve();}});await driver.drainSpawnedJobs(7,"actor");await Promise.race([done.promise,new Promise((_,reject)=>setTimeout(()=>reject(Error("missing isolated publication")),3000))]);expect(events).toEqual(["job-progress","job-completed"]);expect(publications).toHaveLength(2);expect(wakes).toBe(2);
});

test("render-only spawned jobs schedule their background drain",async()=>{
 let tracked="",drains=0;const route={trackBodySurface:(surface:string)=>{tracked=surface;},accept:async()=>[],project:async()=>({document:"fixture"})},ports={pendingTurnEffects:new Map(),wgpuHostEffect:(effect:unknown)=>effect,wgpuDocumentEffectHandoffs:new WgpuDocumentEffectHandoffs(),serializeWgpuActorCall:(_actor:string,work:()=>Promise<unknown>)=>work(),declareWgpuBootSubphase:()=>({leave(){}}),RETAINED_DOCUMENT_OPPORTUNITIES:1,encodePackValue:()=>[],submitTurn:async()=>({status:"idle",uiPatches:[],effects:[{tag:"spawn-job"}]}),leftoverFriendlyEffects:()=>[]};const create=factory("../🟦️.ts","createRenderSurface",ports),renderer=create({requireActorId:()=>"actor",requireUiRoute:()=>route,executeFor:()=>undefined,uiRouteByInstance:new Map([[7,route]]),drainTypedOperations:()=>{drains++;}});await renderer.renderSurface(7,"surface","body",{});expect(tracked).toBe("surface");expect(drains).toBe(1);
});


test("timer delivery uses the captured lifecycle, accepts patches and retains host effects", async () => {
  const id = 9007199254740993n, calls: bigint[] = [], effects: unknown[] = [], frames: unknown[] = [];
  let wakes = 0, revoked = false, delayed = false;
  const gate = Promise.withResolvers<void>();
  const activation = { assertActive() { if (revoked) throw Error("retired"); } };
  const turn = { status: "idle", uiPatches: [], effects: [{ tag: "notify", val: { message: "timer" } }] };
  const route = { bodyRevision: 0, lifecycle: { activation, pollTimer: async (value: bigint) => { calls.push(value); return turn; } }, accept: async () => { route.bodyRevision++; return []; } };
  const ports = { FRAMEWORK_RESERVED_JOB_KIND: "reserved", DEFAULT_SHARD_BUDGET: {}, WGPU_TYPED_OPERATION_SETTLE_LIMIT: 0, WGPU_TYPED_OPERATION_DRAIN_BUDGET: 1, WGPU_TYPED_OPERATION_EFFECT_CAPACITY: 8, WGPU_SPAWNED_JOB_ROUNDS: 1, scanTypedOperationPages, wireTurnStatusTag, coerceTurnResult: (value: unknown) => value, createTurnOutcomeBroadcast: () => ({ push: (value: unknown) => frames.push(value), stream: null }), serializeWgpuActorCall: async (_actor: string, work: () => Promise<unknown>) => { if (delayed) await gate.promise; return work(); }, yieldWgpuUi: async () => {}, getShardClient: () => ({}), takeSpawnedJobs: () => [], forgetSpawnedJobs: () => {}, shellFrameBytes: () => null, stashLeftoverHostEffects: (_instance: number, value: unknown[]) => effects.push(...value), pendingTurnEffects: new Map(), stashOperationPublication: () => {}, drainTypedOperationBatches: async () => ({ polls: 0, stopped: "idle" }), publishBackgroundRevisionV1: () => {}, submitTurn: async () => { throw Error("timer bypassed lifecycle"); } };
  const create = factory("../🟦️.ts", "createTurnDrivers", ports);
  const driver = create({ requireUiRoute: () => route, requireActorId: () => "actor", executeFor: () => (work: () => Promise<unknown>) => work(), state: {}, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), pluginId: "fixture", requestRuntimeWake: () => { wakes++; } });
  await driver.deliverTimer(7, "actor", activation, id);
  expect(calls).toEqual([id]);
  expect(effects).toEqual(turn.effects);
  expect(wakes).toBe(1);
  delayed = true;
  const queued = driver.deliverTimer(7, "actor", activation, id);
  revoked = true;
  gate.resolve();
  await queued;
  expect(calls).toEqual([id]);
});


test("host-owned timer effects never enter the shell effect ledger", () => {
  const pending = new Map<number, unknown[]>();
  const url = new URL("../../../🎛️contributions-and-effects/🟦️.ts", import.meta.url);
  const { wgpuHostEffect, stashLeftoverHostEffects } = loadProductFunctionsSyncV1(url, ["wgpuHostEffect", "stashLeftoverHostEffects"], { pendingTurnEffects: pending, offerWgpuClipboardEffect: () => false, admitSpawnedJob: () => false, shellFrameBytes: () => null });
  const timer = { tag: "set-timer", val: { id: 7n, afterMs: 40, repeat: false } };
  expect(wgpuHostEffect(timer)).toBeNull();
  expect(stashLeftoverHostEffects(7, [timer])).toBe(0);
  expect(pending.has(7)).toBe(false);
});


test("opening settles original turns in order before acknowledging lifecycle capture", async () => {
  const first = { original: { id: 1 }, effects: [{ tag: "notify" }], uiPatches: [], status: "more-work" };
  const second = { original: { id: 2 }, effects: [{ tag: "set-timer" }], uiPatches: [], status: "idle" };
  const ack = { effects: [], uiPatches: [], status: "idle", coldPairIngress: { tag: "idle" } };
  const accepted: unknown[] = [];
  let phase = "captured", receipt: unknown = { kind: "captured" };
  const lifecycle = { get pendingReceipt() { return receipt; }, progress: () => ({ kind: phase }), acknowledge: async () => { receipt = null; phase = "open"; return ack; } };
  const { settleInstanceLifecycle } = await import("../../../🍽️ui-intake-and-route/🟦️.ts");
  const { pendingTurnEffects } = await import("../../../🎛️contributions-and-effects/🟦️.ts");
  pendingTurnEffects.delete(7);
  await settleInstanceLifecycle(lifecycle as never, { accept: async (turn: unknown) => { accepted.push(turn); return []; } } as never, [first, second] as never, (work: () => Promise<unknown>) => work() as never, 7);
  expect(accepted).toEqual([first, second, expect.objectContaining({ original: ack })]);
  expect(pendingTurnEffects.get(7)).toEqual([{ tag: "notify" }]);
  pendingTurnEffects.delete(7);
  expect((accepted[0] as typeof first).original).toBe(first.original);
});


test("concurrent extension requests keep exact response ownership", async () => {
  const fixture = await Bun.file(new URL("./🔀️concurrent-request.json", import.meta.url)).json();
  const { createWgpuRequestTimers, registerWgpuActorTimers } = await import("../../../⏱️timers/🟦️.ts");
  const { driveInboundRequest } = await import("../../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📥️inbound-request/🟦️.ts");
  const { serializeWgpuActorCall } = await import("../../../🧵️shard-and-actor-calls/🟦️.ts");
  const pending: Array<{ req: bigint; byte: number }> = [];
  const activation = { assertActive() {} };
  const response = (entry: { req: bigint; byte: number }) => ({ tag: "respond", val: { req: entry.req, outcome: { tag: "ok", val: [entry.byte] } } });
  const { createRetiredRequests, retiredResponsesOnly } = await import("../../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📥️inbound-request/retired.ts");
    const ports = { driveInboundRequest, createRetiredRequests, retiredResponsesOnly, createWgpuRequestTimers, registerWgpuActorTimers, INBOUND_REQUEST_TURN_BUDGET: 64, serializeWgpuActorCall, getShardClient: () => ({ captureActorActivation: () => activation }), extensionRequestActivationReason: () => "test", GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES: 4096, GUEST_HOST_ANSWER_CEILING_BYTES: 4096, SemioFaultError: Error, submitTurn: async (_actor: string, events: any[], _page: unknown, owner: unknown) => {
    if (owner !== activation) throw Error("wrong activation");
    if (events.length) { const request = events[0].payload; pending.push({ req: request.req, byte: request.params.payload[0] }); await Promise.resolve(); if (pending.length > 1) return { status: "more-work", effects: [response(pending.pop()!)] }; return { status: "more-work", effects: [] }; }
    const entry = pending.shift(); return { status: entry ? "more-work" : "idle", effects: entry ? [response(entry)] : [] };
  } };
  const create = loadProductFunctionsSyncV1(new URL("../../📞️extension-and-request-actors/🟦️.ts", import.meta.url), ["createRequestActor"], ports).createRequestActor;
  const actor = create({ state: { inboundRequestSeq: 0n }, pluginId: "fixture", requestActorId: "fixture#request", registry: { activate: async () => {}, cancel() {} }, captureExtensionCompletion() {} });
  const results = await Promise.all(fixture.requests.map((row: { payload: number }) => actor.invoke("evaluate", Uint8Array.of(row.payload))));
  using database = new Database(":memory:");
  database.run("create table expected (position integer, answer integer)");
  fixture.requests.forEach((row: { answer: number }, index: number) => database.run("insert into expected values (?, ?)", [index, row.answer]));
  const oracle = database.query("select answer from expected order by position").all() as { answer: number }[];
  expect(results.map((bytes: Uint8Array) => bytes[0])).toEqual(oracle.map(row => row.answer));
  await actor.retireRequestActor();
});


test("failed instance opening disposes its registered timer owner", async () => {
  let closed = 0, cancelled = 0, retiredEffects = 0;
  const retiredInvocations: number[] = [];
  const retiredDownloads: number[] = [];
  const transfers: Array<[string, number, bigint]> = [];
  const { owner, other, operation } = fixture.download;
  const transfer = async (actor: string, id: number, op: bigint) => { transfers.push([actor, id, op]); };
  const actors = new Map<number, string>(), lifecycles = new Map(), routes = new Map();
  const lifecycle = { activation: { assertActive() {} }, open: async () => { throw Error("fixture-open-failed"); } };
  const ports = { retireWgpuDownloads: (id: number) => retiredDownloads.push(id), globalInstanceIds: { next: owner }, activationReasonForAppId: () => "test", declareWgpuBootSubphase: () => ({ leave() {} }), DEFAULT_SHARD_BUDGET: {}, encodePackValue: () => [], createWgpuActorTimers: () => ({}), registerWgpuActorTimers: () => () => { closed++; }, mediaTransportPort: () => ({}), settleFailedInstanceOpen: async (error: unknown, cleanup: () => Promise<void>) => { await cleanup(); throw error; } };
  const build = loadProductFunctionsSyncV1(new URL("../../🔌️plugin-handle/🟦️.ts", import.meta.url), ["buildPluginHandle"], ports).buildPluginHandle;
  const { handle } = build({ pluginId: "fixture", manifest: {}, packageId: "fixture", componentSha256: "", state: { disposing: false, eventSeq: 0 }, actorIdByInstance: actors, closingInstances: new Set(), registry: { manifestFor: () => lifecycle, activate: async () => {}, cancel: () => { cancelled++; } }, shardClient: { captureInstanceLifecycle: () => lifecycle, takeSegmentedDownloadChunk: transfer, retireSegmentedDownload: transfer }, lifecycleByInstance: lifecycles, executeFor: () => (work: () => Promise<unknown>) => work(), uiRouteByInstance: routes, channelHandle: {}, channelRequests: {}, channelByInstance: new Map(), openingInstances: new Map(), retiringInstances: new Map(), releaseInstance: (id: number) => { actors.delete(id); lifecycles.delete(id); }, requireChannel: () => {}, renderSurface: () => {}, requireActorId: (id: number) => { if (!actors.has(id)) throw Error("unknown owner"); return actors.get(id); }, deliverTimer: async () => {}, captureExtensionCompletion: () => {}, invoke: () => {}, dispatchInvokeExtension: () => {}, pushScopedContributions: () => {}, documentBackbone: () => {}, receiveDocumentBackbone: () => {}, codecActorId: () => {}, retireRequestActor: async () => {}, turnOutcomes: { push() {}, complete() {} }, retireInvocations: (id: number) => retiredInvocations.push(id), retireHostDocumentEffects: () => { retiredEffects++; } });
  await expect(handle.createApp("fixture-app")).rejects.toThrow("fixture-open-failed");
  expect(closed).toBe(1);
  expect(retiredEffects).toBe(1);
  expect(retiredInvocations).toEqual([owner]);
  expect(retiredDownloads).toEqual([owner]);
  actors.set(other, "live");
  expect(() => handle.takeSegmentedDownloadChunk(owner, BigInt(operation))).toThrow("unknown owner");
  await handle.takeSegmentedDownloadChunk(other, BigInt(operation));
  await handle.retireSegmentedDownload(other, BigInt(operation));
  using db = new Database(":memory:");
  const row = db.query("SELECT ?1 AS owner, CAST(CAST(?2 AS INTEGER) AS TEXT) AS operation").get(other, operation) as {owner: number; operation: string};
  expect(transfers).toEqual(Array(2).fill(["live", row.owner, BigInt(row.operation)]));
  actors.delete(other);
  expect(cancelled).toBe(1);
  expect(actors.size).toBe(0);
});


test("extension request remains owned until its timer answers", async () => {
  const { createWgpuRequestTimers, registerWgpuActorTimers, observeWgpuActorTimers } = await import("../../../⏱️timers/🟦️.ts");
  const { driveInboundRequest } = await import("../../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📥️inbound-request/🟦️.ts");
  const { serializeWgpuActorCall } = await import("../../../🧵️shard-and-actor-calls/🟦️.ts");
  const activation = { assertActive() {} }, id = 9007199254740993n, calls: string[] = [];
  const ports = { driveInboundRequest, createWgpuRequestTimers, registerWgpuActorTimers, INBOUND_REQUEST_TURN_BUDGET: 64, serializeWgpuActorCall, getShardClient: () => ({ captureActorActivation: () => activation }), extensionRequestActivationReason: () => "test", GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES: 4096, GUEST_HOST_ANSWER_CEILING_BYTES: 4096, SemioFaultError: Error, submitTurn: async (actor: string, events: any[], _page: unknown, owner: unknown) => {
    expect(owner).toBe(activation);
    const event = events[0]; calls.push(event.kind);
    const result = event.kind === "request" ? { status: "idle", effects: [{ tag: "set-timer", val: { id, afterMs: 0, repeat: false } }] } : { status: "idle", effects: [{ tag: "respond", val: { req: 1n, outcome: { tag: "ok", val: [42] } } }] };
    if (event.kind === "timer") expect(event.payload.id).toBe(id);
    observeWgpuActorTimers(actor, result);
    return result;
  } };
  const create = loadProductFunctionsSyncV1(new URL("../../📞️extension-and-request-actors/🟦️.ts", import.meta.url), ["createRequestActor"], ports).createRequestActor;
  const actor = create({ state: { inboundRequestSeq: 0n }, pluginId: "fixture-timer", requestActorId: "fixture-timer#request", registry: { activate: async () => {}, cancel() {} }, captureExtensionCompletion() {} });
  const result = await Promise.race([actor.invoke("evaluate", Uint8Array.of(42)), new Promise<never>((_, reject) => setTimeout(() => reject(Error("timer stalled")), 3000))]);
  expect([...result]).toEqual([42]);
  expect(calls).toEqual(["request", "timer"]);
  await actor.retireRequestActor();
});


test("idle timer consumes retired replies but refuses an unknown future response", async () => {
  const fixture = await Bun.file(new URL("./🔀️concurrent-request.json", import.meta.url)).json();
  const { createWgpuRequestTimers, registerWgpuActorTimers, observeWgpuActorTimers } = await import("../../../⏱️timers/🟦️.ts");
  const { driveInboundRequest } = await import("../../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📥️inbound-request/🟦️.ts");
  const { serializeWgpuActorCall } = await import("../../../🧵️shard-and-actor-calls/🟦️.ts");
  using database = new Database(":memory:");
  for (const row of fixture.lateReplies) {
    const expected = database.query("select cast(? as integer) <= 1 as accepted").get(row.replyId) as { accepted: number };
    expect(Boolean(expected.accepted)).toBe(row.accepted);
    const controller = new AbortController(), idle = Promise.withResolvers<void>(), activation = { assertActive() {} };
    const actorName = "fixture-late-" + row.name;
    const respond = (req: bigint, byte: number) => ({ tag: "respond", val: { req, outcome: { tag: "ok", val: [byte] } } });
    const ports = { driveInboundRequest, createWgpuRequestTimers, registerWgpuActorTimers, INBOUND_REQUEST_TURN_BUDGET: 64, serializeWgpuActorCall, wireRespondAnswer: (await import("@semio-tech/framework-actor/wire-turn")).wireRespondAnswer, wireTurnStatusTag, getShardClient: () => ({ captureActorActivation: () => activation }), extensionRequestActivationReason: () => "test", GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES: 4096, GUEST_HOST_ANSWER_CEILING_BYTES: 4096, SemioFaultError: Error, submitTurn: async (id: string, events: any[]) => {
      const event = events[0];
      let effects: any[];
      if (event.kind === "timer") { effects = [row.effect === "notify" ? { tag: "notify", val: {} } : respond(BigInt(row.replyId), 11)]; idle.resolve(); }
      else if (event.payload.req === 1n) { effects = [{ tag: "set-timer", val: { id: 8n, afterMs: 0, repeat: false } }]; controller.abort(); }
      else effects = [respond(event.payload.req, 22)];
      const result = { status: "idle", effects, uiPatches: [], presence: [], coldPairIngress: { kind: "idle" } };
      observeWgpuActorTimers(id, result);
      return result;
    } };
    const create = loadProductFunctionsSyncV1(new URL("../../📞️extension-and-request-actors/🟦️.ts", import.meta.url), ["createRequestActor"], ports).createRequestActor;
    const actor = create({ state: { inboundRequestSeq: 0n }, pluginId: actorName, requestActorId: `${actorName}#request`, registry: { activate: async () => {}, cancel() {} }, captureExtensionCompletion() {} });
    await expect(actor.invoke("evaluate", Uint8Array.of(11), { signal: controller.signal })).rejects.toThrow();
    await idle.promise;
    await new Promise(resolve => setTimeout(resolve, 0));
    if (row.accepted) expect([...(await actor.invoke("evaluate", Uint8Array.of(22)))]).toEqual([22]);
    else await expect(actor.invoke("evaluate", Uint8Array.of(22))).rejects.toThrow("unrouted-effect");
    await actor.retireRequestActor();
  }
});

test("the WGPU actor turn queue releases settled payloads without releasing a successor", async () => {
  const { actorTurnChains, submitActorWork } = await import("../../../🧵️shard-and-actor-calls/🟦️.ts");
  using database = new Database(":memory:");
  database.exec("CREATE TEMP TABLE pending (turn INTEGER PRIMARY KEY)");
  for (const row of fixture.actorTurnRetirement) {
    database.exec("INSERT INTO pending VALUES (1), (2)");
    const outstanding = () => (database.query("SELECT COUNT(*) AS count FROM pending").get() as { count: number }).count;
    const actor = "test-actor-turn-retirement";
    const first = Promise.withResolvers<string>();
    const second = Promise.withResolvers<string>();
    const started = Promise.withResolvers<void>();
    const settle = (turn: Promise<string>) => turn.then(value => value, (error: Error) => error.message);
    const one = settle(submitActorWork(actor, () => first.promise));
    const two = settle(submitActorWork(actor, () => { started.resolve(); return second.promise; }));
    const successor = actorTurnChains.get(actor);
    try {
      if (row.reject) first.reject(new Error("first turn")); else first.resolve("first turn");
      expect(await one).toBe("first turn");
      await started.promise;
      database.exec("DELETE FROM pending WHERE turn = 1");
      expect(actorTurnChains.get(actor)).toBe(successor);
      expect(actorTurnChains.has(actor)).toBe(outstanding() > 0);
      if (row.reject) second.reject(new Error("second turn")); else second.resolve("second turn");
      expect(await two).toBe("second turn");
      database.exec("DELETE FROM pending WHERE turn = 2");
      expect(actorTurnChains.has(actor)).toBe(outstanding() > 0);
    } finally { actorTurnChains.delete(actor); }
  }
});

test("a background failure wakes only the renderer that owns the activation", async () => {
  using database = new Database(":memory:");
  for (const row of fixture.backgroundFaults) {
    const oracle = database.query("SELECT (? IS NULL AND NOT ?) AS wakes").get(row.replacement, Number(row.revoked)) as { wakes: number };
    const owners = new Map([[7, "actor"]]);
    const fault = new Error("background Poll failed");
    const delivered: unknown[] = [];
    let revoked = false;
    const route = { lifecycle: { activation: { assertActive() { if (revoked) throw new Error("revoked"); } } } };
    const ports = {
      WGPU_TYPED_OPERATION_DRAIN_BUDGET: 4, scanTypedOperationPages, wireTurnStatusTag,
      createTurnOutcomeBroadcast: () => ({ push() {}, stream: null }),
      serializeWgpuActorCall: (_actor: string, work: () => Promise<unknown>) => work(),
      drainTypedOperationBatches: async (_budget: number, _live: unknown, step: () => Promise<unknown>) => { await step(); },
      yieldWgpuUi: async () => {},
      stashOperationPublication: (instance: number, value: unknown) => delivered.push({ instance, value }),
      submitTurn: async () => {
        if (row.replacement !== null) owners.set(7, row.replacement);
        revoked = row.revoked;
        throw fault;
      },
    };
    const create = factory("../🟦️.ts", "createTurnDrivers", ports);
    const driver = create({
      requireUiRoute: () => route, requireActorId: () => "actor", executeFor: () => undefined,
      state: {}, closingInstances: new Set(), actorIdByInstance: owners, pluginId: "fixture",
      requestRuntimeWake: () => { delivered.push("wake"); },
    });
    await driver.drainTypedOperations(7);
    expect(oracle.wakes).toBe(row.wakes);
    expect(delivered).toEqual(oracle.wakes ? [
      { instance: 7, value: { completed: false, fault: fault.message } }, "wake",
    ] : []);
  }
});

test("detached completion publishes its effect without a body revision", async () => {
  const url = new URL("../🟦️.ts", import.meta.url), helpers = loadProductFunctionsSyncV1(url, ["runIsolatedSpawnedJob", "publishBackgroundRevisionV1"], { driveSpawnedJob });
  const done = Promise.withResolvers<void>(), publications: unknown[] = [], pending = new Map<number, unknown[]>();
  let jobs = [{ job: 5n, kind: "fixture", placement: "isolated", input: new Uint8Array() }];
  const route = { bodyRevision: 0, lifecycle: { activation: { assertActive() {} } }, accept: async () => [] };
  const ports = { ...helpers, FRAMEWORK_RESERVED_JOB_KIND: "reserved", WGPU_TYPED_OPERATION_SETTLE_LIMIT: 0, WGPU_TYPED_OPERATION_DRAIN_BUDGET: 4, WGPU_TYPED_OPERATION_EFFECT_CAPACITY: 4, WGPU_SPAWNED_JOB_ROUNDS: 2, scanTypedOperationPages, wireTurnStatusTag, createTurnOutcomeBroadcast: () => ({ push() {}, stream: null }), serializeWgpuActorCall: (_id: string, work: () => Promise<unknown>) => work(), yieldWgpuUi: async () => {}, getShardClient: () => ({ startJob: async () => {}, stepJob: async () => ({ status: "done", value: [1] }), cancelJob: async () => {} }), takeSpawnedJobs: () => { const result = jobs; jobs = []; return result; }, forgetSpawnedJobs: () => {}, registerIsolatedJobCancellation: () => () => {}, shellFrameBytes: () => null, admitSpawnedJob: () => false, offerWgpuClipboardEffect: () => false, wgpuHostEffect: (value: unknown) => value, stashLeftoverHostEffects: (id: number, effects: unknown[]) => { pending.set(id, effects); return effects.length; }, pendingTurnEffects: pending, stashOperationPublication: (_id: number, value: unknown) => publications.push(value), drainTypedOperationBatches: async () => ({ polls: 0, stopped: "idle" }), submitTurn: async (_actor: string, submitted: { kind: string }[]) => ({ status: "idle", uiPatches: [], effects: submitted[0]!.kind === "job-completed" ? [{ tag: "dispatch-action", val: "fill" }] : [], deferredEvents: 0 }) };
  const create = factory("../🟦️.ts", "createTurnDrivers", ports), driver = create({ requireUiRoute: () => route, requireActorId: () => "actor", executeFor: () => undefined, state: {}, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), pluginId: "fixture", requestRuntimeWake: () => done.resolve() });
  await driver.drainSpawnedJobs(7, "actor");
  await Promise.race([done.promise, new Promise((_, reject) => setTimeout(() => reject(Error("detached effect was not published")), 1000))]);
  expect(publications).toEqual([{ completed: false, requestedEffects: [{ tag: "dispatch-action", val: "fill" }] }]);
  expect(pending.get(7) ?? []).toEqual([]);
});

test("detached typed completion retains its accompanying effect", async () => {
  const url = new URL("../🟦️.ts", import.meta.url), helpers = loadProductFunctionsSyncV1(url, ["runIsolatedSpawnedJob", "publishBackgroundRevisionV1"], { driveSpawnedJob });
  const done = Promise.withResolvers<void>(), publications: unknown[] = [], pending = new Map<number, unknown[]>();
  let jobs = [{ job: 6n, kind: "fixture", placement: "isolated", input: new Uint8Array() }];
  const route = { bodyRevision: 0, lifecycle: { activation: { assertActive() {} } }, accept: async () => [] };
  const effect = { tag: "dispatch-action", val: "fill" };
  const ports = { ...helpers, FRAMEWORK_RESERVED_JOB_KIND: "reserved", WGPU_TYPED_OPERATION_SETTLE_LIMIT: 0, WGPU_TYPED_OPERATION_DRAIN_BUDGET: 4, WGPU_TYPED_OPERATION_EFFECT_CAPACITY: 4, WGPU_SPAWNED_JOB_ROUNDS: 2, scanTypedOperationPages, wireTurnStatusTag, decodeAppFrame: () => ({ OperationCompleted: {} }), createTurnOutcomeBroadcast: () => ({ push: () => done.resolve(), stream: null }), serializeWgpuActorCall: (_id: string, work: () => Promise<unknown>) => work(), yieldWgpuUi: async () => {}, getShardClient: () => ({ startJob: async () => {}, stepJob: async () => ({ status: "done", value: [1] }), cancelJob: async () => {} }), takeSpawnedJobs: () => { const result = jobs; jobs = []; return result; }, forgetSpawnedJobs: () => {}, registerIsolatedJobCancellation: () => () => {}, shellFrameBytes: (value: { tag: string }) => value.tag === "completion" ? Uint8Array.of(1) : null, shellFrameAnswersACaller: () => true, wgpuHostEffect: (value: unknown) => value, stashLeftoverHostEffects: (id: number, effects: unknown[]) => { pending.set(id, effects.filter((value: any) => value.tag !== "completion")); }, pendingTurnEffects: pending, stashOperationPublication: (_id: number, value: unknown) => publications.push(value), drainTypedOperationBatches: async () => ({ polls: 0, stopped: "idle" }), submitTurn: async () => ({ status: "idle", uiPatches: [], effects: [{ tag: "completion" }, effect], deferredEvents: 0 }) };
  const create = factory("../🟦️.ts", "createTurnDrivers", ports), driver = create({ requireUiRoute: () => route, requireActorId: () => "actor", executeFor: () => undefined, state: {}, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), pluginId: "fixture", requestRuntimeWake: () => {} });
  await driver.drainSpawnedJobs(7, "actor");
  await Promise.race([done.promise, new Promise((_, reject) => setTimeout(() => reject(Error("completion not delivered")), 1000))]);
  expect(publications).toEqual([]);
  expect(pending.get(7)).toEqual([effect]);
});

test("detached dispatch never overtakes an older pending effect", async () => {
  const url = new URL("../🟦️.ts", import.meta.url), helpers = loadProductFunctionsSyncV1(url, ["runIsolatedSpawnedJob", "publishBackgroundRevisionV1"], { driveSpawnedJob });
  const done = Promise.withResolvers<void>(), publications: unknown[] = [], pending = new Map<number, unknown[]>([[7, [{ tag: "notify" }]]]);
  let jobs = [{ job: 5n, kind: "fixture", placement: "isolated", input: new Uint8Array() }];
  const route = { bodyRevision: 0, lifecycle: { activation: { assertActive() {} } }, accept: async () => [] };
  const ports = { ...helpers, FRAMEWORK_RESERVED_JOB_KIND: "reserved", WGPU_TYPED_OPERATION_SETTLE_LIMIT: 0, WGPU_TYPED_OPERATION_DRAIN_BUDGET: 4, WGPU_TYPED_OPERATION_EFFECT_CAPACITY: 4, WGPU_SPAWNED_JOB_ROUNDS: 2, scanTypedOperationPages, wireTurnStatusTag, createTurnOutcomeBroadcast: () => ({ push() {}, stream: null }), serializeWgpuActorCall: (_id: string, work: () => Promise<unknown>) => work(), yieldWgpuUi: async () => {}, getShardClient: () => ({ startJob: async () => {}, stepJob: async () => ({ status: "done", value: [1] }), cancelJob: async () => {} }), takeSpawnedJobs: () => { const result = jobs; jobs = []; return result; }, forgetSpawnedJobs: () => {}, registerIsolatedJobCancellation: () => () => {}, shellFrameBytes: () => null, admitSpawnedJob: () => false, offerWgpuClipboardEffect: () => false, wgpuHostEffect: (value: unknown) => value, stashLeftoverHostEffects: (id: number, effects: unknown[]) => { pending.set(id, [...(pending.get(id) ?? []), ...effects]); if (effects.length) done.resolve(); return effects.length; }, pendingTurnEffects: pending, stashOperationPublication: (_id: number, value: unknown) => publications.push(value), drainTypedOperationBatches: async () => ({ polls: 0, stopped: "idle" }), submitTurn: async (_actor: string, submitted: { kind: string }[]) => ({ status: "idle", uiPatches: [], effects: submitted[0]!.kind === "job-completed" ? [{ tag: "dispatch-action", val: "fill" }] : [], deferredEvents: 0 }) };
  const create = factory("../🟦️.ts", "createTurnDrivers", ports), driver = create({ requireUiRoute: () => route, requireActorId: () => "actor", executeFor: () => undefined, state: {}, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), pluginId: "fixture", requestRuntimeWake: () => done.resolve() });
  await driver.drainSpawnedJobs(7, "actor");
  await Promise.race([done.promise, new Promise((_, reject) => setTimeout(() => reject(Error("detached effect was not published")), 1000))]);
  expect(publications).toEqual([]);
  expect(pending.get(7)).toEqual([{ tag: "notify" }, { tag: "dispatch-action", val: "fill" }]);
});

test("detached completion cannot publish after its activation retires", async () => {
  const url = new URL("../🟦️.ts", import.meta.url), helpers = loadProductFunctionsSyncV1(url, ["runIsolatedSpawnedJob", "publishBackgroundRevisionV1"], { driveSpawnedJob });
  const done = Promise.withResolvers<void>(), publications: unknown[] = [], pending = new Map<number, unknown[]>();
  let jobs = [{ job: 5n, kind: "fixture", placement: "isolated", input: new Uint8Array() }];
  let revoked = false, wakes = 0;
  const route = { bodyRevision: 0, lifecycle: { activation: { assertActive() { if (revoked) throw Error("retired"); } } }, accept: async () => { revoked = true; done.resolve(); return []; } };
  const ports = { ...helpers, FRAMEWORK_RESERVED_JOB_KIND: "reserved", WGPU_TYPED_OPERATION_SETTLE_LIMIT: 0, WGPU_TYPED_OPERATION_DRAIN_BUDGET: 4, WGPU_TYPED_OPERATION_EFFECT_CAPACITY: 4, WGPU_SPAWNED_JOB_ROUNDS: 2, scanTypedOperationPages, wireTurnStatusTag, createTurnOutcomeBroadcast: () => ({ push() {}, stream: null }), serializeWgpuActorCall: (_id: string, work: () => Promise<unknown>) => work(), yieldWgpuUi: async () => {}, getShardClient: () => ({ startJob: async () => {}, stepJob: async () => ({ status: "done", value: [1] }), cancelJob: async () => {} }), takeSpawnedJobs: () => { const result = jobs; jobs = []; return result; }, forgetSpawnedJobs: () => {}, registerIsolatedJobCancellation: () => () => {}, shellFrameBytes: () => null, admitSpawnedJob: () => false, offerWgpuClipboardEffect: () => false, wgpuHostEffect: (value: unknown) => value, stashLeftoverHostEffects: (id: number, effects: unknown[]) => { pending.set(id, effects); return effects.length; }, pendingTurnEffects: pending, stashOperationPublication: (_id: number, value: unknown) => publications.push(value), drainTypedOperationBatches: async () => ({ polls: 0, stopped: "idle" }), submitTurn: async (_actor: string, submitted: { kind: string }[]) => ({ status: "idle", uiPatches: [], effects: submitted[0]!.kind === "job-completed" ? [{ tag: "dispatch-action", val: "fill" }] : [], deferredEvents: 0 }) };
  const create = factory("../🟦️.ts", "createTurnDrivers", ports), driver = create({ requireUiRoute: () => route, requireActorId: () => "actor", executeFor: () => undefined, state: {}, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), pluginId: "fixture", requestRuntimeWake: () => { wakes++; } });
  await driver.drainSpawnedJobs(7, "actor");
  await Promise.race([done.promise, new Promise((_, reject) => setTimeout(() => reject(Error("detached effect was not published")), 1000))]);
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(publications).toEqual([]);
  expect(pending.get(7) ?? []).toEqual([]);
  expect(wakes).toBe(0);
});

test("detached mixed effects stay together in their original order", async () => {
  const url = new URL("../🟦️.ts", import.meta.url), helpers = loadProductFunctionsSyncV1(url, ["runIsolatedSpawnedJob", "publishBackgroundRevisionV1"], { driveSpawnedJob });
  const done = Promise.withResolvers<void>(), publications: unknown[] = [], pending = new Map<number, unknown[]>();
  let jobs = [{ job: 5n, kind: "fixture", placement: "isolated", input: new Uint8Array() }];
  const route = { bodyRevision: 0, lifecycle: { activation: { assertActive() {} } }, accept: async () => [] };
  const ports = { ...helpers, FRAMEWORK_RESERVED_JOB_KIND: "reserved", WGPU_TYPED_OPERATION_SETTLE_LIMIT: 0, WGPU_TYPED_OPERATION_DRAIN_BUDGET: 4, WGPU_TYPED_OPERATION_EFFECT_CAPACITY: 4, WGPU_SPAWNED_JOB_ROUNDS: 2, scanTypedOperationPages, wireTurnStatusTag, createTurnOutcomeBroadcast: () => ({ push() {}, stream: null }), serializeWgpuActorCall: (_id: string, work: () => Promise<unknown>) => work(), yieldWgpuUi: async () => {}, getShardClient: () => ({ startJob: async () => {}, stepJob: async () => ({ status: "done", value: [1] }), cancelJob: async () => {} }), takeSpawnedJobs: () => { const result = jobs; jobs = []; return result; }, forgetSpawnedJobs: () => {}, registerIsolatedJobCancellation: () => () => {}, shellFrameBytes: () => null, admitSpawnedJob: () => false, offerWgpuClipboardEffect: () => false, wgpuHostEffect: (value: unknown) => value, stashLeftoverHostEffects: (id: number, effects: unknown[]) => { pending.set(id, [...(pending.get(id) ?? []), ...effects]); if (effects.length) done.resolve(); return effects.length; }, pendingTurnEffects: pending, stashOperationPublication: (_id: number, value: unknown) => publications.push(value), drainTypedOperationBatches: async () => ({ polls: 0, stopped: "idle" }), submitTurn: async (_actor: string, submitted: { kind: string }[]) => ({ status: "idle", uiPatches: [], effects: submitted[0]!.kind === "job-completed" ? [{ tag: "notify" }, { tag: "dispatch-action", val: "fill" }] : [], deferredEvents: 0 }) };
  const create = factory("../🟦️.ts", "createTurnDrivers", ports), driver = create({ requireUiRoute: () => route, requireActorId: () => "actor", executeFor: () => undefined, state: {}, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), pluginId: "fixture", requestRuntimeWake: () => done.resolve() });
  await driver.drainSpawnedJobs(7, "actor");
  await Promise.race([done.promise, new Promise((_, reject) => setTimeout(() => reject(Error("detached effect was not published")), 1000))]);
  expect(publications).toEqual([]);
  expect(pending.get(7)).toEqual([{ tag: "notify" }, { tag: "dispatch-action", val: "fill" }]);
});
