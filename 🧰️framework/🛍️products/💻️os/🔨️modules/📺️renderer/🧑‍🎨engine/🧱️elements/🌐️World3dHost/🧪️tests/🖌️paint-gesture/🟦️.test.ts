import { expect, jest, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { WORLD_PAINT_IDLE, worldPaintStep, type WorldPaintEvent } from "../../🧮️gumball-math/🟦️.ts";

for (const { name, steps, idle } of fixture) {
  test(name, () => {
    let gesture = WORLD_PAINT_IDLE;
    for (const [index, [event, dispatched]] of steps.entries()) {
      const next = worldPaintStep(gesture, event as unknown as WorldPaintEvent);
      expect(next.dispatch, `step ${index}`).toEqual(dispatched as never);
      gesture = next.gesture;
    }
    expect(gesture).toEqual({ ...WORLD_PAINT_IDLE, clickConsumed: !idle });
  });
}


test("holds history until queued paint and release settle", async () => {
  const { createInputBarrierV1 } = await import("../../../🚦️input-order/🟦️.ts");
  const { createWorldPaintLaneV1 } = await import("../../🖌️paint-lane/🟦️.ts");
  const barrier = createInputBarrierV1();
  const calls: Record<string, unknown>[] = [];
  const pending: (() => void)[] = [];
  const step = createWorldPaintLaneV1(args => {
    calls.push(args);
    return new Promise<void>(resolve => pending.push(resolve));
  }, barrier);
  step({ kind: "dab", origin: "press", objectId: "box", u: 0.2, v: 0.3 });
  await Promise.resolve();
  step({ kind: "dab", origin: "drag", objectId: "box", u: 0.4, v: 0.5 });
  step({ kind: "release" });
  expect(barrier.busy()).toBe(true);
  expect(barrier.pending()).toBe(false);
  pending.shift()!();
  for (let turn = 0; turn < 4; turn++) await Promise.resolve();
  expect(calls.map(call => call.phase)).toEqual(["stream", "stream"]);
  expect(barrier.busy()).toBe(true);
  pending.shift()!();
  for (let turn = 0; turn < 4; turn++) await Promise.resolve();
  expect(calls.map(call => call.phase)).toEqual(["stream", "stream", "commit"]);
  expect(barrier.busy()).toBe(true);
  pending.shift()!();
  for (let turn = 0; turn < 4; turn++) await Promise.resolve();
  expect(barrier.busy()).toBe(false);
});


test("an active stroke does not hold controls and cancellation aborts it", async () => {
  const { createInputBarrierV1 } = await import("../../../🚦️input-order/🟦️.ts");
  const { createWorldPaintLaneV1 } = await import("../../🖌️paint-lane/🟦️.ts");
  const barrier = createInputBarrierV1();
  const calls: Record<string, unknown>[] = [];
  let finish!: () => void;
  const step = createWorldPaintLaneV1(args => {
    calls.push(args);
    return calls.length === 1 ? new Promise<void>(resolve => { finish = resolve; }) : Promise.resolve();
  }, barrier);
  step({ kind: "dab", origin: "press", objectId: "box", u: 0.2, v: 0.3 });
  await Promise.resolve();
  expect(barrier.busy()).toBe(false);
  step({ kind: "cancel", reason: "blur" });
  expect(barrier.busy()).toBe(false);
  finish();
  for (let turn = 0; turn < 4; turn++) await Promise.resolve();
  expect(calls.map(call => call.phase)).toEqual(["stream", "abort"]);
  expect(calls[1]!.reason).toBe("blur");
});


test("a released gesture uses the routing timeout without blocking the viewport", async () => {
  jest.useFakeTimers();
  try {
    const { createInputBarrierV1 } = await import("../../../🚦️input-order/🟦️.ts");
    const barrier = createInputBarrierV1(3_000, 30_000);
    let finish!: () => void;
    barrier.track("gestureCommit", "gesture", new Promise<void>(resolve => { finish = resolve; }));
    jest.advanceTimersByTime(3_001);
    expect(barrier.busy()).toBe(true);
    expect(barrier.pending()).toBe(false);
    finish();
    await Promise.resolve();
    expect(barrier.busy()).toBe(false);
  } finally {
    jest.useRealTimers();
  }
});

test("paint release holds its shell root without blocking another shell", async () => {
  const { inputBarrierForRootV1 } = await import("../../../🚦️input-order/🟦️.ts");
  const { createWorldPaintLaneV1 } = await import("../../🖌️paint-lane/🟦️.ts");
  const shell = {};
  const otherShell = {};
  const barrier = inputBarrierForRootV1(shell);
  let finish!: () => void;
  const step = createWorldPaintLaneV1(() => new Promise<void>(resolve => { finish = resolve; }), barrier);
  step({ kind: "dab", origin: "press", objectId: "box", u: 0.2, v: 0.3 });
  await Promise.resolve();
  step({ kind: "release" });
  expect(inputBarrierForRootV1(shell).busy()).toBe(true);
  expect(inputBarrierForRootV1(otherShell).busy()).toBe(false);
  finish();
  for (let turn = 0; turn < 4; turn++) await Promise.resolve();
  expect(inputBarrierForRootV1(shell).busy()).toBe(true);
  finish();
  for (let turn = 0; turn < 4; turn++) await Promise.resolve();
  expect(inputBarrierForRootV1(shell).busy()).toBe(false);
});
