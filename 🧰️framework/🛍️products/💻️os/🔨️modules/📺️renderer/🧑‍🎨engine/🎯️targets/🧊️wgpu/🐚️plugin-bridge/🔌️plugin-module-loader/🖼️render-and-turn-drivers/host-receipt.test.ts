import Ajv from "ajv";
import archiveCases from "../../../../../🧱️elements/🌉️ProgramBridge/🧪️tests/📦️frame/🧫️attributed-document-effects.json";
import fixture from "./attributed-document-effect.json";
import { expect, mock, test } from "bun:test";
import { Buffer } from "node:buffer";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES } from "@semio-tech/framework/wire-contracts";
import { encodeHostProgress, decodeHostProgress, encodeHostReceipt, encodeHostReceiptAck } from "../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📨️host-receipt/🟦️.ts";
import { TYPED_OPERATION_LANE_HOST_CANCEL } from "../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
const receipt = { receiver: 7, operation: 9007199254740993n, generation: 3n, sequence: 4, attempt: 1, outcome: "ready" as const };
function page(payload: Uint8Array, lane = TYPED_OPERATION_LANE_HOST_CANCEL) { const h = Buffer.alloc(30); h.writeUInt32LE(7, 0); h.writeBigUInt64LE(44n, 4); h.writeBigUInt64LE(5n, 12); h[24] = 1; h[25] = lane; h.writeUInt32LE(payload.length, 26); return { tag: "send-message", val: { target: { tag: "shell", val: "7" }, payload: Array.from(Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"), h, payload])) } }; }
const sent: unknown[][] = [];
let matched = false, effectMode = false, twoEffects = false, progressMode = false, naturalMode = false;
let progressGate = Promise.withResolvers<void>();
const packBytes = Uint8Array.of(1, 2), sprBytes = Uint8Array.of(3, 4);
mock.module("../../🧵️shard-and-actor-calls/🟦️.ts", () => ({ serializeWgpuActorCall: async (_: string, run: () => Promise<unknown>) => run(), submitTurn: async (_: string, events: unknown[]) => { sent.push(events); if (progressMode) { if (sent.length === 1) await progressGate.promise; return { effects: [], uiPatches: [], nextWake: null, status: "idle" }; } return { effects: naturalMode ? (sent.length % 2 ? [page(Uint8Array.of(1), 1)] : []) : effectMode ? [{ tag: "load-operation-document", val: { origin: receipt, docPack: packBytes, spr: sprBytes } }, ...(twoEffects ? [{ tag: "load-operation-document", val: { origin: { ...receipt, sequence: 5 }, docPack: [3], spr: [4] } }] : [])] : sent.length % 2 ? [page(encodeHostReceiptAck({ ...receipt, sequence: matched ? 4 : 5 }))] : [], uiPatches: [], nextWake: null, status: "idle" }; }, getShardClient: () => ({}) }));
test("WGPU receipt sender only settles after exact page acknowledgement", async () => {
  const { createTurnDrivers } = await import("./🟦️.ts");
  let live = true;
  const activation = { assertActive: () => { if (!live) throw new Error("retired"); } };
  const route = { lifecycle: { activation }, accept: async () => [], bodyRevision: 0 };
  const drivers = createTurnDrivers({ requireUiRoute: () => route, executeFor: () => async (f: () => Promise<unknown>) => f(), state: { disposing: false }, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), requireActorId: () => "actor", pluginId: "p" } as never);
  drivers.adoptHostDocumentEffect(7, receipt.operation, receipt.generation, receipt.sequence, receipt.attempt);
  expect(await drivers.acknowledgeHostDocumentOutcome(7, encodeHostReceipt(receipt))).toBe(false); expect(sent).toHaveLength(1);
  sent.length = 0; matched = true;
  expect(await drivers.acknowledgeHostDocumentOutcome(7, encodeHostReceipt(receipt))).toBe(true); expect(sent.length).toBeGreaterThanOrEqual(2);
  live = false; await expect(drivers.acknowledgeHostDocumentOutcome(7, encodeHostReceipt(receipt))).rejects.toThrow("retired");
});

test("continuation effects drain exactly once for their live activation", async () => {
  const { createTurnDrivers } = await import("./🟦️.ts");
  let live = true, wakes = 0;
  const activation = { assertActive: () => { if (!live) throw new Error("retired"); } };
  const route = { lifecycle: { activation }, accept: async () => [], bodyRevision: 0 };
  const drivers = createTurnDrivers({ requireUiRoute: () => route, executeFor: () => async (f: () => Promise<unknown>) => f(), state: { disposing: false }, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), requireActorId: () => "actor", pluginId: "p", requestRuntimeWake: () => { wakes += 1; } } as never);
  effectMode = true;
  try {
    await drivers.drainTypedOperations(7);
    expect(wakes).toBe(1);
    const effect = drivers.takeAttributedDocumentEffect(7)!;
    expect(effect.pack).toBe(packBytes); expect(effect.spr).toBe(sprBytes);
    expect(effect.origin).toEqual(fixture.origin);
    expect(new Ajv().validate(fixture.schema, effect.origin)).toBe(true);
    expect(drivers.takeAttributedDocumentEffect(7)).toBeNull();
    await drivers.drainTypedOperations(7);
    expect(drivers.takeAttributedDocumentEffect(7)).toBeNull();
  } finally { effectMode = false; live = false; drivers.retireHostDocumentEffects(7); }
});

test("effect drains yield one archive and reawaken remaining work", async () => {
  const { createTurnDrivers } = await import("./🟦️.ts"); let wakes = 0;
  const activation = { assertActive() {} }, route = { lifecycle: { activation }, accept: async () => [], bodyRevision: 0 };
  const drivers = createTurnDrivers({ requireUiRoute: () => route, executeFor: () => async (f: () => Promise<unknown>) => f(), state: { disposing: false }, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), requireActorId: () => "actor", pluginId: "p", requestRuntimeWake: () => { wakes += 1; } } as never);
  effectMode = true; twoEffects = true;
  try { await drivers.drainTypedOperations(7); const before = wakes; expect(drivers.takeAttributedDocumentEffect(7)).not.toBeNull(); expect(wakes).toBe(before + 1); expect(drivers.takeAttributedDocumentEffect(7)).not.toBeNull(); expect(drivers.takeAttributedDocumentEffect(7)).toBeNull(); }
  finally { effectMode = false; twoEffects = false; drivers.retireHostDocumentEffects(7); }
});

test("host progress coalesces while the actor is busy", async () => {
  const { createTurnDrivers } = await import("./🟦️.ts"), activation = { assertActive() {} }, route = { lifecycle: { activation }, accept: async () => [], bodyRevision: 0 };
  const drivers = createTurnDrivers({ requireUiRoute: () => route, executeFor: () => async (f: () => Promise<unknown>) => f(), state: { disposing: false }, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), requireActorId: () => "actor", pluginId: "p" } as never);
  drivers.adoptHostDocumentEffect(7, receipt.operation, receipt.generation, receipt.sequence, receipt.attempt);
  sent.length = 0; progressGate = Promise.withResolvers<void>(); progressMode = true;
  try {
    drivers.notifyHostDocumentProgress(7, encodeHostProgress(receipt, 1n));
    drivers.notifyHostDocumentProgress(7, encodeHostProgress(receipt, 2n));
    drivers.notifyHostDocumentProgress(7, encodeHostProgress(receipt, 3n));
    expect(sent).toHaveLength(1); progressGate.resolve();
    for (let i = 0; i < 20 && sent.length < 2; i++) await new Promise(resolve => setTimeout(resolve, 1));
    expect(sent).toHaveLength(2);
    const values = sent.map(events => decodeHostProgress(Uint8Array.from((events[0] as { payload: { payload: number[] } }).payload.payload))?.completed);
    expect(values).toEqual([1n, 3n]);
  } finally { progressMode = false; drivers.retireHostDocumentEffects(7); }
});

