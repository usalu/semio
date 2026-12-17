/** 🧪️ A job start the guest defers behind a running job stays pending, visible and uncancelled until the actor is quiescent. */
import { expect, test } from "bun:test";
import { actorJobs, awaitStockDeferral } from "../🟦️.ts";

const deferral = new Error("plugin.original-stock-deferred: a running job holds the exhausted stock, so this job start waits for it to finish");

test("a deferred job start stays pending, tells its task it waits, and is released, not cancelled, when the last job ends", async () => {
  const seen: number[] = [], shown: boolean[] = [];
  const unsubscribe = actorJobs.subscribe((_, deferred) => seen.push(deferred));
  actorJobs.begin("stock-actor", "stock-actor#1");
  let released = false;
  const waiting = awaitStockDeferral("stock-actor", deferral, (value) => shown.push(value)).then((answer) => { released = true; return answer; });
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect([released, actorJobs.deferred("stock-actor"), actorJobs.running("stock-actor"), shown]).toEqual([false, 1, 1, [true]]);
  actorJobs.end("stock-actor", "stock-actor#1");
  expect(await waiting).toBe(true);
  expect([actorJobs.deferred("stock-actor"), seen, shown]).toEqual([0, [1, 0], [true, false]]);
  unsubscribe();
});

test("a deferral nothing known runs, and any other error, is not held back", async () => {
  expect(await awaitStockDeferral("idle-actor", deferral)).toBe(false);
  actorJobs.begin("busy-actor", "busy-actor#1");
  expect(await awaitStockDeferral("busy-actor", new Error("plugin.original-stock-exhausted: x"))).toBe(false);
  actorJobs.end("busy-actor", "busy-actor#1");
});
