import { describe, expect, it, vi } from "vitest";
import { createContinuationScheduler, createUnthrottledTimeoutV1, type ContinuationCancel, type TimerWorkerV1 } from "../../🟦️.ts";
import { continuationCaseFaults, runContinuationCase, runContinuationCaseLive, createVirtualContinuationHost, type ContinuationSuite } from "../⚖️oracle/🟦️.ts";

const { readFileSync } = await import("node:fs");
const { fileURLToPath } = await import("node:url");
const { dirname, join } = await import("node:path");
const suite = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../🧫️fixtures/🔣️.json"), "utf8")) as ContinuationSuite;
const { fairness } = suite;

describe("🪃️ continuation scheduler", () => {
  it("allows a due host deadline to cancel a continuous yield chain", async () => {
    const scheduler = createContinuationScheduler();
    let observed = false;
    const deadline = setTimeout(() => { observed = true; }, fairness.deadlineMs);
    try {
      for (let step = 0; step < fairness.maximumContinuations && !observed; step += 1) await scheduler.yieldContinuation();
      expect(observed).toBe(fairness.expectedDeadlineObserved);
    } finally {
      clearTimeout(deadline);
      scheduler.dispose();
    }
  });

  it("validates deadline fairness against the platform immediate queue", async () => {
    const { setImmediate: immediate } = await import("node:timers/promises");
    let observed = false;
    const deadline = setTimeout(() => { observed = true; }, fairness.deadlineMs);
    try {
      for (let step = 0; step < fairness.maximumContinuations && !observed; step += 1) await immediate();
      expect(observed).toBe(fairness.expectedDeadlineObserved);
    } finally {
      clearTimeout(deadline);
    }
  });

  it.each(suite.cases.map((testCase) => [testCase.name, testCase] as const))("holds the law on a virtual clock: %s", (_name, testCase) => {
    expect(continuationCaseFaults(testCase, runContinuationCase(testCase))).toEqual([]);
  });

  it.each(suite.cases.map((testCase) => [testCase.name, testCase] as const))("holds the same law on the real event loop: %s", async (_name, testCase) => {
    expect(continuationCaseFaults(testCase, await runContinuationCaseLive(testCase), 250)).toEqual([]);
  });

  it("never touches the host timer for a zero-delay request", () => {
    const host = createVirtualContinuationHost();
    const armed: number[] = [];
    const scheduler = createContinuationScheduler({ ...host.ports, setTimer: (run, delayMs) => { armed.push(delayMs); return host.ports.setTimer(run, delayMs); } });
    for (let hop = 0; hop < 64; hop += 1) scheduler.schedule(() => {}, 0);
    host.drain();
    expect(armed).toEqual([]);
  });

  it("keeps exactly ONE host timer armed for many deadlines", () => {
    const host = createVirtualContinuationHost();
    let live = 0;
    const scheduler = createContinuationScheduler({
      ...host.ports,
      setTimer: (run, delayMs) => { live += 1; return host.ports.setTimer(run, delayMs); },
      clearTimer: (handle) => { live -= 1; host.ports.clearTimer(handle); },
    });
    for (const delayMs of [90, 80, 70, 60, 50]) scheduler.schedule(() => {}, delayMs);
    expect(live).toBe(1);
    host.drain();
    expect(scheduler.pending()).toBe(0);
  });

  it("survives a chain that outlives its own cancellation", () => {
    const host = createVirtualContinuationHost();
    const scheduler = createContinuationScheduler(host.ports);
    const ran: number[] = [];
    let hop = 0;
    let cancel: ContinuationCancel = () => {};
    const step = (): void => {
      hop += 1;
      ran.push(hop);
      if (hop === 3) { cancel(); return; }
      cancel = scheduler.schedule(step, 0);
    };
    cancel = scheduler.schedule(step, 0);
    host.drain();
    expect(ran).toEqual([1, 2, 3]);
    expect(scheduler.pending()).toBe(0);
  });

  it("resolves yieldContinuation on an unthrottled macrotask, ahead of a pending deadline", async () => {
    const scheduler = createContinuationScheduler();
    const order: string[] = [];
    scheduler.schedule(() => order.push("deadline"), 200);
    await scheduler.yieldContinuation();
    order.push("yield");
    expect(order).toEqual(["yield"]);
    scheduler.dispose();
  });
});

describe("⏲️ timers that keep their pace in a hidden page", () => {
  const fakeWorker = () => {
    const posted: { id: number; ms: number }[] = [];
    const worker: TimerWorkerV1 = { postMessage: (message) => void posted.push(message), onmessage: null, onerror: null };
    return { worker, posted };
  };

  it("times the delay in the worker, never on the page, and forgets a cancelled call", () => {
    const { worker, posted } = fakeWorker(), ran: string[] = [];
    const pageTimer = vi.spyOn(globalThis, "setTimeout");
    const later = createUnthrottledTimeoutV1(() => worker);
    later(() => ran.push("first"), 32);
    const cancel = later(() => ran.push("second"), 250);
    cancel();
    for (const { id } of posted) worker.onmessage!({ data: id });
    expect([posted.map((message) => message.ms), ran, pageTimer.mock.calls.length]).toEqual([[32, 250], ["first"], 0]);
    pageTimer.mockRestore();
  });

  it("finishes on the page's timers without a worker and after a worker fails", async () => {
    vi.useFakeTimers();
    const { worker } = fakeWorker(), ran: string[] = [];
    const failing = createUnthrottledTimeoutV1(() => worker);
    failing(() => ran.push("failed worker"), 32);
    worker.onerror!(new Error("refused"));
    createUnthrottledTimeoutV1(() => null)(() => ran.push("no worker"), 32);
    createUnthrottledTimeoutV1(() => { throw new Error("blocked"); })(() => ran.push("blocked worker"), 32);
    await vi.advanceTimersByTimeAsync(32);
    expect(ran.sort()).toEqual(["blocked worker", "failed worker", "no worker"]);
    vi.useRealTimers();
  });
});
