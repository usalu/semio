import { expect, test } from "bun:test";
import { drainTypedOperationTurns } from "@semio-tech/framework/actor/wire-turn";
import { HeldReadOwner } from "./held-undo-completion-owner.ts";
import fixture from "./held-undo-independent-drain.json";

test("one wake runs independent work within its budget while a read is held", async () => {
  const page = Promise.withResolvers<string>();
  const delivered = Promise.withResolvers<void>();
  const order: string[] = [];
  const owner = new HeldReadOwner<string>({ enqueue: async (_actor, run) => run() }, error => { throw error; });
  const lease = { signal: new AbortController().signal, current: () => true };
  expect(owner.start("pending", lease, () => page.promise, async value => { order.push(value); delivered.resolve(); })).toBe(true);
  let polls = 0;
  const budget = await drainTypedOperationTurns(fixture.budget, () => true, async () => { polls++; return { status: "more-work", nextWake: null }; }, async () => {});
  expect(budget.stopped).toBe("budget");
  expect(polls).toBe(fixture.budget);
  expect(owner.has("pending")).toBe(true);
  polls = 0;
  const wake = await drainTypedOperationTurns(fixture.budget, () => true, async () => ({ status: ++polls === fixture.completionPoll ? "idle" : "more-work", nextWake: null }), async () => {});
  expect(wake.stopped).toBe("idle");
  order.push("gesture", "undo");
  page.resolve("page");
  await delivered.promise;
  expect(order).toEqual(fixture.expected);
});