test("typed document ingress rejects a raw extent above the shared limit before conversion", async () => {
  const { wgpuAttributedDocumentEffectV1 } = await import("./attributed-document-effect.ts");
  const oversized = { tag: "load-operation-document", val: { origin: receipt, docPack: new Uint8Array(DOCUMENT_ARCHIVE_MAXIMUM_BYTES + 1), spr: [] } };
  expect(() => wgpuAttributedDocumentEffectV1(oversized, 7)).toThrow("wgpu-document-effect.capacity");
});

test("combined byte extent accepts the exact bound without copying", async () => {
  const { wgpuAttributedDocumentEffectV1 } = await import("./attributed-document-effect.ts");
  const pack = new Uint8Array(DOCUMENT_ARCHIVE_MAXIMUM_BYTES - 1), spr = Uint8Array.of(9);
  const raw = { tag: "load-operation-document", val: { origin: receipt, docPack: pack, spr } };
  const effect = wgpuAttributedDocumentEffectV1(raw, 7);
  expect(effect.pack).toBe(pack); expect(effect.spr).toBe(spr);
  expect(() => wgpuAttributedDocumentEffectV1({ ...raw, val: { ...raw.val, spr: Uint8Array.of(9, 10) } }, 7)).toThrow("wgpu-document-effect.capacity");
});

