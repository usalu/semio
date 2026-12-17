/** 🏁️ Laws of the operation settle unit: a registered waiter survives a completion flood that evicts a parked completion, an abort leaves nothing behind, and the watchdog still bounds a lost completion. */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json" with { type: "json" };
import { createOperationSettleV1, createOperationTickLanesV1 } from "../../🧱️elements/🏛️ShellHost/🏁️operation-settle/🟦️.ts";

type Completion = { readonly instanceId: number; readonly operation: bigint };
const completion = (operation: string): Completion => ({ instanceId: 1, operation: BigInt(operation) });
const unit = () => createOperationSettleV1<Completion>({ ringSlots: fixture.ringSlots, waiterSlots: fixture.waiterSlots, watchdogMs: 40 });

test("the fixture agrees with an independent JSON Schema validator", () => {
  const validate = new Ajv().compile({ type: "object", required: ["ringSlots", "waiterSlots", "flood", "awaited"], properties: { ringSlots: { type: "integer", minimum: 1 }, waiterSlots: { type: "integer", minimum: 1 }, flood: { type: "array", minItems: 5, items: { type: "object", required: ["operation"], properties: { operation: { type: "string", pattern: "^[0-9]+$" } } } }, awaited: { type: "string" } } });
  expect(validate(fixture)).toBe(true);
});

describe("completion flood", () => {
  test("a completion parked before its waiter registers is lost once newer completions overflow the ring", async () => {
    const settle = unit();
    for (const row of fixture.flood) settle.settle(completion(row.operation));
    expect(settle.parked()).toBe(fixture.ringSlots);
    expect(await settle.wait(1, BigInt(fixture.awaited))).toBeNull();
  }, 1000);
  test("a waiter registered before the flood still receives its completion", async () => {
    const settle = unit();
    const waiting = settle.wait(1, BigInt(fixture.awaited));
    for (const row of fixture.flood) settle.settle(completion(row.operation));
    expect(await waiting).toEqual(completion(fixture.awaited));
    expect(settle.waiting()).toBe(0);
  }, 1000);
});

describe("waiter lifecycle", () => {
  test("an aborted wait resolves null and frees its slot and timer", async () => {
    const settle = unit();
    const abort = new AbortController();
    const waiting = settle.wait(1, 9n, abort.signal);
    expect(settle.waiting()).toBe(1);
    abort.abort();
    expect(await waiting).toBeNull();
    expect(settle.waiting()).toBe(0);
    settle.settle(completion("9"));
    expect(settle.parked()).toBe(1);
  });
  test("a wait on an already aborted signal never registers", async () => {
    const settle = unit();
    const abort = new AbortController();
    abort.abort();
    expect(await settle.wait(1, 9n, abort.signal)).toBeNull();
    expect(settle.waiting()).toBe(0);
  });
  test("a lost completion is bounded by the watchdog", async () => {
    const settle = unit();
    expect(await settle.wait(1, 77n)).toBeNull();
    expect(settle.waiting()).toBe(0);
  });
  test("waiters past the slot ceiling resolve at once", async () => {
    const settle = unit();
    settle.wait(1, 1n);
    settle.wait(1, 2n);
    expect(await settle.wait(1, 3n)).toBeNull();
    settle.settle(completion("1"));
    settle.settle(completion("2"));
    expect(settle.waiting()).toBe(0);
  });
  test("an operation without an id settles at once", async () => {
    expect(await unit().wait(1, undefined)).toBeNull();
  });
});

describe("tick lanes", () => {
  test("beginning a tick aborts the previous tick of the same key and names its successor", () => {
    const lanes = createOperationTickLanesV1();
    const first = lanes.begin("a", 1);
    const second = lanes.begin("a", 2);
    const other = lanes.begin("b", 3);
    expect(first.signal.aborted).toBe(true);
    expect(first.supersededBy()).toBe(2);
    expect(second.signal.aborted).toBe(false);
    expect(other.signal.aborted).toBe(false);
    first.end();
    expect(lanes.size()).toBe(2);
    second.end();
    other.end();
    expect(lanes.size()).toBe(0);
  });
});
