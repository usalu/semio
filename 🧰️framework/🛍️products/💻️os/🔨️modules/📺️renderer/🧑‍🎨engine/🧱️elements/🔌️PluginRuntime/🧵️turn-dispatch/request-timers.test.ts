import { expect, test } from "bun:test";
import { createRequestActorTimerOwner } from "./request-timers.ts";
import { deliverActorTimerTurn } from "./actor-timers.ts";
import ingressCases from "./🧫️command-ingress.json";
import refreshPollCase from "./🧫️refresh-poll.json";

const tick = () => new Promise(resolve => setTimeout(resolve, 5));
const arm = (actor: string, id: bigint) => deliverActorTimerTurn(actor, { effects: [{ tag: "set-timer", val: { id, afterMs: 0, repeat: false } }] } as never);

test("request actor owns due timers until its current drive accepts them", async () => {
  const delivered: bigint[] = [];
  const owner = createRequestActorTimerOwner("request-timer-test", () => true, async run => run(), async id => { delivered.push(id); return { effects: [] }; });
  owner.enter();
  arm("request-timer-test", 18446744073709551615n);
  await tick();
  expect(delivered).toEqual([]);
  const timer = await owner.next();
  expect(timer?.id).toBe(18446744073709551615n);
  timer?.complete();
  owner.leave();
  arm("request-timer-test", 7n);
  await tick();
  expect(delivered).toEqual([7n]);
  owner.dispose();
});

test("retirement wakes a request waiting for its timer", async () => {
  const owner = createRequestActorTimerOwner("request-timer-retired", () => true, async run => run(), async () => ({ effects: [] }));
  owner.enter();
  const waiting = owner.next();
  owner.dispose();
  expect(await waiting).toBeUndefined();
});

test("a cancelled wait preserves its later timer for idle delivery", async () => {
  const delivered: bigint[] = [];
  const owner = createRequestActorTimerOwner("request-timer-cancel", () => true, async run => run(), async id => { delivered.push(id); return { effects: [] }; });
  owner.enter();
  const abort = new AbortController();
  const waiting = owner.next(abort.signal);
  abort.abort();
  expect(await waiting).toBeUndefined();
  owner.leave();
  arm("request-timer-cancel", 42n);
  await tick();
  expect(delivered).toEqual([42n]);
  owner.dispose();
});

test("unowned idle effects fault the actor timer owner", async () => {
  const owner = createRequestActorTimerOwner("request-timer-fault", () => true, async run => run(), async () => ({ effects: [{ tag: "send-message" }] }));
  arm("request-timer-fault", 1n);
  await tick();
  expect(() => owner.enter()).toThrow("actor-timer.unowned-effects");
  owner.dispose();
});

test("late response to a retired request leaves the actor usable", async () => {
  const owner = createRequestActorTimerOwner("request-timer-late", () => true, async run => run(), async () => ({ effects: [{ tag: "respond", val: { req: 2n, outcome: { tag: "ok", val: new Uint8Array([9]) } } }] }));
  owner.enter();
  owner.retire(2n);
  owner.leave();
  arm("request-timer-late", 3n);
  await tick();
  expect(() => owner.enter()).not.toThrow();
  owner.leave();
  owner.dispose();
});

test("an unowned future response faults the actor", async () => {
  const owner = createRequestActorTimerOwner("request-timer-future", () => true, async run => run(), async () => ({ effects: [{ tag: "respond", val: { req: 4n, outcome: { tag: "ok", val: new Uint8Array() } } }] }));
  owner.retire(2n);
  arm("request-timer-future", 3n);
  await tick();
  expect(() => owner.enter()).toThrow("actor-timer.unowned-effects");
  owner.dispose();
});

test("a failing beside-ingress operation settles its own caller and releases the lane", async () => {
  const { runBesideCommandIngressV1, serializeCommandIngressForActor } = await import("./🟦️.ts");
  const wake = () => {};
  for (const row of ingressCases) {
    const actor = "test-command-ingress-" + row.refusal;
    const ready = Promise.withResolvers<void>();
    const release = Promise.withResolvers<void>();
    const fault = new Error("beside-ingress refusal");
    const holder = serializeCommandIngressForActor(actor, async () => {
      ready.resolve();
      await release.promise;
      return "holder";
    }).then(value => value, (error: Error) => error.message);
    await ready.promise;
    const refused = runBesideCommandIngressV1(actor, () => {
      if (row.refusal === "throw") throw fault;
      return Promise.reject(fault);
    }, wake);
    const recovery = runBesideCommandIngressV1(actor, async () => "recovered", wake);
    expect(refused).not.toBeNull();
    expect(recovery).not.toBeNull();
    const refusal = refused!.then(() => null, (error: unknown) => error);
    release.resolve();
    expect(await holder).toBe("holder");
    expect(await refusal).toBe(fault);
    expect(await recovery).toBe("recovered");
    expect(runBesideCommandIngressV1(actor, async () => "idle", wake)).toBeNull();
  }
});

test("beside-ingress cancellation interrupts its actor's quiet wait before the next continuation", async () => {
  const { drainIngressBoundaryRunsV1, runBesideCommandIngressV1, serializeCommandIngressForActor, waitForCommandIngressContinuationV1, wakeCommandIngressContinuationV1 } = await import("./🟦️.ts");
  const actor = "quiet-ingress-wake";
  const ready = Promise.withResolvers<void>();
  const order: string[] = [];
  const holder = serializeCommandIngressForActor(actor, async () => {
    const quiet = waitForCommandIngressContinuationV1(actor, 5000);
    ready.resolve();
    await quiet;
    await drainIngressBoundaryRunsV1(actor);
    order.push("continuation");
  });
  await ready.promise;
  try {
    wakeCommandIngressContinuationV1("another-actor");
    await tick();
    expect(order).toEqual([]);
    const cancellation = runBesideCommandIngressV1(actor, async () => { order.push("cancel"); }, () => wakeCommandIngressContinuationV1(actor));
    await tick();
    expect(cancellation).not.toBeNull();
    expect(order).toEqual(["cancel", "continuation"]);
    await cancellation;
  } finally {
    wakeCommandIngressContinuationV1(actor);
    await holder;
  }
});


test("a queued operation poll runs before a requeued refresh while user input retains priority", async () => {
  const { serializeCommandIngressForActor } = await import("./🟦️.ts");
  const actor = "refresh-poll-fairness";
  const order: string[] = [];
  const ready = Promise.withResolvers<void>();
  const release = Promise.withResolvers<void>();
  const first = serializeCommandIngressForActor(actor, async () => { order.push("refresh-1"); ready.resolve(); await release.promise; }, "UserVisible");
  await ready.promise;
  const poll = serializeCommandIngressForActor(actor, async () => { order.push("poll"); }, "UserVisible");
  const refresh = serializeCommandIngressForActor(actor, async () => { order.push("refresh-2"); }, "UserVisible");
  const input = serializeCommandIngressForActor(actor, async () => { order.push("input"); });
  release.resolve();
  await Promise.all([first, poll, refresh, input]);
  expect(order).toEqual(refreshPollCase.expected);
});


test("refresh poll fixture agrees with a stable priority reference", async () => {
  const { default: sortBy } = await import("lodash/sortBy");
  expect(["refresh-1", ...sortBy(refreshPollCase.queued, "priority").map(row => row.name)]).toEqual(refreshPollCase.expected);
});