test("a retired activation cannot drain its queued binary effect", async () => {
  const { createTurnDrivers } = await import("./🟦️.ts"); let live = true;
  const activation = { assertActive: () => { if (!live) throw new Error("retired"); } }, route = { lifecycle: { activation }, accept: async () => [], bodyRevision: 0 };
  const drivers = createTurnDrivers({ requireUiRoute: () => route, executeFor: () => async (f: () => Promise<unknown>) => f(), state: { disposing: false }, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), requireActorId: () => "actor", pluginId: "p" } as never);
  effectMode = true;
  try { await drivers.drainTypedOperations(7); live = false; expect(() => drivers.takeAttributedDocumentEffect(7)).toThrow("retired"); drivers.retireHostDocumentEffects(7); expect(drivers.takeAttributedDocumentEffect(7)).toBeNull(); }
  finally { effectMode = false; drivers.retireHostDocumentEffects(7); }
});

test("binary document ingress follows the shared language-neutral origin and extent cases", async () => {
  const { wgpuAttributedDocumentEffectV1 } = await import("./attributed-document-effect.ts");
  for (const { instance, origin, packBytes, sprBytes, accepted } of archiveCases.cases) {
    const load = () => wgpuAttributedDocumentEffectV1({ tag: "load-operation-document", val: { origin, docPack: new Uint8Array(packBytes), spr: new Uint8Array(sprBytes) } }, instance);
    if (accepted) expect(load().origin).toEqual(origin);
    else expect(load).toThrow();
  }
});

test("natural lane observes and settles typed acknowledgement before release", async () => {
  const { createTurnDrivers } = await import("./🟦️.ts");
  const activation = { assertActive() {} };
  let accepts = 0;
  const route = { lifecycle: { activation }, accept: async () => { accepts++; return []; }, bodyRevision: 0 };
  const drivers = createTurnDrivers({ requireUiRoute: () => route, executeFor: () => async (f: () => Promise<unknown>) => f(), state: { disposing: false, eventSeq: 0 }, closingInstances: new Set(), actorIdByInstance: new Map([[7, "actor"]]), requireActorId: () => "actor", pluginId: "p" } as never);
  sent.length = 0; matched = true; effectMode = false; progressMode = false; naturalMode = true;
  await drivers.naturalLanes.hold(7, async lane => {
    const answer = await lane.turn([{ kind: "wake", payload: null }], undefined);
    expect(answer.acknowledgements.length).toBeGreaterThan(0);
    await lane.settle([...answer.observed], answer.acknowledgements);
  });
  expect(sent.length).toBeGreaterThanOrEqual(2);
  expect(accepts).toBeGreaterThanOrEqual(2);
  await drivers.naturalLanes.retire(7);
  naturalMode = false;
});
