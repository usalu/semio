/** 🏁️ Laws of the operation settle unit: a registered waiter survives a completion flood that evicts a parked completion, an abort
 * leaves nothing behind, waiters past the ceiling resolve at once, and the watchdog still bounds a lost completion. */
import { describe, expect, jest, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json" with { type: "json" };
import { createOperationSettleV1, OPERATION_SETTLE_RING_SLOTS, OPERATION_SETTLE_WAITER_SLOTS, OPERATION_SETTLE_WATCHDOG_MS } from "../../🧱️elements/🏛️ShellHost/🏁️operation-settle/🟦️.ts";

const completion = (operation: string | number) => ({ instanceId: 1, operation: BigInt(operation), revision: 0n, uiScope: undefined, historyPatch: undefined, requestedEffects: [], terminalOutput: undefined });
const unit = () => {
  const settle = createOperationSettleV1(), handle = {} as never;
  return {
    settle: (operation: string | number) => settle.settle(handle, completion(operation)),
    wait: (operation: string | number | undefined, signal?: AbortSignal) => settle.wait(handle, 1, operation === undefined ? undefined : BigInt(operation), signal),
  };
};
const flood = Array.from({ length: OPERATION_SETTLE_RING_SLOTS + fixture.floodOverRing }, (_, index) => index + 1);

test("the fixture agrees with an independent JSON Schema validator", () => {
  const validate = new Ajv().compile({ type: "object", required: ["floodOverRing", "awaited"], properties: { floodOverRing: { type: "integer", minimum: 1 }, awaited: { type: "string" } }, additionalProperties: false });
  expect(validate(fixture)).toBe(true);
});

describe("completion flood", () => {
  test("a completion parked before its waiter registers is lost once newer completions overflow the ring", async () => {
    const settle = unit(), abort = new AbortController();
    for (const operation of flood) settle.settle(operation);
    const waiting = settle.wait(fixture.awaited, abort.signal);
    abort.abort();
    expect(await waiting).toBeNull();
    expect((await settle.wait(flood.at(-1)))?.operation).toBe(BigInt(flood.at(-1)!));
  });
  test("a waiter registered before the flood still receives its completion", async () => {
    const settle = unit(), waiting = settle.wait(fixture.awaited);
    for (const operation of flood) settle.settle(operation);
    expect(await waiting).toEqual(completion(fixture.awaited));
  });
});

describe("waiter lifecycle", () => {
  test("an aborted wait resolves null and the completion stays for a later waiter", async () => {
    const settle = unit(), abort = new AbortController(), waiting = settle.wait(9, abort.signal);
    abort.abort();
    expect(await waiting).toBeNull();
    settle.settle(9);
    expect(await settle.wait(9)).toEqual(completion(9));
  });
  test("a wait on an already aborted signal never registers", async () => {
    const settle = unit(), abort = new AbortController();
    abort.abort();
    expect(await settle.wait(9, abort.signal)).toBeNull();
  });
  test("a lost completion is bounded by the watchdog", async () => {
    jest.useFakeTimers();
    try {
      const waiting = unit().wait(77);
      jest.advanceTimersByTime(OPERATION_SETTLE_WATCHDOG_MS);
      expect(await waiting).toBeNull();
    } finally {
      jest.useRealTimers();
    }
  });
  test("waiters past the slot ceiling resolve at once", async () => {
    const settle = unit(), abort = new AbortController();
    const held = Array.from({ length: OPERATION_SETTLE_WAITER_SLOTS }, (_, index) => settle.wait(index + 1, abort.signal));
    expect(await settle.wait(OPERATION_SETTLE_WAITER_SLOTS + 1)).toBeNull();
    abort.abort();
    expect((await Promise.all(held)).every((value) => value === null)).toBe(true);
  });
  test("an operation without an id settles at once", async () => {
    expect(await unit().wait(undefined)).toBeNull();
  });
});
