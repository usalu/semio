import { expect, test } from "bun:test";
import fixture from "./🧫️open-cancel.json" with { type: "json" };
import { adaptPluginHandle } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts";
import { createOpeningTimerQueue, continueOpeningWithTimers } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/⏱️timers/🟦️.ts";

test("pre-aborted open never creates an actor and an in-flight return retires it", async () => {
  const calls: string[] = [], controller = new AbortController(), reason = new Error("cancelled");
  let release!: () => void, entered!: () => void, received: AbortSignal | undefined;
  const gate = new Promise<void>(resolve => { release = resolve; }), started = new Promise<void>(resolve => { entered = resolve; });
  const kernel = { manifest: {}, outcomes: { async *[Symbol.asyncIterator]() {} }, createApp: async (app: string, actor: string, signal: AbortSignal) => { calls.push(`create:${app}:${actor}`); received = signal; entered(); await gate; return 7; }, destroyApp: async (id: number) => { calls.push(`destroy:${id}`); } };
  const handle = await adaptPluginHandle("open-cancel", { handle: kernel as never, release: async () => {} });
  const before = new AbortController(); before.abort(reason);
  await expect(handle.createApp("app", "actor", before.signal)).rejects.toBe(reason);
  expect(calls).toEqual(fixture.preAborted);
  const pending = handle.createApp("app", "actor", controller.signal);
  await started; expect(received).toBe(controller.signal);
  controller.abort(reason); release();
  await expect(pending).rejects.toBe(reason);
  expect(calls).toEqual(fixture.inFlight);
});

test("cancellation wakes a pending opening timer and admits no later timer turn", async () => {
  const controller = new AbortController(), queue = createOpeningTimerQueue(); let polls = 0;
  const run = continueOpeningWithTimers(0, { opening: () => { controller.signal.throwIfAborted(); return true; }, moreWork: () => false, quiet: () => true, poll: async () => 1, pollTimer: async () => { polls++; return 1; }, timersPending: () => true, take: queue.take, next: () => queue.next(controller.signal) });
  await Promise.resolve(); controller.abort(); await run;
  expect(polls).toBe(fixture.timerPolls);
  expect(() => controller.signal.throwIfAborted()).toThrow();
  queue.close(Error("retired"));
});


test("an in-flight opening turn settles before cancellation refuses the next turn", async () => {
  const controller = new AbortController(), reason = new Error("stop"), queue = createOpeningTimerQueue();
  let release!: () => void, entered!: () => void, polls = 0;
  const gate = new Promise<void>(resolve => { release = resolve; }), started = new Promise<void>(resolve => { entered = resolve; });
  const run = continueOpeningWithTimers(0, { opening: () => { controller.signal.throwIfAborted(); return true; }, moreWork: () => true, quiet: () => true, poll: async () => { polls++; entered(); await gate; return 1; }, pollTimer: async () => 1, timersPending: () => false, take: queue.take, next: () => queue.next(controller.signal) });
  await started; controller.abort(reason); expect(polls).toBe(1); release();
  await expect(run).rejects.toBe(reason); expect(polls).toBe(1);
  queue.close(Error("retired"));
});
