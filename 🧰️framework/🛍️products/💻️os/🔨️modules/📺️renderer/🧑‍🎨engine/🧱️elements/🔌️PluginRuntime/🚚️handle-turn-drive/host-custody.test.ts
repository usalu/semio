import { Buffer } from "node:buffer";
import { describe, expect, test } from "bun:test";
import { encodeHostCancel, encodeHostReceipt, encodeHostReceiptAck } from "../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📨️host-receipt/🟦️.ts";
import { createSpawnedJobDriver, createTurnPump } from "./🟦️.ts";
import { hostCancellationAdmissions } from "../📬️typed-result/🟦️.ts";
import { TYPED_OPERATION_LANE_HOST_CANCEL } from "@semio-tech/framework/actor/wire-turn";
import fixture from "./host-receipt-cases.json";

const token = { ...fixture.receipt, operation: BigInt(fixture.receipt.operation), generation: BigInt(fixture.receipt.generation) };

describe("activation-owned document effects", () => {
  test("retains cancellation before effect publication and delivers the effect once", () => {
    let live = true, captures = 0;
    const delivered: unknown[] = [];
    const activation = { assertActive: () => { if (!live) throw new Error("retired"); } };
    const scope = { pluginId: "p", shardClient: { captureActorActivation: () => { captures++; return activation; } }, state: { disposing: false }, closingInstances: new Set(), actorIdByInstance: new Map([[token.receiver, "actor"]]), documentBindings: new Map(), turnOutcomes: { push() {} }, unsolicitedHostEffects: { publish: (_: number, effects: unknown[]) => delivered.push(...effects) } };
    const driver = createSpawnedJobDriver(scope as never, { requireActorId: () => "actor", submitTurn: () => {} } as never, {} as never, { drainTypedOperations: async () => {} });
    const retire = driver.registerHostCancellation(token.receiver, "actor");
    expect(captures).toBe(0);
    const cancel = hostCancellationAdmissions.get(token.receiver)!;
    expect(cancel(encodeHostCancel({ ...token, receiver: token.receiver + 1 }))).toBe(false);
    expect(captures).toBe(0);
    expect(cancel(encodeHostCancel({ ...token, sequence: token.sequence + 1 }))).toBe(true);
    expect(captures).toBe(1);
    expect(cancel(encodeHostCancel(token))).toBe(true);
    const effect = { tag: "load-operation-document", val: { origin: token, docPack: [1], spr: [2] } };
    expect(driver.routeHostEffects(token.receiver, [effect], undefined)).toEqual([]);
    expect(driver.routeHostEffects(token.receiver, [effect], undefined)).toEqual([]);
    expect(delivered).toHaveLength(1);
    expect(captures).toBe(1);
    expect(driver.hostDocumentCancellationSignal(token.receiver, token.operation, token.generation, token.sequence, token.attempt).aborted).toBe(true);
    live = false;
    expect(() => driver.hostDocumentCancellationSignal(token.receiver, token.operation, token.generation, token.sequence, token.attempt)).toThrow();
    retire();
    expect(hostCancellationAdmissions.has(token.receiver)).toBe(false);
  });
});

function receiptPage(payload: Uint8Array) {
  const header = Buffer.alloc(30);
  header.writeUInt32LE(token.receiver, 0); header.writeBigUInt64LE(44n, 4); header.writeBigUInt64LE(5n, 12);
  header.writeUInt32LE(0, 20); header[24] = 1; header[25] = TYPED_OPERATION_LANE_HOST_CANCEL; header.writeUInt32LE(payload.length, 26);
  return { tag: "send-message", val: { target: { tag: "shell", val: String(token.receiver) }, payload: Array.from(Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"), header, payload])) } };
}

test("outcome remains owned until its exact page is acknowledged", async () => {
  const receipt = { ...token, outcome: "ready" as const }, sent: unknown[][] = [], forwarded: unknown[] = [];
  let matched = false, live = true;
  const activation = { assertActive: () => { if (!live) throw new Error("retired"); } };
  const scope = { pluginId: "p", shardClient: { captureActorActivation: () => activation }, state: { disposing: false }, closingInstances: new Set(), actorIdByInstance: new Map([[token.receiver, "actor-receipt-test"]]), documentBindings: new Map(), turnOutcomes: { push() {} }, unsolicitedHostEffects: { publish: (_:number,effects:unknown[])=>forwarded.push(...effects) } };
  const submitTurn = async (_actor: string, events: unknown[]) => { sent.push(events); return { effects: sent.length % 2 === 0 ? [] : [receiptPage(encodeHostReceiptAck({ ...receipt, sequence: matched ? receipt.sequence : receipt.sequence + 1 })),{tag:"load-operation-document",val:{origin:{...token,sequence:token.sequence+2},docPack:[1],spr:[2]}}], uiPatches: [], nextWake: null, status: "idle" }; };
  const instances = { requireActorId: () => "actor-receipt-test", submitTurn };
  const ui = { acceptUiPatches: async () => ({ acknowledgements: [], turns: [] }) };
  const jobs = createSpawnedJobDriver(scope as never, instances as never, ui as never, { drainTypedOperations: async () => {} });
  const pump = createTurnPump(scope as never, instances as never, ui as never, jobs);
  jobs.adoptHostDocumentEffect(token.receiver, token.operation, token.generation, token.sequence, token.attempt);
  expect(await pump.acknowledgeHostDocumentOutcome(token.receiver, encodeHostReceipt(receipt))).toBe(false);
  expect(sent).toHaveLength(1);
  expect(forwarded).toHaveLength(1);
  matched = true;
  sent.length = 0;
  expect(await pump.acknowledgeHostDocumentOutcome(token.receiver, encodeHostReceipt(receipt))).toBe(true);
  expect(sent).toHaveLength(2);
  expect(forwarded).toHaveLength(1);
  expect(await pump.acknowledgeHostDocumentOutcome(token.receiver, encodeHostReceipt(receipt))).toBe(true);
  expect(sent).toHaveLength(2);
  live = false;
  await expect(pump.acknowledgeHostDocumentOutcome(token.receiver, encodeHostReceipt(receipt))).rejects.toThrow("retired");
});
