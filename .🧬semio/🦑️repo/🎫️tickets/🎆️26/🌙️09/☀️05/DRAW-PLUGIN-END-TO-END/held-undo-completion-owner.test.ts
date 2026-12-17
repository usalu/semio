import { expect, test } from "bun:test";
import { HeldReadOwner } from "./held-undo-completion-owner.ts";
import { serializeCommandIngressForActor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧵️turn-dispatch/🟦️.ts";

const tick = () => new Promise(resolve => setTimeout(resolve, 0));
const ingress = { enqueue: serializeCommandIngressForActor };

test("pending read permits an input and delivers once after it", async () => {
  const actor = "held-owner-order";
  const controller = new AbortController();
  const lease = { signal: controller.signal, current: () => true };
  const page = Promise.withResolvers<string>();
  const delivered = Promise.withResolvers<void>();
  const order: string[] = [];
  const errors: unknown[] = [];
  const owner = new HeldReadOwner<string>(ingress, error => errors.push(error));
  expect(owner.start(actor, lease, () => page.promise, async value => { order.push(value); delivered.resolve(); })).toBe(true);
  expect(owner.start(actor, lease, () => page.promise, async () => {})).toBe(false);
  await serializeCommandIngressForActor(actor, async () => { order.push("undo"); });
  expect(order).toEqual(["undo"]);
  page.resolve("completion");
  await delivered.promise;
  await tick();
  expect(order).toEqual(["undo", "completion"]);
  expect(owner.has(actor)).toBe(false);
  expect(errors).toEqual([]);
});

test("scope replacement while completion is queued suppresses stale delivery", async () => {
  const actor = "held-owner-revoked";
  let current = true;
  const controller = new AbortController();
  const lease = { signal: controller.signal, current: () => current };
  const ready = Promise.withResolvers<void>();
  const release = Promise.withResolvers<void>();
  const page = Promise.withResolvers<string>();
  const holder = serializeCommandIngressForActor(actor, async () => { ready.resolve(); await release.promise; });
  await ready.promise;
  const delivered: string[] = [];
  const owner = new HeldReadOwner<string>(ingress, error => { throw error; });
  expect(owner.start(actor, lease, () => page.promise, async value => { delivered.push(value); })).toBe(true);
  page.resolve("stale");
  await tick();
  expect(owner.has(actor)).toBe(true);
  current = false;
  controller.abort();
  release.resolve();
  await holder;
  await tick();
  expect(delivered).toEqual([]);
  expect(owner.has(actor)).toBe(false);
});

test("retirement aborts the read and keeps capacity until it unwinds", async () => {
  const actor = "held-owner-retired";
  const signal = new AbortController().signal;
  const lease = { signal, current: () => true };
  const started = Promise.withResolvers<AbortSignal>();
  const read = Promise.withResolvers<string>();
  const owner = new HeldReadOwner<string>(ingress, error => { throw error; });
  expect(owner.start(actor, lease, async signal => { started.resolve(signal); return read.promise; }, async () => {})).toBe(true);
  const runningSignal = await started.promise;
  owner.retire(actor);
  expect(runningSignal.aborted).toBe(true);
  expect(owner.start(actor, lease, () => read.promise, async () => {})).toBe(false);
  read.resolve("late");
  await tick();
  expect(owner.has(actor)).toBe(false);
});


test("retirement before read dispatch prevents the store call", async () => {
  const actor = "held-owner-before-read";
  const lease = { signal: new AbortController().signal, current: () => true };
  let calls = 0;
  const owner = new HeldReadOwner<string>(ingress, error => { throw error; });
  expect(owner.start(actor, lease, async () => { calls++; return "page"; }, async () => {})).toBe(true);
  owner.retire(actor);
  await tick();
  expect(calls).toBe(0);
  expect(owner.has(actor)).toBe(false);
});


test("delivery can park the next page without losing its new slot", async () => {
  const actor = "held-owner-next-page";
  const lease = { signal: new AbortController().signal, current: () => true };
  const first = Promise.withResolvers<string>();
  const next = Promise.withResolvers<string>();
  const delivered = Promise.withResolvers<void>();
  const values: string[] = [];
  const owner = new HeldReadOwner<string>(ingress, error => { throw error; });
  expect(owner.start(actor, lease, () => first.promise, async value => {
    values.push(value);
    expect(owner.start(actor, lease, () => next.promise, async value => { values.push(value); delivered.resolve(); })).toBe(true);
  })).toBe(true);
  first.resolve("first");
  await tick();
  expect(owner.has(actor)).toBe(true);
  next.resolve("second");
  await delivered.promise;
  await tick();
  expect(values).toEqual(["first", "second"]);
  expect(owner.has(actor)).toBe(false);
});
